//! Borrowed views of the crate's types that Rust lays out in its own way. MIR keeps the value, and Rust reads each part of it where
//! it is. A struct's view is its address. An enum's says which variant it is, with a view of each of its fields.

use crate::boundary::{docs, lifetimes, whole};
use crate::emit::{Emitter, number};
use crate::surface::Surface;
use crate::types::Id;
use rattle_ir::interface::{Form, is_elided};
use rattle_lower::export::ExportedFunction;
use rattle_lower::safe::{Inspect, Kind, Part, Value};
use std::collections::BTreeSet;
use std::fmt::Write;
use std::rc::Rc;

type Result<T> = std::result::Result<T, String>;

/// The lifetime of what a view leads to.
pub const VIEW: &str = "'view";

pub fn view_name(name: &str) -> String {
    format!("{name}Ref")
}

/// The view of one of the crate's types.
pub fn view_surface(of: &Surface, lifetime: &str) -> Result<Surface> {
    let Surface::Named {
        name,
        lifetimes,
        path,
        ..
    } = of
    else {
        return Err(format!("no view of `{}`", of.rust()));
    };
    Ok(Surface::Named {
        name: view_name(name),
        lifetimes: [vec![lifetime.to_string()], lifetimes.clone()].concat(),
        is_self: false,
        path: path.clone(),
    })
}

/// What a view's method calls the lifetimes of the `&self` method that it stands for.
pub struct Lifetimes {
    pub generics: Vec<String>,
    receiver: Option<String>,
}

impl Lifetimes {
    /// A parameter's type, where the receiver isn't `Self`.
    pub fn of(&self, surface: &Surface) -> Surface {
        self.renamed(surface, false)
    }

    /// The result's type, where a lifetime without a name is the receiver's.
    pub fn given(&self, surface: &Surface) -> Surface {
        self.renamed(surface, true)
    }

    fn renamed(&self, surface: &Surface, is_result: bool) -> Surface {
        let is_own = |it: &str| match it {
            "'_" => is_result,
            _ => self.receiver.as_deref() == Some(it),
        };
        let mut surface = surface.clone();
        surface.visit_mut(&mut |it| match it {
            Surface::Named {
                lifetimes, is_self, ..
            } => {
                *is_self = false;
                for it in lifetimes.iter_mut().filter(|it| is_own(it)) {
                    *it = VIEW.into();
                }
            }
            Surface::Slice { lifetime, .. }
            | Surface::Str { lifetime }
            | Surface::Reference { lifetime, .. }
                if is_own(lifetime.as_deref().unwrap_or("'_")) =>
            {
                *lifetime = Some(VIEW.into());
            }
            _ => {}
        });
        surface
    }
}

impl Emitter<'_, '_> {
    // ---- Which types need one

    /// Finds each type that an export lends as Rust can't have it, and what those hold.
    pub fn find_views(&mut self) -> Result<()> {
        let unit = self.unit;
        for (_, export) in unit.exports.functions() {
            // `export` says why there is no such type. Inputs are included because a shared,
            // non-shallow input crosses as its borrowed view instead of being copied into MIR.
            let receiver = usize::from(export.signature.is_some_and(|it| it.receiver.is_some()));
            let mut open: Vec<&Surface> = export.result.written.as_ref().ok().into_iter().collect();
            for parameter in &export.parameters[receiver..] {
                let Ok(surface) = &parameter.written else {
                    continue;
                };
                let Surface::Reference {
                    is_mut: false,
                    target,
                    ..
                } = surface
                else {
                    continue;
                };
                let own = self
                    .unit
                    .target(target)
                    .map_err(|error| format!("can't export {}: {error}", export.path))?;
                if matches!(&**target, Surface::Named { .. })
                    && !self
                        .is_shallow(target, own, false)
                        .map_err(|error| format!("can't export {}: {error}", export.path))?
                {
                    if self
                        .value(target, own)?
                        .is_some_and(|value| self.is_enum(&value))
                    {
                        return Err(format!(
                            "can't export {}: a deep borrowed view of enum `{}` isn't supported",
                            export.path,
                            surface.rust()
                        ));
                    }
                    open.push(surface);
                }
            }
            while let Some(it) = open.pop() {
                open.extend(it.parts());
                if let Surface::Reference {
                    is_mut: false,
                    target,
                    ..
                } = it
                {
                    let mut find = || {
                        let own = self.unit.target(target)?;
                        self.find_view(target, own)
                    };
                    find().map_err(|error| format!("can't export {}: {error}", export.path))?;
                }
            }
        }
        Ok(())
    }

    fn find_view(&mut self, surface: &Surface, id: Id) -> Result<()> {
        if self.unit.is_exact(surface, id)? {
            return Ok(());
        }
        let parts = match self.value(surface, id)? {
            Some(it) => {
                if self.is_enum(&it) && self.is_plain(surface, id)? || !self.views.insert(id) {
                    return Ok(());
                }
                let parts = it.variants.iter().flat_map(|(.., parts)| parts);
                parts.map(|it| (it.surface.clone(), it.id)).collect()
            }
            None => self.parts(surface, id)?,
        };
        for (surface, id) in parts {
            self.find_view(&surface, id)?;
        }
        Ok(())
    }

    /// What Rust can see of one of the crate's types, unless it is opaque.
    pub(crate) fn value(&self, surface: &Surface, id: Id) -> Result<Option<Value>> {
        let Surface::Named { .. } = surface else {
            return Ok(None);
        };
        Ok(match &*self.unit.exports.named_type(id)?.kind {
            Kind::Value(it) => Some(it.clone()),
            Kind::Opaque(_) => None,
        })
    }

    /// The one variant of a struct has no name.
    pub(crate) fn is_enum(&self, value: &Value) -> bool {
        value.variants.iter().any(|(name, ..)| !name.is_empty())
    }

    /// Whether a copy of its bytes is a value of its own, which has no block and leads to nothing that may change.
    fn is_plain(&mut self, surface: &Surface, id: Id) -> Result<bool> {
        let parts = match surface {
            Surface::Vec(_)
            | Surface::String
            | Surface::Reference { .. }
            | Surface::Callback(_)
            | Surface::Slice { is_mut: true, .. } => return Ok(false),
            Surface::Slice { .. } => return Ok(true),
            Surface::Named { .. } => match self.value(surface, id)? {
                Some(it) => {
                    let parts = it.variants.into_iter().flat_map(|(.., parts)| parts);
                    parts.map(|it| (it.surface, it.id)).collect()
                }
                None => return self.unit.is_copy(id),
            },
            _ => self.parts(surface, id)?,
        };
        for (surface, id) in parts {
            if !self.is_plain(&surface, id)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    // ---- What Rust has of a place

    /// The Rust type of a result, with a view for each reference that needs one.
    pub fn viewed(&mut self, surface: &Surface) -> Result<Surface> {
        let mut failed = None;
        let mut own = surface.clone();
        own.visit_mut(&mut |it| {
            if let Err(error) = self.view_reference(it) {
                failed = Some(error);
            }
        });
        failed.map_or(Ok(own), Err)
    }

    fn view_reference(&mut self, surface: &mut Surface) -> Result<()> {
        let Surface::Reference {
            lifetime,
            is_mut: false,
            target,
        } = surface
        else {
            return Ok(());
        };
        let own = self.unit.target(target)?;
        if self.is_lent(target, own)? {
            *surface = match self.views.contains(&own) {
                true => view_surface(target, lifetime.as_deref().unwrap_or("'_"))?,
                false => (**target).clone(),
            };
        }
        Ok(())
    }

    /// What a view gives for the value of this type at `at`, a `*const` of MIR's type: its Rust type, and the expression.
    pub fn seen(&mut self, surface: &Surface, id: Id, at: &str) -> Result<(String, String)> {
        self.unit.check(surface, id)?;
        let is_exact = self.unit.is_exact(surface, id)?;
        let rust = self.modules.rust(surface)?;
        Ok(match surface {
            Surface::Named { .. } | Surface::Array { .. } if is_exact => (
                format!("&{VIEW} {rust}"),
                format!("&*{at}.cast::<{rust}>()"),
            ),
            Surface::Unit
            | Surface::Scalar(_)
            | Surface::Float(_)
            | Surface::MaybeNan(_)
            | Surface::NonZero(_)
            | Surface::Range(_)
            | Surface::Slice { is_mut: false, .. }
            | Surface::Str { .. } => {
                let value = self.outgoing(surface, id, &format!("{at}.read()"))?;
                (rust, value)
            }
            Surface::Vec(element) => {
                self.vec_types(id)?;
                let own = self.argument(id, 0)?;
                let header = format!("let it = (&raw const (*{at}).f0).read();");
                match self.unit.is_exact(element, own)? {
                    true => {
                        let element = self.modules.rust(element)?;
                        let value = format!(
                            "{{ {header} core::slice::from_raw_parts(it.f0.cast_const().cast::<{element}>(), it.f2) }}"
                        );
                        (format!("&{VIEW} [{element}]"), value)
                    }
                    false => {
                        let (ty, items) =
                            self.items(element, own, "it.f0.cast_const()", "it.f2")?;
                        (ty, format!("{{ {header} {items} }}"))
                    }
                }
            }
            Surface::String => {
                let bytes = self.string_bytes(id)?;
                let element = Surface::Vec(Box::new(Surface::Scalar("u8".into())));
                let (_, bytes) = self.seen(&element, bytes, &format!("(&raw const (*{at}).f0)"))?;
                let text = format!("core::str::from_utf8_unchecked({bytes})");
                (format!("&{VIEW} str"), text)
            }
            Surface::Array { element, len } => {
                let [(_, own)] = self.parts(surface, id)?[..] else {
                    return Err(format!("{} isn't an array", self.types.name(id)));
                };
                self.items(element, own, at, &len.to_string())?
            }
            Surface::Tuple(_) => {
                let (mut types, mut values) = (Vec::new(), Vec::new());
                for (index, (surface, own)) in self.parts(surface, id)?.iter().enumerate() {
                    let at = format!("(&raw const (*at).f{index})");
                    let (ty, value) = self.seen(surface, *own, &at)?;
                    types.push(ty);
                    values.push(value);
                }
                let value = format!("{{ let at = {at}; ({}) }}", values.join(", "));
                (format!("({})", types.join(", ")), value)
            }
            Surface::Option(inner) => {
                let own = self.argument(id, 0)?;
                let (ty, some) = self.seen_payload(inner, id, own, (1, 0))?;
                let variant = self.variant_at(id)?;
                let value = format!(
                    "{{ let at = {at}; match {variant} {{ 0 => None, _ => Some({some}) }} }}"
                );
                (format!("Option<{ty}>"), value)
            }
            Surface::Result(ok, err) => {
                let (own_ok, own_err) = (self.argument(id, 0)?, self.argument(id, 1)?);
                let (ok_type, ok) = self.seen_payload(ok, id, own_ok, (0, 0))?;
                let (err_type, err) = self.seen_payload(err, id, own_err, (1, 0))?;
                let variant = self.variant_at(id)?;
                let value = format!(
                    "{{ let at = {at}; match {variant} {{ 0 => Ok({ok}), _ => Err({err}) }} }}"
                );
                (format!("Result<{ok_type}, {err_type}>"), value)
            }
            Surface::Named { .. } => {
                let Some(value) = self.value(surface, id)? else {
                    return Err("it is opaque".into());
                };
                let is_enum = self.is_enum(&value);
                if !self.views.contains(&id) {
                    let value = self.outgoing(surface, id, &format!("{at}.read()"))?;
                    return Ok((rust, value));
                }
                let ty = self.modules.rust(&view_surface(surface, VIEW)?)?;
                let value = match is_enum {
                    true => {
                        let name = self.converter_of(id, "view")?;
                        format!("{name}({at})")
                    }
                    false => {
                        let path = self.path_of(id)?;
                        let view = view_name(self.modules.name(&path)?);
                        let name = self.modules.beside(&view, &path);
                        format!(
                            "{name}(core::ptr::NonNull::new_unchecked({at}.cast_mut()), core::marker::PhantomData)"
                        )
                    }
                };
                (ty, value)
            }
            Surface::Slice { .. } | Surface::Reference { .. } | Surface::Callback(_) => {
                return Err(format!(
                    "a view can't have its `{}`, through which a `&` could write",
                    surface.rust()
                ));
            }
        })
    }

    /// A list whose items a view reads one by one.
    fn items(
        &mut self,
        element: &Surface,
        own: Id,
        at: &str,
        len: &str,
    ) -> Result<(String, String)> {
        let item = self.ty(own)?;
        let (ty, value) = self.seen(element, own, "at")?;
        let items = format!(
            "rt::Items::new({at}.cast::<{item}>(), {len}, |at| {{\n            // SAFETY: `Items` gives the address of one of MIR's, which is there for the whole lifetime.\n            unsafe {{ let at = at.cast::<{item}>(); {value} }}\n        }})"
        );
        Ok((format!("rt::Items<{VIEW}, {ty}>"), items))
    }

    /// Whether what [`Self::seen`] gives is `Copy`. It gives a `Range` and an enum without a block by value.
    fn is_seen_copy(&mut self, surface: &Surface, id: Id) -> Result<bool> {
        if self.unit.is_exact(surface, id)? {
            return Ok(true);
        }
        let parts = match surface {
            Surface::Range(_) => return Ok(false),
            Surface::Named { .. } => match self.value(surface, id)? {
                Some(_) if !self.views.contains(&id) => return self.unit.is_copy(id),
                Some(it) if self.is_enum(&it) => {
                    let parts = it.variants.into_iter().flat_map(|(.., parts)| parts);
                    parts.map(|it| (it.surface, it.id)).collect()
                }
                _ => return Ok(true),
            },
            Surface::Tuple(_) | Surface::Option(_) | Surface::Result(..) => {
                self.parts(surface, id)?
            }
            _ => return Ok(true),
        };
        for (surface, id) in parts {
            if !self.is_seen_copy(&surface, id)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Which variant is at the local `at`. MIR's type for an enum of one is a struct without a tag.
    fn variant_at(&mut self, id: Id) -> Result<String> {
        if self.is_struct(id)? {
            return Ok("0".into());
        }
        let ty = self.ty(id)?;
        Ok(format!("<{ty} as rt::Enum>::variant(at.cast(), true)"))
    }

    /// As [`Self::seen`], for the field of an enum at the local `at`.
    fn seen_payload(
        &mut self,
        surface: &Surface,
        id: Id,
        own: Id,
        (variant, field): (usize, usize),
    ) -> Result<(String, String)> {
        let ty = self.ty(own)?;
        let offset = number(self.layouts(id)?.map(|it| it.offsets[variant][field]));
        let at = format!("at.cast::<u8>().add({offset}).cast::<{ty}>()");
        self.seen(surface, own, &at)
    }

    /// Rust's own value for what [`Self::seen`] gives, which copies each block.
    fn owned(&mut self, surface: &Surface, id: Id, seen: &str, fallible: bool) -> Result<String> {
        let is_exact = self.unit.is_exact(surface, id)?;
        Ok(match surface {
            Surface::Named { .. } | Surface::Array { .. } if is_exact => {
                format!("Clone::clone({seen})")
            }
            Surface::Named { .. } => match self.views.contains(&id) {
                true if fallible => format!("{seen}.try_to_owned()?"),
                true => format!("{seen}.to_owned()"),
                false => seen.to_string(),
            },
            Surface::String if fallible => format!("rt::try_string({seen})?"),
            Surface::String => format!("String::from({seen})"),
            Surface::Vec(element) => {
                let own = self.argument(id, 0)?;
                match self.unit.is_exact(element, own)? {
                    true if fallible => format!("rt::try_vec_clone({seen})?"),
                    true => format!("{seen}.to_vec()"),
                    false if fallible => {
                        let item = self.owned(element, own, "it", true)?;
                        format!("{seen}.try_collect_vec(|it| Ok({item}))?")
                    }
                    false => {
                        let item = self.owned(element, own, "it", false)?;
                        format!("{seen}.map(|it| {item}).collect()")
                    }
                }
            }
            Surface::Array { len, .. } => {
                let [(element, own)] = &self.parts(surface, id)?[..] else {
                    return Err(format!("{} isn't an array", self.types.name(id)));
                };
                let item = self.owned(element, *own, "it", fallible)?;
                if fallible {
                    format!("{seen}.try_array::<_, {len}>(|it| Ok({item}))?")
                } else {
                    format!("{seen}.array::<{len}>().map(|it| {item})")
                }
            }
            Surface::Tuple(_) => {
                let mut fields = Vec::new();
                for (index, (surface, own)) in self.parts(surface, id)?.iter().enumerate() {
                    fields.push(self.owned(surface, *own, &format!("all.{index}"), fallible)?);
                }
                format!("{{ let all = {seen}; ({}) }}", fields.join(", "))
            }
            Surface::Option(inner) => {
                let own = self.argument(id, 0)?;
                let inner = self.owned(inner, own, "it", fallible)?;
                format!("match {seen} {{ None => None, Some(it) => Some({inner}) }}")
            }
            Surface::Result(ok, err) => {
                let (own_ok, own_err) = (self.argument(id, 0)?, self.argument(id, 1)?);
                let ok = self.owned(ok, own_ok, "it", fallible)?;
                let err = self.owned(err, own_err, "it", fallible)?;
                format!("match {seen} {{ Ok(it) => Ok({ok}), Err(it) => Err({err}) }}")
            }
            _ => seen.to_string(),
        })
    }

    // ---- The types

    /// A type's view, and what makes it.
    pub fn view_text(&mut self, name: &str, id: Id) -> Result<String> {
        let named = self.unit.exports.named_type(id)?;
        let (shape, kind) = (named.shape, Rc::clone(&named.kind));
        let Kind::Value(value) = &*kind else {
            return Err("it is opaque".into());
        };
        if shape.lifetimes.iter().any(|it| it == VIEW) {
            return Err(format!("`{VIEW}` is the view's own lifetime"));
        }
        let own = lifetimes(&shape.lifetimes);
        let generics = lifetimes(&[vec![VIEW.to_string()], shape.lifetimes.clone()].concat());
        let path = self.path_of(id)?;
        let has_owned = self.unit.is_copy(id)? || value.traits.clone;
        let docs_of_type = docs(&shape.docs, "");
        let refused = |variant: &str, part: &Part, error: String| {
            format!("its field `{variant}.{}`: {error}", part.name)
        };
        let ty = self.ty(id)?;
        let view = view_name(name);
        let inside = self.modules.inside();

        if self.is_enum(value) {
            let mut is_copy = true;
            let (mut declared, mut arms, mut owned, mut tried) =
                (String::new(), String::new(), String::new(), String::new());
            for (index, (variant, form, parts)) in value.variants.iter().enumerate() {
                let mut fallible = Vec::new();
                let (mut types, mut values, mut copies) = (Vec::new(), Vec::new(), Vec::new());
                for (at, part) in parts.iter().enumerate() {
                    let refused = |error| refused(variant, part, error);
                    let seen = self.seen_payload(&part.surface, id, part.id, (index, at));
                    let (ty, value) = seen.map_err(refused)?;
                    types.push(ty);
                    values.push(value);
                    is_copy &= self.is_seen_copy(&part.surface, part.id)?;
                    let field = format!("f{at}");
                    copies.push(
                        self.owned(&part.surface, part.id, &field, false)
                            .map_err(refused)?,
                    );
                    fallible.push(
                        self.owned(&part.surface, part.id, &field, true)
                            .map_err(refused)?,
                    );
                }
                if let Some(variants) = &shape.variants {
                    declared += &docs(&variants[index].docs, "    ");
                }
                let names: Vec<String> = (0..parts.len()).map(|it| format!("f{it}")).collect();
                let own =
                    |of: &str, values| whole(&format!("{of}::{variant}"), *form, parts, values);
                let _ = writeln!(declared, "    {},", whole(variant, *form, parts, types));
                let _ = writeln!(arms, "        {index} => {},", own(&view, values));
                let _ = writeln!(
                    owned,
                    "            {} => {},",
                    own(&view, names.clone()),
                    own(name, copies)
                );
                let _ = writeln!(
                    tried,
                    "            {} => Ok({}),",
                    own(&view, names),
                    own(name, fallible)
                );
            }
            let derived = if is_copy {
                "#[derive(Clone, Copy)]\n"
            } else {
                ""
            };
            let attribute = if shape.is_non_exhaustive {
                "#[non_exhaustive]\n"
            } else {
                ""
            };
            let mut text = format!(
                "{docs_of_type}/// A borrowed `{path}`, which MIR keeps.\n{attribute}{derived}pub enum {view}{generics} {{\n{declared}}}\n\n\
                 /// # Safety\n/// One of MIR's has to be at the address for the whole lifetime.\n#[inline]\n\
                 {inside}unsafe fn {}{generics}(at: *const mir::{ty}) -> {view}{generics} {{\n    match {} {{\n{arms}        \
                 _ => rt::unreachable(),\n    }}\n}}\n\n",
                self.converter(name, "view"),
                self.variant_at(id)?,
            );
            if has_owned {
                let _ = write!(
                    text,
                    "impl{generics} {view}{generics} {{\n    /// Copies it all, with a new block for each `Vec` and `String`.\n    \
                     pub fn to_owned(self) -> {name}{own} {{\n        match self {{\n{owned}        }}\n    }}\n\n    /// Copies it all while returning allocation failure instead of aborting.\n    pub fn try_to_owned(self) -> std::result::Result<{name}{own}, std::collections::TryReserveError> {{\n        match self {{\n{tried}        }}\n    }}\n}}\n\n"
                );
            }
            return Ok(text);
        }

        let [(_, form, parts)] = &value.variants[..] else {
            return Err("it isn't one struct".into());
        };
        let mut names: BTreeSet<String> =
            BTreeSet::from(["to_owned".to_string(), "try_to_owned".to_string()]);
        let unit = self.unit;
        for (_, export) in unit.exports.functions() {
            if self.view_of(export)? == Some(id) {
                let method = crate::emit::short(&export.path);
                if !names.insert(method.clone()) {
                    return Err(format!(
                        "its method `{method}` conflicts with the view's own method"
                    ));
                }
            }
        }
        let (mut getters, mut copies, mut tried) = (String::new(), Vec::new(), Vec::new());
        for (at, part) in parts.iter().enumerate() {
            let getter = match form {
                Form::Tuple => format!("field{at}"),
                _ => part.name.clone(),
            };
            if !names.insert(getter.clone()) {
                return Err(format!(
                    "its field `{}` and a method of the view are both called {getter}",
                    part.name
                ));
            }
            let place = format!("(&raw const (*at).f{at})");
            let seen = self.seen(&part.surface, part.id, &place);
            let (ty, value) = seen.map_err(|it| refused("", part, it))?;
            let field = format!("self.{getter}()");
            let copy = self.owned(&part.surface, part.id, &field, false);
            copies.push(copy.map_err(|it| refused("", part, it))?);
            let tried_copy = self.owned(&part.surface, part.id, &field, true);
            tried.push(tried_copy.map_err(|it| refused("", part, it))?);
            let _ = write!(
                getters,
                "{}    #[inline]\n    pub fn {getter}(self) -> {ty} {{\n        \
                 // SAFETY: MIR's value is there for the whole lifetime, in which nothing writes to what this reads.\n        \
                 unsafe {{ let at = self.0.as_ptr().cast_const(); {value} }}\n    }}\n\n",
                docs(&part.docs, "    ")
            );
        }
        if has_owned {
            let _ = write!(
                getters,
                "    /// Copies it all, with a new block for each `Vec` and `String`.\n    pub fn to_owned(self) -> {name}{own} {{\n        {}\n    }}\n",
                whole(name, *form, parts, copies)
            );
            let _ = write!(
                getters,
                "    /// Copies it all while returning allocation failure instead of aborting.\n    pub fn try_to_owned(self) -> std::result::Result<{name}{own}, std::collections::TryReserveError> {{\n        Ok({})\n    }}\n",
                whole(name, *form, parts, tried)
            );
        }
        let mut text = format!(
            "{docs_of_type}/// A borrowed `{path}`, which MIR keeps. Each method reads one field where it is.\n#[derive(Clone, Copy)]\n#[repr(transparent)]\n\
             pub struct {view}{generics}({inside}core::ptr::NonNull<mir::{ty}>, {inside}core::marker::PhantomData<&{VIEW} {name}{own}>);\n\n"
        );
        if shape.is_sync {
            for marker in ["Send", "Sync"] {
                let _ = write!(
                    text,
                    "// SAFETY: it is a `&` of the type, which Rattle's compiler or a proof found to be `Sync`.\n\
                     unsafe impl{generics} {marker} for {view}{generics} {{}}\n\n"
                );
            }
        }
        let _ = write!(text, "impl{generics} {view}{generics} {{\n{getters}}}\n\n");
        Ok(text)
    }

    // ---- Methods

    /// The struct whose view has this `&self` method.
    pub fn view_of(&mut self, export: &ExportedFunction) -> Result<Option<Id>> {
        let has_receiver = export.signature.is_some_and(|it| it.receiver.is_some());
        let Some(receiver) = export.parameters.first().filter(|_| has_receiver) else {
            return Ok(None);
        };
        let Ok(Surface::Reference {
            is_mut: false,
            target,
            ..
        }) = &receiver.written
        else {
            return Ok(None);
        };
        let own = self.unit.target(target)?;
        let value = match self.views.contains(&own) {
            true => self.value(target, own)?,
            false => None,
        };
        Ok(value.filter(|it| !self.is_enum(it)).map(|_| own))
    }

    /// Whether Rust's own value can also have a method of its view, for the price of moving a few words.
    pub fn can_lend_receiver(&mut self, export: &ExportedFunction) -> Result<bool> {
        let Surface::Reference {
            lifetime, target, ..
        } = export.parameters[0].written.clone()?
        else {
            return Ok(false);
        };
        let own = self.unit.target(&target)?;
        Ok(lifetime.is_none_or(|it| it == "'_")
            && !self.unit.may_borrow(&export.result.written.clone()?)
            && self.is_shallow(&target, own, false)?
            && self.is_shallow(&target, own, true)?)
    }

    pub fn view_lifetimes(&mut self, export: &ExportedFunction) -> Result<Lifetimes> {
        let signature = export.signature.ok_or("it has no signature")?;
        let Surface::Reference { lifetime, .. } = export.parameters[0].written.clone()? else {
            return Err("its receiver isn't a `&self`".into());
        };
        let of_owner = signature.owner.as_ref().map_or(&[][..], |it| &it.lifetimes);
        let mut all = of_owner.iter().chain(&signature.lifetimes);
        if all.any(|it| it == VIEW) {
            return Err(format!("`{VIEW}` is the lifetime of its view"));
        }
        let receiver = lifetime.filter(|it| it != "'_");
        if let Some(it) = receiver
            .as_ref()
            .filter(|it| of_owner.contains(it) || *it == "'static")
        {
            return Err(format!(
                "no view for its `&{it} self`, which has to live as long as what it borrows"
            ));
        }
        // A `Self` in the signature means these, and a view's method has no name for them.
        let owner = signature.owner.as_ref().map(|it| it.ty.lifetimes());
        if owner.is_some_and(|it| it.into_iter().any(is_elided)) {
            let written = export.parameters[1..].iter().chain([&export.result]);
            for it in written {
                let mut has_self = false;
                it.written.clone()?.visit_mut(&mut |it| {
                    has_self |= matches!(it, Surface::Named { is_self: true, .. });
                });
                if has_self {
                    return Err("its `Self` has a lifetime without a name".into());
                }
            }
        }
        let mut generics = signature.lifetimes.clone();
        generics.retain(|it| Some(it) != receiver.as_ref());
        Ok(Lifetimes { generics, receiver })
    }
}
