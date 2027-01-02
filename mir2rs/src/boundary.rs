//! Writes functions that safe Rust can call. It refuses one that asks a caller for more than its types say.

use crate::emit::{Emitter, by_layout, number, short};
use crate::interface::{self, Form, Interface, Variance};
use crate::surface::{Callback, Surface};
use crate::types::{Id, Type};
use crate::view::{VIEW, view_name, view_surface};
use rattle_lower::export::ExportedFunction;
use rattle_lower::mono::{Dispatch, Purpose};
use rattle_lower::safe::{Conversion, Inspect, Kind, Lending, Part, Value};
use rattle_lower::stand_ins::CONDITIONAL;
use snek_manifest::TAKEN_TYPES;
use std::collections::BTreeSet;
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

const LINEAR: &str = "it is linear, and safe Rust can forget a value. Give it `Copy` or `Drop`";

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Direction {
    IntoMir,
    FromMir,
}

/// A value that MIR only has for one call.
struct Lent {
    name: String,
    value: String,
    /// What gives it back.
    back: Option<String>,
    /// A shared input whose value stays in MIR is passed as its borrowed view.
    view: Option<Surface>,
}

impl Lent {
    /// Its address, after these statements.
    fn add(self, before: &mut String, after: &mut String) -> String {
        if self.view.is_some() {
            return self.value;
        }
        let _ = write!(before, "let mut {} = {}; ", self.name, self.value);
        *after += &self.back.unwrap_or_default();
        format!("(&raw mut {}).cast::<u8>()", self.name)
    }
}

/// `Name`, `Name(..)` or `Name { field: .. }`.
pub fn whole(name: &str, form: Form, parts: &[Part], values: Vec<String>) -> String {
    match form {
        Form::Unit => name.to_string(),
        Form::Tuple => format!("{name}({})", values.join(", ")),
        Form::Named => {
            let fields = parts.iter().zip(&values);
            let fields: Vec<String> = fields
                .map(|(it, value)| format!("{}: {value}", it.name))
                .collect();
            format!("{name} {{ {} }}", fields.join(", "))
        }
    }
}

/// A closure that safe Rust passes. Its table's number counts down from the largest.
pub fn external_number(index: usize) -> u32 {
    u32::MAX - index as u32
}

impl Emitter<'_, '_> {
    /// The safe functions of each module, and the types and conversions that their callers need.
    pub fn library(&mut self) -> Result<()> {
        self.check_closure_traits()?;
        self.find_views()?;
        let mut names = vec![BTreeSet::new(); self.modules.all.len()];
        for (_, export) in self.unit.exports.functions() {
            let at = self.modules.index(&export.module)?;
            self.modules.at = at;
            self.no_boundary_alloc = self.modules.all[at].no_boundary_alloc;
            let path = &export.path;
            let owner = export.signature.and_then(|it| it.owner.as_ref());
            // Two types may each have a method of this name.
            let name = match owner {
                Some(owner) => format!("{}::{}", owner.ty.path().unwrap_or_default(), short(path)),
                None => short(path),
            };
            if !names[at].insert(name) {
                let of = self.modules.of(at);
                return Err(format!("two exports{of} are called {}", short(path)));
            }
            let failed = |error| format!("can't export {path}: {error}");
            let mut has_both = true;
            if self.view_of(export)?.is_some() {
                let text = self.export(export, true).map_err(failed)?;
                self.modules.texts[at] += &text;
                has_both = self.can_lend_receiver(export).map_err(failed)?;
            }
            if has_both {
                let text = self.export(export, false).map_err(failed)?;
                self.modules.texts[at] += &text;
            }
        }
        for it in &self.unit.exports.named {
            let (name, id, at) = (&it.name, it.ty, self.modules.index(&it.module)?);
            self.modules.at = at;
            self.no_boundary_alloc = self.modules.all[at].no_boundary_alloc;
            if TAKEN_TYPES.contains(&name.as_str()) || !names[at].insert(name.clone()) {
                let of = self.modules.of(at);
                return Err(format!("can't export a type{of} that is called {name}"));
            }
            let text = self
                .wrapper(name, id)
                .map_err(|error| format!("can't export the type {name}: {error}"))?;
            self.modules.texts[at] += &text;
            if it.is_zeroed {
                for method in [
                    "zeroed_box",
                    "zeroed_vec",
                    "try_zeroed_box",
                    "try_zeroed_vec",
                ] {
                    if !names[at].insert(format!("{}::{method}", it.path)) {
                        return Err(format!(
                            "can't make {} of zeros: it exports a `{method}` of its own",
                            it.path
                        ));
                    }
                }
                self.modules.texts[at] += &zeroed_text(name);
            }
            if !self.views.contains(&id) {
                continue;
            }
            let view = view_name(name);
            if !names[at].insert(view.clone()) {
                let of = self.modules.of(at);
                return Err(format!(
                    "can't export a view of the type {name}{of}: something else is called {view}"
                ));
            }
            let text = self
                .view_text(name, id)
                .map_err(|error| format!("can't export a view of the type {name}: {error}"))?;
            self.modules.texts[at] += &text;
        }
        // Only an export lends, so each type is there by now. One may need another.
        let mut done = 0;
        while let Some(&id) = self.shared.get(done) {
            done += 1;
            let wrapped = self.unit.exports.named_type(id)?;
            let (name, at) = (&wrapped.name, self.modules.index(&wrapped.module)?);
            self.modules.at = at;
            self.no_boundary_alloc = self.modules.all[at].no_boundary_alloc;
            let text = self
                .shared_text(name, id)
                .map_err(|error| format!("can't lend the type {name}: {error}"))?;
            self.modules.texts[at] += &text;
        }
        Ok(())
    }

    /// A closure in MIR must agree with the identities printed from the compiler’s ItemIds.
    fn check_closure_traits(&self) -> Result<()> {
        if self.modules.all.is_empty() {
            return Ok(());
        }
        let fn_trait = &self.interface.fn_trait;
        let fn_mut_trait = &self.interface.fn_mut_trait;
        for (path, it) in &self.unit.program.source.impls {
            let expected = if path.ends_with("::FnMut") {
                fn_mut_trait
            } else if path.ends_with("::Fn") {
                fn_trait
            } else {
                continue;
            };
            if it.trait_name != *expected {
                return Err(format!(
                    "the closure {path} has the trait {}, which isn't the one that mir2rs knows",
                    it.trait_name
                ));
            }
        }
        Ok(())
    }

    /// The safe function for an export. If it `is_view`, it is a method of the [view](crate::view) of its `&self`, whose address MIR
    /// has.
    fn export(&mut self, export: &ExportedFunction, is_view: bool) -> Result<String> {
        let path = &export.path;
        let signature = export
            .signature
            .ok_or("it isn't a public function of the crate")?;
        let owner = &export.owner;
        let receiver_count = usize::from(signature.receiver.is_some());
        let own_result = export.result.ty;
        let mut parameters = Vec::new();
        let mut receiver_surface = None;
        let mut written_parameters = Vec::new();
        // The body has names of its own, so that none of the source's can hide what it uses.
        let (mut places, mut names) = (Vec::new(), Vec::new());
        let mut has_callback = false;
        let mut values = Vec::new();
        // What MIR only has for the call, and what Rust gets back after it.
        let (mut before, mut after) = (String::new(), String::new());
        let renamed = match is_view {
            true => Some(self.view_lifetimes(export)?),
            false => None,
        };
        let text_of = |it: &Surface| renamed.as_ref().map_or(it.clone(), |names| names.of(it));
        if is_view {
            parameters.push("self".to_string());
            values.push("self.0.as_ptr().cast::<u8>()".to_string());
        } else if signature.receiver.is_some() {
            let receiver = &export.parameters[0];
            let surface = receiver.written.clone()?;
            parameters.push(receiver_text(&surface)?);
            values.push(match self.lent(&surface, receiver.ty, "self", false)? {
                Some(it) => it.add(&mut before, &mut after),
                None => self
                    .incoming(&surface, receiver.ty, "self")
                    .map_err(|error| format!("receiver: {error}"))?,
            });
            receiver_surface = Some(surface);
        }
        for (index, parameter) in export.parameters[receiver_count..].iter().enumerate() {
            let surface = parameter.written.clone()?;
            let id = parameter.ty;
            let name = format!("a{index}");
            let is_callback = matches!(surface, Surface::Callback(_));
            has_callback |= is_callback;
            places.push(format!("{}{name}", if is_callback { "mut " } else { "" }));
            names.push(parameter.name);
            let lent = self.lent(&surface, id, &name, true)?;
            let written = lent
                .as_ref()
                .and_then(|it| it.view.as_ref())
                .unwrap_or(&surface);
            if !is_view {
                written_parameters.push(written.clone());
            }
            parameters.push(format!(
                "{}: {}",
                parameter.name,
                self.modules.rust(&text_of(written))?
            ));
            values.push(match lent {
                Some(it) => it.add(&mut before, &mut after),
                None => self
                    .incoming(&surface, id, &name)
                    .map_err(|error| format!("parameter `{}`: {error}", parameter.name))?,
            });
        }
        let result = export.result.written.clone()?;
        if !before.is_empty() && self.unit.may_borrow(&result) && !self.is_apart(export, &result)? {
            return Err("its result could keep a value that MIR only has for the call".into());
        }
        let id = export
            .function
            .ok_or_else(|| format!("{path} wasn't lowered"))?;
        let call = self.export_call(id, &values.join(", "), has_callback);
        let value = match before.is_empty() {
            true => self
                .outgoing(&result, own_result, &call)
                .map_err(|error| format!("return: {error}"))?,
            false => format!(
                "{before}let result = {call}; {after}{}",
                self.outgoing(&result, own_result, "result")
                    .map_err(|error| format!("return: {error}"))?
            ),
        };
        let binding = match names.is_empty() {
            true => String::new(),
            false => format!(
                "    let ({},) = ({},);\n",
                places.join(", "),
                names.join(", ")
            ),
        };
        let docs = docs(&signature.docs, "");
        let ends = if signature.is_total {
            ", and that it ends"
        } else {
            ""
        };
        // Which of them the function calls, nobody here says.
        let trust = match self.stand_ins.is_empty() {
            true => String::new(),
            false => format!(" This Rust is {CONDITIONAL}."),
        };
        let generics = lifetimes(match &renamed {
            Some(it) => &it.generics,
            None => &signature.lifetimes,
        });
        let (start, end) = match (&signature.owner, owner) {
            (Some(it), Some(surface)) if is_view => {
                let all = [vec![VIEW.to_string()], it.lifetimes.clone()].concat();
                let view = view_surface(&text_of(surface), VIEW)?;
                let view = self.modules.rust(&view)?;
                (format!("impl{} {view} {{\n", lifetimes(&all)), "}\n")
            }
            (Some(it), Some(surface)) => (
                format!(
                    "impl{} {} {{\n",
                    lifetimes(&it.lifetimes),
                    self.modules.rust(surface)?
                ),
                "}\n",
            ),
            _ => (String::new(), ""),
        };
        let given = match is_view {
            true => renamed.as_ref().map(|it| it.given(&result)),
            false => None,
        };
        let mut given = self.viewed(given.as_ref().unwrap_or(&result))?;
        if !is_view {
            normalize_elided_output_lifetimes(
                &mut given,
                receiver_surface.as_ref(),
                &written_parameters,
            );
        }
        let text = format!(
            "{start}{docs}/// `{path}`. Rattle proved that its MIR has no undefined behavior{ends}, whatever the arguments.{trust}\n#[inline]\npub fn {}{generics}({}) -> {} {{\n{binding}    \
             // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.\n    unsafe {{ {value} }}\n}}\n{end}\n",
            short(path),
            parameters.join(", "),
            self.modules.rust(&given)?,
        );
        Ok(text)
    }

    /// Whether a result only borrows what outlives the call, though MIR has a value of its own for one of the arguments.
    /// [`Self::lent`] takes no such argument by a lifetime with a name, unless the argument is a deep shared reference
    /// passed as a borrowed view. Then a result with a name for each of its own can't lead to such a value, by the rules
    /// that Rattle checked the body with. As nothing here should rest on more than the names, each has to be that of an
    /// argument which MIR has as Rust does, and of no other.
    fn is_apart(&mut self, export: &ExportedFunction, result: &Surface) -> Result<bool> {
        let Some(given) = self.unit.named_lifetimes(result) else {
            return Ok(false);
        };
        let (mut kept, mut gone) = (BTreeSet::new(), BTreeSet::new());
        let is_method = export.signature.is_some_and(|it| it.receiver.is_some());
        for (index, parameter) in export.parameters.iter().enumerate() {
            let surface = parameter.written.clone()?;
            let is_lent = match &surface {
                Surface::Reference { target, .. } => {
                    let own = self.unit.target(target)?;
                    self.is_lent(target, own)?
                }
                _ => false,
            };
            if is_lent && is_method && index == 0 {
                return Ok(false);
            }
            let is_view = match &surface {
                Surface::Reference {
                    is_mut: false,
                    target,
                    ..
                } if matches!(&**target, Surface::Named { .. }) => {
                    matches!(self.unit.exports.lending(target)?, Lending::Deep(_))
                }
                _ => false,
            };
            let names = match is_lent && !is_view {
                true => &mut gone,
                false => &mut kept,
            };
            surface.lifetimes(names);
        }
        Ok(given.is_subset(&kept) && given.is_disjoint(&gone))
    }

    /// What a reference leads to, if Rust lays that out in its own way. MIR then gets a value of its own, and gives it back
    /// if it may have changed. It is gone after the call, so the lifetime mustn't have a name that something longer could
    /// share.
    fn lent(
        &mut self,
        surface: &Surface,
        id: Id,
        place: &str,
        allow_view: bool,
    ) -> Result<Option<Lent>> {
        let Surface::Reference {
            lifetime,
            is_mut,
            target,
        } = surface
        else {
            return Ok(None);
        };
        let own = self.unit.target(target)?;
        if !self.is_lent(target, own)? {
            return Ok(None);
        }
        let lending = self.unit.exports.lending(target)?;
        if let Lending::Deep(why) = &lending
            && self
                .value(target, own)?
                .is_some_and(|value| self.is_enum(&value))
        {
            return Err(format!(
                "a deep borrowed view of enum `{}` isn't supported: {why} needs element conversion",
                surface.rust()
            ));
        }
        self.unit.check(surface, id)?;
        if lifetime.as_ref().is_some_and(|it| it != "'_")
            && (*is_mut || !matches!(lending, Lending::Deep(_)))
        {
            return Err(format!(
                "`{}` could be kept after the call, for which alone MIR has what it leads to",
                surface.rust()
            ));
        }
        if let Lending::Deep(why) = lending {
            if allow_view && !is_mut && matches!(&**target, Surface::Named { .. }) {
                let view = view_surface(target, lifetime.as_deref().unwrap_or("'_"))?;
                return Ok(Some(Lent {
                    name: String::new(),
                    value: format!("{place}.0.as_ptr().cast::<u8>()"),
                    back: None,
                    view: Some(view),
                }));
            }
            return Err(format!(
                "each call would convert every element of {why} in `{}`. Use an element with exact layout or keep the value in an opaque handle",
                surface.rust()
            ));
        }
        // For the call, MIR's value and Rust's lead to the same blocks.
        if !is_mut && matches!(lending, Lending::Exclusive) {
            return Err(format!(
                "`{}` leads to an opaque type that isn't `Copy` or to a `&mut`, of which MIR can't have a second one",
                surface.rust()
            ));
        }
        // Nothing unwinds between the two, so nobody sees the place without its value.
        let value = match is_mut {
            true => {
                let converted = self.incoming(target, own, "taken")?;
                format!("{{ let taken = core::ptr::read({place}); {converted} }}")
            }
            // Others may still read what this leads to, so nothing may own it or say that it is alone.
            false => self.incoming_shared(target, own, place)?,
        };
        let name = format!("lent_{place}");
        let back = match is_mut {
            true => {
                let value = self.outgoing(target, own, &name)?;
                Some(format!("core::ptr::write({place}, {value}); "))
            }
            false => None,
        };
        Ok(Some(Lent {
            name,
            value,
            back,
            view: None,
        }))
    }

    fn wrapper(&mut self, name: &str, id: Id) -> Result<String> {
        let path = self.path_of(id)?;
        let named = self.unit.exports.named_type(id)?;
        let shape = named.shape;
        let attribute = if shape.is_non_exhaustive {
            "#[non_exhaustive]\n"
        } else {
            ""
        };
        let kind = &named.kind;
        let reason = match &**kind {
            Kind::Value(it) => {
                return Ok(self.value_text(name, id, it, attribute)? + &self.conversions(id)?);
            }
            Kind::Opaque(Some(it)) => format!(" It is opaque, since {it}."),
            Kind::Opaque(None) => String::new(),
        };
        let is_copy = self.unit.is_copy(id)?;
        let destructor = match (is_copy, &shape.drop) {
            (true, _) => None,
            (false, Some(path)) => Some(self.destructor(path)?),
            (false, None) => return Err(LINEAR.into()),
        };

        let generics = lifetimes(&shape.lifetimes);
        let origin = match named.is_zeroed {
            true => {
                "Only translated code or the zeroed constructors make one, as it has no invariant"
            }
            false => "Only translated code makes one, so it has the invariant that Rattle proved",
        };
        // It takes `Send` and `Sync` away, and lets each lifetime vary only as Rattle's logic does.
        let mut marker = "*mut ()".to_string();
        let (names, variances) = (&shape.lifetimes, &shape.variances);
        if names.len() != variances.len() {
            return Err(format!(
                "the package has {} variances for its {} lifetimes",
                variances.len(),
                names.len()
            ));
        }
        for (it, variance) in names.iter().zip(variances) {
            let _ = match variance {
                Variance::Covariant => write!(marker, ", &{it} ()"),
                Variance::Contravariant => write!(marker, ", fn(&{it} ())"),
                Variance::Invariant => write!(marker, ", fn(&{it} ()) -> &{it} ()"),
            };
        }
        let ty = self.ty(id)?;
        let (derive, field) = match destructor {
            None => ("#[derive(Clone, Copy)]\n", format!("mir::{ty}")),
            // Its methods may write through a `&`, which only this lets them. `mir::` types have no destructor.
            Some(_) => ("", format!("core::cell::UnsafeCell<mir::{ty}>")),
        };
        let docs = docs(&shape.docs, "");
        let mut text = format!(
            "{docs}/// `{path}`. {origin}.{reason}\n{attribute}{derive}#[repr(transparent)]\n\
             pub struct {name}{generics}({inside}{field}, {inside}core::marker::PhantomData<({marker},)>);\n\n",
            inside = self.modules.inside()
        );
        let _ = write!(
            text,
            "impl{generics} core::fmt::Debug for {name}{generics} {{\n    #[inline]\n    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {{\n        f.write_str(\"{name}\")\n    }}\n}}\n\n"
        );
        if let Some(function) = destructor {
            let call = format!("mir::{function}(self.0.get().cast())");
            let _ = write!(
                text,
                "impl{generics} Drop for {name}{generics} {{\n    #[inline]\n    fn drop(&mut self) {{\n        \
                 // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.\n        \
                 unsafe {{ {call} }}\n    }}\n}}\n\n"
            );
        }
        for (marker, is_proved) in [("Send", shape.is_send), ("Sync", shape.is_sync)] {
            if is_proved {
                let _ = write!(
                    text,
                    "// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.\n\
                     unsafe impl{generics} {marker} for {name}{generics} {{}}\n\n"
                );
            }
        }
        // Rust finds it for one that is `Copy`, which has no cell.
        if !is_copy && self.unit.exports.named_type(id)?.is_ref_unwind_safe {
            let _ = write!(
                text,
                "// Its cell is only so that `&` allows what MIR does. Nothing in its MIR changes through a `&`, so a panic between calls\n\
                 // leaves it whole.\n\
                 impl{generics} core::panic::RefUnwindSafe for {name}{generics} {{}}\n\n"
            );
        }
        text += &self.equal_text(name, &generics, id)?;
        Ok(text + &self.conversions(id)?)
    }

    /// Compare numeric fields directly or call the type's own translated comparison.
    fn equal_text(&mut self, name: &str, generics: &str, id: Id) -> Result<String> {
        let named = self.unit.exports.named_type(id)?;
        let (is_copy, is_hash) = (named.is_copy, named.is_hash);
        let all: Vec<_> = named
            .compared
            .iter()
            .map(|path| {
                path.iter()
                    .fold("self.0".to_string(), |s, i| format!("{s}.f{i}"))
            })
            .collect();
        let (equal, is_eq) = if named.is_eq {
            let fields: Vec<_> = all
                .iter()
                .map(|it| format!("{it} == {}", it.replacen("self", "other", 1)))
                .collect();
            let equal = if fields.is_empty() {
                "{ let _ = other; true }".into()
            } else {
                fields.join(" && ")
            };
            (equal, true)
        } else if let Some(eq) = &named.shape.equality {
            let function = self.function(&eq.method_path, &[])?;
            let address = |it: &str| {
                if is_copy {
                    format!("(&raw const {it}.0).cast_mut().cast()")
                } else {
                    format!("{it}.0.get().cast()")
                }
            };
            let call = format!("mir::{function}({}, {})", address("self"), address("other"));
            (
                format!(
                    "// SAFETY: the two live handles supply shared borrows, which may alias.\n        unsafe {{ {call} }}"
                ),
                eq.is_eq,
            )
        } else {
            return Ok(String::new());
        };
        let mut text = format!(
            "impl{generics} PartialEq for {name}{generics} {{\n    #[inline]\n    fn eq(&self, other: &Self) -> bool {{\n        {equal}\n    }}\n}}\n\n"
        );
        if is_eq {
            text += &format!("impl{generics} Eq for {name}{generics} {{}}\n\n");
        }
        if !is_hash {
            return Ok(text);
        }
        let mut hash: Vec<String> = (all.iter())
            .map(|it| format!("core::hash::Hash::hash(&{it}, state);"))
            .collect();
        if hash.is_empty() {
            hash.push("let _ = state;".into());
        }
        text += &format!(
            "impl{generics} core::hash::Hash for {name}{generics} {{\n    #[inline]\n    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {{\n        {}\n    }}\n}}\n\n",
            hash.join("\n        ")
        );
        Ok(text)
    }

    fn conversions(&mut self, id: Id) -> Result<String> {
        let all = self
            .unit
            .exports
            .conversions
            .iter()
            .filter(|it| it.owner == id);
        all.map(|it| self.conversion(it)).collect()
    }

    fn value_text(&mut self, name: &str, id: Id, value: &Value, attribute: &str) -> Result<String> {
        let path = self.path_of(id)?;
        let interface: &Interface = self.interface;
        let shape = &interface.types[&path];
        let is_enum = shape.variants.is_some();
        // `as` gives these in Rust too, but only for an enum with no fields.
        let numbers = &self.unit.program.source.definitions[&path]
            .repr
            .discriminants;
        let is_fieldless = value.variants.iter().all(|(.., parts)| parts.is_empty());
        let tag = value.memory.as_ref().and_then(|it| it.tag);
        let has_numbers =
            is_enum && numbers.len() == value.variants.len() && (is_fieldless || tag.is_some());
        let mut declared = String::new();
        let mut checked = Vec::new();
        for (index, (variant, form, parts)) in value.variants.iter().enumerate() {
            let types = parts
                .iter()
                .map(|part| self.modules.rust(&part.surface))
                .collect::<Result<Vec<_>>>()?;
            let order = match &value.memory {
                Some(it) => it.orders[index].clone(),
                None => (0..parts.len()).collect(),
            };
            checked.push(order.iter().map(|&at| (at, types[at].clone())).collect());
            if let Some(variants) = &shape.variants {
                let number = match has_numbers {
                    true => format!(" = {}", numbers[index]),
                    false => String::new(),
                };
                declared += &docs(&variants[index].docs, "    ");
                // Those of a tuple are in order.
                let types = order.iter().map(|&at| types[at].clone()).collect();
                let parts: Vec<Part> = order.iter().map(|&at| parts[at].clone()).collect();
                if parts.iter().all(|it| it.docs.is_empty()) {
                    let _ = writeln!(
                        declared,
                        "    {}{number},",
                        whole(variant, *form, &parts, types)
                    );
                    continue;
                }
                let (start, end) = match form {
                    Form::Named => (" {", "}"),
                    _ => ("(", ")"),
                };
                let _ = writeln!(declared, "    {variant}{start}");
                for (part, ty) in parts.iter().zip(&types) {
                    let name = match form {
                        Form::Named => format!("{}: ", part.name),
                        _ => String::new(),
                    };
                    let docs = docs(&part.docs, "        ");
                    let _ = writeln!(declared, "{docs}        {name}{ty},");
                }
                let _ = writeln!(declared, "    {end}{number},");
                continue;
            }
            for at in order {
                let name = match form {
                    Form::Tuple => String::new(),
                    _ => format!("{}: ", parts[at].name),
                };
                let docs = docs(&parts[at].docs, "    ");
                let _ = writeln!(declared, "{docs}    pub {name}{},", types[at]);
            }
        }

        let generics = lifetimes(&shape.lifetimes);
        let mut derived = Vec::new();
        let is_copy = self.unit.is_copy(id)?;
        let [partial_eq, eq, hash] = value.traits.comparisons();
        for (is_there, name) in [
            (is_copy || value.traits.clone, "Clone"),
            (is_copy, "Copy"),
            (value.traits.rust_debug, "Debug"),
            (partial_eq, "PartialEq"),
            (eq, "Eq"),
            (hash, "Hash"),
        ] {
            if is_there {
                derived.push(name);
            }
        }
        let mut attributes = match derived[..] {
            [] => String::new(),
            _ => format!("#[derive({})]\n", derived.join(", ")),
        };
        if value.memory.is_some() {
            let align = self.unit.program.source.definitions[&path].repr.align;
            let mut repr = vec![tag.unwrap_or("C").to_string()];
            if align != 1 {
                repr.push(format!("align({align})"));
            }
            attributes += &format!("#[repr({})]\n", repr.join(", "));
        }
        let declaration = match (is_enum, value.variants[0].1) {
            (true, _) => format!("pub enum {name}{generics} {{\n{declared}}}"),
            (false, Form::Tuple) => format!("pub struct {name}{generics}(\n{declared});"),
            (false, _) => format!("pub struct {name}{generics} {{\n{declared}}}"),
        };
        let docs = docs(&shape.docs, "");
        let mut declaration = format!(
            "{docs}/// `{path}`. It has no invariant, so any value will do.\n{attribute}{attributes}{declaration}\n\n"
        );
        if value.memory.is_some() {
            declaration = self.layout_check(name, id, value, &checked, declaration)?;
        }
        Ok(declaration)
    }

    /// Follow the actual calls from exports, impls, shared inputs and view getters. A reference
    /// alone needs neither direction. Keep the caller's policy while writing in the type's module.
    pub(crate) fn value_converter(&mut self, id: Id, direction: Direction) -> Result<String> {
        let how = match direction {
            Direction::IntoMir => "into_mir",
            Direction::FromMir => "from_mir",
        };
        let call = self.converter_of(id, how)?;
        let previous = self.converters.get(&(id, direction)).copied();
        if previous.is_some_and(|strict| strict || !self.no_boundary_alloc) {
            return Ok(call);
        }
        // A later strict caller must check a converter already emitted for a permissive module.
        self.converters
            .insert((id, direction), self.no_boundary_alloc);
        let named = self.unit.exports.named_type(id)?;
        let Kind::Value(value) = &*named.kind else {
            return Err(format!("{} is opaque", named.path));
        };
        let home = self.modules.index(&named.module)?;
        let caller = std::mem::replace(&mut self.modules.at, home);
        let name = &named.name;
        let is_struct = self.is_struct(id)?;
        let mut arms = String::new();
        for (index, (variant, form, parts)) in value.variants.iter().enumerate() {
            let rust = if variant.is_empty() {
                name.clone()
            } else {
                format!("{name}::{variant}")
            };
            let mut fields = Vec::new();
            for (at, part) in parts.iter().enumerate() {
                let field = match direction {
                    Direction::IntoMir => self.incoming(&part.surface, part.id, &format!("f{at}")),
                    Direction::FromMir if is_struct => {
                        self.outgoing(&part.surface, part.id, &format!("it.f{at}"))
                    }
                    Direction::FromMir => self.payload(&part.surface, id, part.id, (index, at)),
                };
                fields.push(field.map_err(|e| format!("field `{rust}.{}`: {e}", part.name))?);
            }
            let (pattern, expression) = match direction {
                Direction::IntoMir => {
                    let names = (0..parts.len()).map(|it| format!("f{it}")).collect();
                    (
                        whole(&rust, *form, parts, names),
                        self.construct(id, index, &fields)?,
                    )
                }
                Direction::FromMir => (index.to_string(), whole(&rust, *form, parts, fields)),
            };
            let _ = writeln!(arms, "        {pattern} => {expression},");
        }
        if previous.is_none() {
            let generics = lifetimes(&named.shape.lifetimes);
            let rust = format!("{name}{generics}");
            let mir = format!("mir::{}", self.ty(id)?);
            let (from, to, matched) = match direction {
                Direction::IntoMir => (rust, mir, "it"),
                Direction::FromMir => {
                    arms += "        _ => rt::unreachable(),\n";
                    (
                        mir,
                        rust,
                        if is_struct {
                            "0"
                        } else {
                            "rt::Enum::variant_of(&it)"
                        },
                    )
                }
            };
            let inside = self.modules.inside();
            let function = self.converter(name, how);
            let _ = writeln!(
                self.modules.texts[home],
                "/// # Safety\n/// Transfer ownership once between Rust and MIR using the matching representation.\n#[inline]\n\
                 {inside}unsafe fn {function}{generics}(it: {from}) -> {to} {{\n    match {matched} {{\n{arms}    }}\n}}\n"
            );
        }
        self.modules.at = caller;
        Ok(call)
    }

    /// Stops the build unless a type has its [`Memory`](rattle_lower::safe::Memory). `fields` has the number and the Rust type of
    /// each variant's fields, in their order.
    fn layout_check(
        &mut self,
        name: &str,
        id: Id,
        value: &Value,
        fields: &[Vec<(usize, String)>],
        mut declaration: String,
    ) -> Result<String> {
        let own = &self.unit.exports.named_type(id)?.shape.lifetimes;
        let generics = lifetimes(own);
        let fixed = lifetimes(&vec!["'static".to_string(); own.len()]);
        let layouts = self.layouts(id)?;
        let mut check = format!(
            "// MIR and Rust use each other's addresses of one.\nconst _: () = {{\n    rt::check_layout::<{name}{fixed}>({}, {});\n",
            number(layouts.each_ref().map(|it| it.size)),
            number(layouts.each_ref().map(|it| it.align))
        );
        let tag = value.memory.as_ref().and_then(|it| it.tag);
        if let Some(tag) = tag {
            let mut tags = String::new();
            for (index, (variant, ..)) in value.variants.iter().enumerate() {
                let mut expected = [String::new(), String::new(), String::new()];
                for (number, layout) in expected.iter_mut().zip(&layouts) {
                    let bits = layout.tags[index]
                        .ok_or_else(|| format!("{name}::{variant} has no tag"))?;
                    *number = format!("{bits}u64");
                }
                let _ = writeln!(tags, "    {variant} = {},", by_layout(expected));
            }
            declaration = format!("rt::checked_enum! {{\n{declaration}{tag} {{\n{tags}}}\n}}\n\n");
        }
        for (index, all) in fields.iter().enumerate() {
            let mut of = format!("{name}{fixed}");
            if let Some(tag) = tag {
                // What the reference says that the variant is, as `offset_of!` can't name it.
                let variant = self.converter(name, &format!("v{index}"));
                let mut types = vec![tag.to_string()];
                types.extend(all.iter().map(|it| it.1.clone()));
                types.extend(
                    own.iter()
                        .map(|it| format!("core::marker::PhantomData<&{it} ()>")),
                );
                let types = types.join(", ");
                let _ = writeln!(
                    check,
                    "    #[repr(C)]\n    struct {variant}{generics}({types});"
                );
                of = format!("{variant}{fixed}");
            }
            for (place, &(at, _)) in all.iter().enumerate() {
                let offset = number(layouts.each_ref().map(|it| it.offsets[index][at]));
                let field = match tag {
                    Some(_) => (place + 1).to_string(),
                    None => value.variants[index].2[at].name.clone(),
                };
                let _ = writeln!(
                    check,
                    "    assert!(core::mem::offset_of!({of}, {field}) == {offset});"
                );
            }
        }
        Ok(declaration + &check + "};\n\n")
    }

    /// What makes MIR's value from a `&` of a type of [`Self::value_text`], which Rust keeps.
    fn shared_text(&mut self, name: &str, id: Id) -> Result<String> {
        let path = self.path_of(id)?;
        let kind = self.unit.exports.named_type(id)?.kind.clone();
        let Kind::Value(value) = &*kind else {
            return Err("it is opaque".into());
        };
        let interface: &Interface = self.interface;
        let shape = &interface.types[&path];
        let mut arms = String::new();
        for (index, (variant, form, parts)) in value.variants.iter().enumerate() {
            let mut fields = Vec::new();
            for (at, part) in parts.iter().enumerate() {
                let field = self.incoming_shared(&part.surface, part.id, &format!("f{at}"));
                let refused = |it| format!("its field `{variant}.{}`: {it}", part.name);
                fields.push(field.map_err(refused)?);
            }
            let rust = match shape.variants {
                Some(_) => format!("{name}::{variant}"),
                None => name.to_string(),
            };
            let names = (0..parts.len()).map(|it| format!("f{it}")).collect();
            let value = self.construct(id, index, &fields)?;
            let _ = writeln!(
                arms,
                "        {} => {value},",
                whole(&rust, *form, parts, names)
            );
        }
        Ok(format!(
            "/// # Safety\n/// Only MIR may have the result, to read while the reference is there. It may not drop it.\n#[inline]\n\
             {}unsafe fn {}{generics}(it: &{name}{generics}) -> mir::{} {{\n    match it {{\n{arms}    }}\n}}\n\n",
            self.modules.inside(),
            self.converter(name, "ref_into_mir"),
            self.ty(id)?,
            generics = lifetimes(&shape.lifetimes),
        ))
    }

    /// The function that drops a value and all that it holds.
    fn destructor(&mut self, path: &str) -> Result<String> {
        let (parameters, result) = self.signature(path, &[])?;
        let is_plain = matches!(parameters[..], [it] if *self.types.get(it) == Type::NonNull)
            && *self.types.get(result) == Type::Unit;
        if !is_plain {
            return Err(format!("its destructor {path} takes more than its address"));
        }
        self.function(path, &[])
    }

    fn conversion(&mut self, conversion: &Conversion) -> Result<String> {
        let it = conversion.source;
        let path = conversion.path;
        let (from, to) = (&conversion.from, &conversion.to);
        let trait_name = it.trait_name.as_str();
        let method = match trait_name {
            "TryFrom" => "try_from",
            "From" => "from",
            _ => return Err(format!("no rule for its `{trait_name}`")),
        };
        let (parameters, result) = self.signature(path, &[])?;
        let [parameter] = parameters[..] else {
            return Err("a conversion takes one argument".into());
        };
        let names = it.arguments.iter().chain([&it.ty]).chain(&it.error);
        let mut names: BTreeSet<&str> = names.flat_map(interface::Type::lifetimes).collect();
        names.retain(|it| !interface::is_elided(it) && *it != "'static");
        let generics = lifetimes(&names.into_iter().map(str::to_owned).collect::<Vec<_>>());

        let argument = self
            .incoming(from, parameter, "value")
            .map_err(|e| format!("impl {trait_name} {path} parameter 'value': {e}"))?;
        let name = self.function(path, &[])?;
        let call = format!("mir::{name}({argument})");
        let (given, error_line) = match &conversion.error {
            None => (to.clone(), String::new()),
            Some(error) => {
                let line = format!("    type Error = {};\n\n", self.modules.rust(error)?);
                (
                    Surface::Result(Box::new(to.clone()), Box::new(error.clone())),
                    line,
                )
            }
        };
        let value = self
            .outgoing(&given, result, &call)
            .map_err(|e| format!("impl {trait_name} {path} return: {e}"))?;
        Ok(format!(
            "impl{generics} {trait_name}<{}> for {} {{\n{error_line}    #[inline]\n    fn {method}(value: {}) -> {} {{\n        \
             // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.\n        unsafe {{ {value} }}\n    }}\n}}\n\n",
            self.modules.rust(from)?,
            self.modules.rust(to)?,
            self.modules.rust(from)?,
            self.modules.rust(&given)?
        ))
    }

    pub fn path_of(&self, id: Id) -> Result<String> {
        match self.types.get(id) {
            Type::Named(path, _) => Ok(path.clone()),
            _ => Err(format!("{} isn't the crate's", self.types.name(id))),
        }
    }

    // ---- Callbacks

    /// The table that stands for a closure of this type, whatever it is.
    pub fn external(&mut self, callback: &Callback) -> Result<String> {
        let index = self.modules.external(callback);
        Ok(format!(
            "rt::table_for::<{}, {}>()",
            self.modules.callback(callback)?,
            external_number(index)
        ))
    }

    /// The arms for Rust's closures of a dispatch that their tables can get to. Such a table is of a borrowed `dyn Fn` or `dyn FnMut`,
    /// which have no supertraits, so any other trait but `Drop` is of the program's own tables. Rattle's compound witness has its
    /// first bound at part 2.
    pub fn external_arms(&mut self, dispatch: &Dispatch) -> Result<String> {
        let mut arms = String::new();
        let own = &self.interface;
        if ![&own.fn_trait, &own.fn_mut_trait, &own.drop_trait].contains(&&dispatch.trait_name) {
            return Ok(arms);
        }
        let Purpose::Call(method) = &dispatch.purpose else {
            return Err(format!(
                "no translation for external callback {:?} dispatch",
                dispatch.purpose
            ));
        };
        let closure = dispatch.trait_name == self.interface.fn_trait
            || dispatch.trait_name == self.interface.fn_mut_trait;
        if !closure || !matches!(dispatch.part, None | Some(2)) {
            return Err(format!(
                "no translation for external callback Drop or compound dispatch `{}`",
                dispatch.trait_name
            ));
        }
        if method.index != 0 || !method.more.is_empty() || method.parameters.len() != 2 {
            return Err(format!(
                "no translation for external callback method {} of `{}`",
                method.index, dispatch.trait_name
            ));
        }
        for (index, (module, callback)) in self.modules.externals.clone().into_iter().enumerate() {
            self.modules.at = module;
            let name = if callback.is_mut {
                &self.interface.fn_mut_trait
            } else {
                &self.interface.fn_trait
            };
            let [_, tuple] = method.parameters[..] else {
                continue;
            };
            if dispatch.trait_name != *name {
                continue;
            }
            let fields = match self.types.get(tuple).clone() {
                Type::Unit => Vec::new(),
                Type::Named(..) => match self.types.variants(tuple)? {
                    [fields] => fields.clone(),
                    _ => continue,
                },
                _ => continue,
            };
            // Another closure's types are no error, but its own that Rust can't have are.
            let mut is_same = fields.len() == callback.parameters.len();
            let own = callback.parameters.iter().zip(fields.iter().copied());
            for (surface, id) in own.chain([(&*callback.result, method.result)]) {
                is_same = is_same
                    && self
                        .unit
                        .is_same(surface, id)
                        .map_err(|error| format!("a callback's `{}`: {error}", surface.rust()))?;
            }
            if !is_same {
                continue;
            }
            // One table can serve multiple modules. Honor every strict user of this callback,
            // even when the first export to register the table allowed allocating conversions.
            let mut origin = None;
            for (_, export) in self.unit.exports.functions() {
                let at = self.modules.index(&export.module)?;
                if self.modules.all[at].no_boundary_alloc
                    && let Some(parameter) = export.parameters.iter().find(
                        |it| matches!(&it.written, Ok(Surface::Callback(own)) if *own == callback),
                    )
                {
                    origin = Some(format!("{} parameter `{}`", export.path, parameter.name));
                    break;
                }
            }
            self.no_boundary_alloc = origin.is_some();
            let origin = origin.as_deref().unwrap_or("external");
            let mut arguments = Vec::new();
            for (at, (surface, &field)) in callback.parameters.iter().zip(&fields).enumerate() {
                let value = format!("a1.f{at}");
                arguments.push(
                    self.outgoing(surface, field, &value)
                        .map_err(|e| format!("{origin} callback argument {at}: {e}"))?,
                );
            }
            let result = self
                .incoming(&callback.result, method.result, "result")
                .map_err(|e| format!("{origin} callback return: {e}"))?;
            let [tuple, given] = [self.ty(tuple)?, self.ty(method.result)?];
            self.modules.callers.insert(
                index,
                format!(
                    "/// Calls Rust's closure for MIR.\n///\n/// # Safety\n/// `a0` has to lead to a `{0}`.\n#[inline]\n\
                     pub(crate) unsafe fn call{index}(a0: *mut u8, a1: {tuple}) -> {given} {{\n    \
                     rt::no_unwind(|| {{ let result = (*a0.cast::<{0}>())({1}); {result} }})\n}}\n\n",
                    self.modules.callback(&callback)?,
                    arguments.join(", "),
                ),
            );
            let number = external_number(index);
            let _ = writeln!(
                arms,
                "{number} => {}::call{index}(a0, a1),",
                self.modules.path(module)
            );
        }
        // Without one, it only calls closures of other types, which are the program's own.
        Ok(arms)
    }

    // ---- Other crates

    /// The Rust that takes the place of a function of a crate that only stands in for a Rust one.
    pub fn stand_in(&mut self, name: &str, path: &str, module: &str) -> Result<String> {
        // Libraries with stand-ins have exactly one module.
        self.no_boundary_alloc = self.modules.all[0].no_boundary_alloc;
        let (own, own_result) = self.signature(path, &[])?;
        let (mut parameters, mut arguments) = (Vec::new(), Vec::new());
        for (index, &id) in own.iter().enumerate() {
            let argument = self
                .stand_in_surface(id)
                .and_then(|it| self.outgoing(&it, id, &format!("a{index}")))
                .map_err(|error| format!("a stand-in can't take its parameter {index}: {error}"))?;
            parameters.push(format!("a{index}: {}", self.ty(id)?));
            arguments.push(argument);
        }
        let result = self
            .stand_in_surface(own_result)
            .and_then(|it| match it {
                Surface::Slice { .. } => Err("nothing says how long its slice lives".into()),
                _ => self.incoming(&it, own_result, "result"),
            })
            .map_err(|error| format!("a stand-in can't give its result: {error}"))?;
        let (_, end) = path.split_once("::").ok_or("it isn't in a crate")?;
        Ok(format!(
            "pub unsafe fn {name}({}) -> {} {{\nrt::no_unwind(|| {{ let result = ::{module}::{end}({}); {result} }})\n}}\n",
            parameters.join(", "),
            self.ty(own_result)?,
            arguments.join(", ")
        ))
    }

    /// The Rust type for one that crosses to a stand-in. There is no source here, and MIR doesn't say where a pointer leads.
    fn stand_in_surface(&mut self, id: Id) -> Result<Surface> {
        let slice = |is_mut| Surface::Slice {
            lifetime: None,
            is_mut,
            element: Box::new(Surface::Scalar("u8".into())),
        };
        let name = self.types.name(id);
        match name.as_str() {
            "core::slice::RefSlice<u8>" => return Ok(slice(false)),
            "core::slice::MutSlice<u8>" => return Ok(slice(true)),
            _ => {}
        }
        let surface = self.unit.surface_of(id)?;
        // The stand-in has no name for these.
        if surface.has_named() {
            return Err(format!("no safe Rust type for {name}"));
        }
        Ok(surface)
    }

    /// What has to stop a build for a target that Rattle's proof says nothing of.
    pub fn target_check(&self) -> Result<String> {
        use rattle_lower::mono::Item;
        let program = &self.unit.program;
        let items = program.items.iter().map(|item| match *item {
            Item::Function(id) => program[id].path,
            Item::Static(id) => program[id].path,
            Item::ThreadLocal(id) => program[id].path,
            Item::Dispatch(id) => &program[id].dispatch.trait_name,
        });
        let types = self.types.ids().filter_map(|id| match self.types.get(id) {
            Type::Named(path, _) | Type::Witness(path, _) => Some(path.as_str()),
            _ => None,
        });
        let interface = self
            .interface
            .functions
            .keys()
            .chain(self.interface.imports.keys())
            .chain(self.interface.types.keys());
        let mut crates: BTreeSet<_> = items
            .chain(types)
            .chain(interface.map(String::as_str))
            .filter_map(|path| path.split_once("::").map(|(name, _)| name))
            .collect();
        crates.extend(self.modules.all.iter().map(|module| module.of.as_str()));
        let mut text = String::new();
        if !self.interface.needs_64bit.is_empty() {
            let message = format!(
                "Rattle recorded 64-bit layout-sensitive code: {}",
                self.interface.needs_64bit.join(", ")
            );
            let _ = writeln!(
                text,
                "#[cfg(target_pointer_width = \"32\")]\ncompile_error!({message:?});"
            );
        }
        for name in crates {
            if rattle_ir::stdlib::names().contains(&name) || self.stand_ins.contains_key(name) {
                continue;
            }
            let Some(targets) = self.interface.targets.get(name) else {
                // Raw MIR translation has no package interface. An unrestricted root omits its own targets.
                if self.modules.all.is_empty() || self.modules.is_own(name) {
                    continue;
                }
                return Err(format!(
                    "no translation for the crate {name}, which has no interface here"
                ));
            };
            // BuildTarget::named in the pinned compiler accepts just this one target.
            // Its MIR proof constrains the layout, including on other hosts using that layout.
            for target in targets {
                if target != "x86_64-linux" {
                    return Err(format!(
                        "unknown target `{target}` in #![targets(...)] of `{name}`"
                    ));
                }
            }
            if !targets.is_empty() {
                let message = format!(
                    "Rattle proved `{name}` only for x86_64-linux, which is 64-bit little-endian"
                );
                let _ = writeln!(
                    text,
                    "#[cfg(not(all(target_pointer_width = \"64\", target_endian = \"little\")))]\ncompile_error!({message:?});"
                );
            }
        }
        Ok(text)
    }
}

/// What makes a value of zeros right on the heap. `rattle-lower` found that zeros are one, in Rust as in MIR.
fn zeroed_text(name: &str) -> String {
    format!(
        "impl {name} {{\n    \
         /// One of zeros, made in place on the heap, so no stack has to hold it.\n    #[inline]\n    \
         pub fn zeroed_box() -> std::boxed::Box<Self> {{\n        \
         // SAFETY: mir2rs checked that zeros are a value of each field, and that Rattle records no invariant of any.\n        \
         unsafe {{ rt::zeroed_box() }}\n    }}\n\n    \
         /// `len` of zeros, made in place on the heap, so no stack has to hold one.\n    #[inline]\n    \
         pub fn zeroed_vec(len: usize) -> std::vec::Vec<Self> {{\n        \
         // SAFETY: as for `zeroed_box`.\n        \
         unsafe {{ rt::zeroed_vec(len) }}\n    }}\n\n    \
         /// One of zeros, made in place on the heap without aborting on allocation failure.\n    #[inline]\n    \
         pub fn try_zeroed_box() -> std::result::Result<std::boxed::Box<Self>, std::collections::TryReserveError> {{\n        \
         // SAFETY: as for `zeroed_box`.\n        \
         unsafe {{ rt::try_zeroed_box() }}\n    }}\n\n    \
         /// `len` zeros, made in place on the heap without aborting on allocation failure.\n    #[inline]\n    \
         pub fn try_zeroed_vec(len: usize) -> std::result::Result<std::vec::Vec<Self>, std::collections::TryReserveError> {{\n        \
         // SAFETY: as for `zeroed_box`.\n        \
         unsafe {{ rt::try_zeroed_vec(len) }}\n    }}\n}}\n\n"
    )
}

/// How Rust declares a `self`, `&self` or `&mut self`.
fn receiver_text(surface: &Surface) -> Result<String> {
    let text = surface.rust();
    match text.strip_suffix("Self") {
        Some(start) => Ok(format!("{start}self")),
        None => Err(format!("no translation for its receiver `{text}`")),
    }
}

/// The source's docs, before what mir2rs says itself. Code in them is Rattle's, and Rust would run it as a test.
pub fn docs(lines: &[String], indent: &str) -> String {
    let mut text = String::new();
    // What ends the code that a line is in.
    let mut end = None;
    for line in lines {
        let rest = line.trim_start();
        let spaces = &line[..line.len() - rest.len()];
        let fence = ["```", "~~~"].into_iter().find(|it| rest.starts_with(it));
        let line = match (fence, end) {
            (Some(it), None) => {
                end = fence;
                format!("{spaces}{it}text")
            }
            (Some(it), Some(other)) if it == other => {
                end = None;
                format!("{spaces}{it}")
            }
            (_, Some(_)) => line.clone(),
            // With four spaces it would be code too.
            (None, None) => format!("{}{rest}", &spaces[..spaces.len().min(3)]),
        };
        let _ = writeln!(text, "{}", format!("{indent}/// {line}").trim_end());
    }
    if let Some(it) = end {
        let _ = writeln!(text, "{indent}/// {it}");
    }
    if !text.is_empty() && indent.is_empty() {
        text += "///\n";
    }
    text
}

pub fn lifetimes(names: &[String]) -> String {
    match names {
        [] => String::new(),
        _ => format!("<{}>", names.join(", ")),
    }
}

/// If Rust's lifetime elision binds every elided output lifetime to a named input lifetime
/// (a named `&'a self` receiver or the sole named input lifetime of the parameters), write that
/// lifetime explicitly on the return type so Rust 1.89+ `mismatched_lifetime_syntaxes` stays clean
/// without suppressing an unknown-on-1.88 lint.
fn normalize_elided_output_lifetimes(
    given: &mut Surface,
    receiver: Option<&Surface>,
    parameters: &[Surface],
) {
    let Some(name) = elided_output_lifetime(receiver, parameters) else {
        return;
    };
    name_elided_lifetimes(given, &name);
}

fn elided_output_lifetime(receiver: Option<&Surface>, parameters: &[Surface]) -> Option<String> {
    if let Some(Surface::Reference { lifetime, .. }) = receiver {
        return lifetime
            .as_deref()
            .filter(|it| *it != "'_")
            .map(str::to_owned);
    }
    let mut slots = Vec::new();
    if let Some(receiver) = receiver {
        collect_input_lifetimes(receiver, &mut slots);
    }
    for parameter in parameters {
        collect_input_lifetimes(parameter, &mut slots);
    }
    let first = slots.first()?.as_deref()?;
    slots
        .iter()
        .all(|slot| slot.as_deref() == Some(first))
        .then(|| first.to_owned())
}

fn collect_input_lifetimes(surface: &Surface, slots: &mut Vec<Option<String>>) {
    let named = |lifetime: &Option<String>| {
        lifetime
            .as_deref()
            .filter(|it| *it != "'_")
            .map(str::to_owned)
    };
    match surface {
        Surface::Reference {
            lifetime, target, ..
        } => {
            slots.push(named(lifetime));
            collect_input_lifetimes(target, slots);
        }
        Surface::Slice {
            lifetime, element, ..
        } => {
            slots.push(named(lifetime));
            collect_input_lifetimes(element, slots);
        }
        Surface::Str { lifetime } => slots.push(named(lifetime)),
        Surface::Named { lifetimes, .. } => {
            for lifetime in lifetimes {
                slots.push((lifetime != "'_").then(|| lifetime.clone()));
            }
        }
        // A callback parameter is `&dyn Fn(...)` with an elided outer reference lifetime;
        // its inner signature is higher-ranked and does not contribute input lifetime slots.
        Surface::Callback(_) => slots.push(None),
        _ => {
            for part in surface.parts() {
                collect_input_lifetimes(part, slots);
            }
        }
    }
}

fn name_elided_lifetimes(surface: &mut Surface, name: &str) {
    match surface {
        Surface::Reference {
            lifetime, target, ..
        } => {
            if lifetime.as_deref().is_none_or(|it| it == "'_") {
                *lifetime = Some(name.to_owned());
            }
            name_elided_lifetimes(target, name);
        }
        Surface::Slice {
            lifetime, element, ..
        } => {
            if lifetime.as_deref().is_none_or(|it| it == "'_") {
                *lifetime = Some(name.to_owned());
            }
            name_elided_lifetimes(element, name);
        }
        Surface::Str { lifetime } => {
            if lifetime.as_deref().is_none_or(|it| it == "'_") {
                *lifetime = Some(name.to_owned());
            }
        }
        Surface::Named {
            lifetimes,
            is_self: false,
            ..
        } => {
            for lifetime in lifetimes {
                if lifetime == "'_" {
                    *lifetime = name.to_owned();
                }
            }
        }
        Surface::Vec(inner) | Surface::Option(inner) | Surface::Range(inner) => {
            name_elided_lifetimes(inner, name);
        }
        Surface::Array { element, .. } => name_elided_lifetimes(element, name),
        Surface::Tuple(fields) => {
            for field in fields {
                name_elided_lifetimes(field, name);
            }
        }
        Surface::Result(ok, err) => {
            name_elided_lifetimes(ok, name);
            name_elided_lifetimes(err, name);
        }
        Surface::Unit
        | Surface::Scalar(_)
        | Surface::Float(_)
        | Surface::MaybeNan(_)
        | Surface::NonZero(_)
        | Surface::String
        | Surface::Named { is_self: true, .. }
        | Surface::Callback(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slice(lifetime: Option<&str>) -> Surface {
        Surface::Slice {
            lifetime: lifetime.map(str::to_owned),
            is_mut: false,
            element: Box::new(Surface::Scalar("u8".into())),
        }
    }

    fn named(name: &str, lifetimes: &[&str], is_self: bool) -> Surface {
        Surface::Named {
            name: name.into(),
            lifetimes: lifetimes.iter().map(|it| (*it).to_owned()).collect(),
            is_self,
            path: name.into(),
        }
    }

    fn reference(lifetime: Option<&str>, target: Surface) -> Surface {
        Surface::Reference {
            lifetime: lifetime.map(str::to_owned),
            is_mut: false,
            target: Box::new(target),
        }
    }

    #[test]
    fn named_single_input_lifetime_is_propagated_to_elided_outputs() {
        let mut given = slice(None);
        normalize_elided_output_lifetimes(&mut given, None, &[slice(Some("'a"))]);
        assert_eq!(given.rust(), "&'a [u8]");

        let mut given = named("EntryRef", &["'_"], false);
        normalize_elided_output_lifetimes(&mut given, None, &[slice(Some("'a"))]);
        assert_eq!(given.rust(), "EntryRef<'a>");

        let mut given = slice(None);
        let param = reference(Some("'a"), named("EntryRef", &["'a"], false));
        normalize_elided_output_lifetimes(&mut given, None, &[param]);
        assert_eq!(given.rust(), "&'a [u8]");

        let mut given = slice(None);
        normalize_elided_output_lifetimes(&mut given, None, &[slice(Some("'static"))]);
        assert_eq!(given.rust(), "&'static [u8]");
    }

    #[test]
    fn named_receiver_and_by_value_self_propagate_to_elided_outputs() {
        let recv = reference(Some("'b"), named("Reader", &["'a"], true));
        let mut given = slice(None);
        normalize_elided_output_lifetimes(&mut given, Some(&recv), &[]);
        assert_eq!(given.rust(), "&'b [u8]");

        let mut given = named("EntryRef", &["'_"], false);
        normalize_elided_output_lifetimes(&mut given, Some(&recv), &[]);
        assert_eq!(given.rust(), "EntryRef<'b>");

        let own_self = named("Own", &[], true);
        let mut given = slice(None);
        normalize_elided_output_lifetimes(&mut given, Some(&own_self), &[slice(Some("'b"))]);
        assert_eq!(given.rust(), "&'b [u8]");
    }

    #[test]
    fn elided_or_multi_lifetime_inputs_leave_elided_outputs_unchanged() {
        // Elided `EntryRef<'_> -> &[u8]` and `&self -> EntryRef<'_>` are clean on Rust 1.89+.
        let mut given = slice(None);
        normalize_elided_output_lifetimes(&mut given, None, &[named("EntryRef", &["'_"], false)]);
        assert_eq!(given.rust(), "&[u8]");

        let recv = reference(None, named("Reader", &["'a"], true));
        let mut given = named("EntryRef", &["'_"], false);
        normalize_elided_output_lifetimes(&mut given, Some(&recv), &[]);
        assert_eq!(given.rust(), "EntryRef<'_>");

        let mut given = slice(None);
        normalize_elided_output_lifetimes(
            &mut given,
            None,
            &[slice(Some("'a")), slice(Some("'b"))],
        );
        assert_eq!(given.rust(), "&[u8]");
    }
}
