//! Writes functions that safe Rust can call. It refuses one that asks a caller for more than its types say.

use crate::emit::{Dispatch, Emitter, Purpose, short};
use crate::interface::{Form, Impl, Interface, Shape, Signature, Written};
use crate::ops::Scalar;
use crate::surface::{Callback, Surface};
use crate::types::{Id, Type};
use std::collections::BTreeSet;
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

/// How the pinned Rattle names its closure traits in MIR.
const FN: &str = "#439e1941fee4bcdf";
const FN_MUT: &str = "#3021f60df3e50959";

/// The crates that come with Rattle. It proves them for 64 bits.
const LIBRARY: [&str; 7] = ["access", "alloc", "core", "global", "heap", "os", "std"];

/// What the wrappers' own code uses.
const TAKEN: [&str; 15] = [
    "Option", "Some", "None", "Result", "Ok", "Err", "TryFrom", "From", "Drop", "Send", "Sync",
    "Copy", "Clone", "Self", "Vec",
];

const LINEAR: &str = "it is linear, and safe Rust can forget a value. Give it `Copy` or `Drop`";

/// A value that MIR only has for one call.
struct Lent {
    name: String,
    value: String,
    /// What gives it back.
    back: Option<String>,
}

impl Lent {
    /// Its address, after these statements.
    fn add(self, before: &mut String, after: &mut String) -> String {
        let _ = write!(before, "let mut {} = {}; ", self.name, self.value);
        *after += &self.back.unwrap_or_default();
        format!("(&raw mut {}).cast::<u8>()", self.name)
    }
}

/// A closure that safe Rust passes. Its table's number counts down from the largest.
pub fn external_number(index: usize) -> u32 {
    u32::MAX - index as u32
}

impl Emitter<'_, '_> {
    /// The safe functions at these paths, and the types and conversions that their callers need.
    pub fn library(&mut self, exports: &[String]) -> Result<String> {
        self.check_closure_traits()?;
        let mut text = String::new();
        let mut names = BTreeSet::new();
        for path in exports {
            let owner = self
                .interface
                .functions
                .get(path)
                .and_then(|it| it.owner.as_ref());
            // Two types may each have a method of this name.
            let name = match owner {
                Some(owner) => format!("{}::{}", owner.ty.paths.concat(), short(path)),
                None => short(path),
            };
            if !names.insert(name) {
                return Err(format!("two exports are called {}", short(path)));
            }
            text += &self
                .export(path)
                .map_err(|error| format!("can't export {path}: {error}"))?;
        }
        // A type's conversions may need another type.
        let mut done = 0;
        while let Some(wrapped) = self.wrapped.get(done) {
            done += 1;
            let (name, id) = (wrapped.name.clone(), wrapped.id);
            if TAKEN.contains(&name.as_str()) || !names.insert(name.clone()) {
                return Err(format!("can't export a type that is called {name}"));
            }
            text += &self
                .wrapper(&name, id)
                .map_err(|error| format!("can't export the type {name}: {error}"))?;
        }
        Ok(text)
    }

    /// The pin fixes these names, but a new pin could change them.
    fn check_closure_traits(&self) -> Result<()> {
        for (path, it) in &self.types.program.impls {
            let expected = if path.ends_with("::FnMut") {
                FN_MUT
            } else if path.ends_with("::Fn") {
                FN
            } else {
                continue;
            };
            if it.trait_name != expected {
                return Err(format!(
                    "the closure {path} has the trait {}, which isn't the one that mir2rs knows",
                    it.trait_name
                ));
            }
        }
        Ok(())
    }

    fn export(&mut self, path: &str) -> Result<String> {
        let interface: &Interface = self.interface;
        let signature = interface
            .functions
            .get(path)
            .ok_or("it isn't a public function of the crate")?;
        check_contract(signature)?;
        let owner = match &signature.owner {
            Some(it) => {
                let surface = Surface::read(&it.ty, None)?;
                let id = self.target(&surface)?;
                self.wrap(&surface, id);
                Some(surface)
            }
            None => None,
        };
        let (own, own_result) = self.signature(path, &[])?;
        let receiver_count = usize::from(signature.receiver.is_some());
        if own.len() != receiver_count + signature.parameters.len() {
            return Err("its MIR has another number of parameters".into());
        }

        let mut parameters = Vec::new();
        let mut lines = String::new();
        let mut values = Vec::new();
        // What MIR only has for the call, and what Rust gets back after it.
        let (mut before, mut after) = (String::new(), String::new());
        if let Some(receiver) = &signature.receiver {
            let surface = receiver_surface(receiver, owner.as_ref())?;
            parameters.push(receiver.text.clone());
            values.push(match self.lent(&surface, own[0], "self")? {
                Some(it) => it.add(&mut before, &mut after),
                None => self.incoming(&surface, own[0], "self")?,
            });
        }
        for (index, (written, &id)) in signature
            .parameters
            .iter()
            .zip(&own[receiver_count..])
            .enumerate()
        {
            let surface = Surface::read(written, owner.as_ref())?;
            let name = format!("a{index}");
            if let Surface::Callback(_) = surface {
                let _ = writeln!(lines, "    let mut {name} = {name};");
            }
            parameters.push(format!("{name}: {}", surface.rust()));
            values.push(match self.lent(&surface, id, &name)? {
                Some(it) => it.add(&mut before, &mut after),
                None => self.incoming(&surface, id, &name)?,
            });
        }
        let result = match &signature.result {
            Some(written) => Surface::read(written, owner.as_ref())?,
            None => Surface::Unit,
        };
        // The callback is only there until the function returns.
        if self.may_borrow(&result) {
            if !lines.is_empty() {
                return Err("its result could keep the callback".into());
            }
            if !before.is_empty() {
                return Err(
                    "its result could keep a `Vec` or an enum that MIR only has for the call"
                        .into(),
                );
            }
        }
        let name = self.function(path, &[])?;
        let call = format!("mir::{name}({})", values.join(", "));
        let value = match before.is_empty() {
            true => self.outgoing(&result, own_result, &call)?,
            false => format!(
                "{before}let result = {call}; {after}{}",
                self.outgoing(&result, own_result, "result")?
            ),
        };
        let generics = lifetimes(&signature.lifetimes);
        let (start, end) = match (&signature.owner, &owner) {
            (Some(it), Some(surface)) => (
                format!("impl{} {} {{\n", lifetimes(&it.lifetimes), surface.rust()),
                "}\n",
            ),
            _ => (String::new(), ""),
        };
        Ok(format!(
            "{start}/// `{path}`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.\n#[inline]\npub fn {}{generics}({}) -> {} {{\n{lines}    \
             // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.\n    unsafe {{ {value} }}\n}}\n{end}\n",
            short(path),
            parameters.join(", "),
            result.rust(),
        ))
    }

    /// A `&mut Vec<u8>`, or a `&` to an enum, for which MIR gets a value of its own. It is gone after the call, so the
    /// lifetime mustn't have a name that something longer could share.
    fn lent(&mut self, surface: &Surface, id: Id, place: &str) -> Result<Option<Lent>> {
        let (lifetime, lent) = match surface {
            Surface::VecMut { lifetime } => {
                self.check(surface, id)?;
                let value = self.vec_incoming(&format!("core::mem::take({place})"))?;
                let back = self.vec_outgoing(&format!("lent_{place}"))?;
                let lent = Lent {
                    name: format!("lent_{place}"),
                    value,
                    back: Some(format!("*{place} = {back}; ")),
                };
                (lifetime, lent)
            }
            Surface::Reference {
                lifetime,
                is_mut: false,
                target,
            } => {
                let own = self.target(target)?;
                // One that isn't `Copy` would have two owners.
                if self.variants_of(own).is_none() || !self.is_copy(own)? {
                    return Ok(None);
                }
                self.check(surface, id)?;
                let lent = Lent {
                    name: format!("lent_{place}"),
                    value: self.incoming(target, own, &format!("(*{place})"))?,
                    back: None,
                };
                (lifetime, lent)
            }
            _ => return Ok(None),
        };
        match lifetime {
            Some(it) if it != "'_" => Err(format!(
                "`{}` could be kept after the call, for which alone MIR has what it leads to",
                surface.rust()
            )),
            _ => Ok(Some(lent)),
        }
    }

    fn wrapper(&mut self, name: &str, id: Id) -> Result<String> {
        let path = self.path_of(id)?;
        let interface: &Interface = self.interface;
        let shape = &interface.types[&path];
        if let Some(it) = shape.generics.first() {
            return Err(format!(
                "no translation for its generic parameter or bound `{it}`"
            ));
        }
        if let Some(field) = shape.exposed.first() {
            return Err(format!("its invariant mentions its public field `{field}`"));
        }
        if shape.variants.is_some() {
            return Ok(self.enumeration(name, id, &path, shape)? + &self.conversions(name)?);
        }
        let destructor = match (self.is_copy(id)?, &shape.drop) {
            (true, _) => None,
            (false, Some(path)) => Some(self.destructor(path)?),
            (false, None) => return Err(LINEAR.into()),
        };

        let generics = lifetimes(&shape.lifetimes);
        let mut marker = "*mut ()".to_string();
        for it in &shape.lifetimes {
            let _ = write!(marker, ", fn(&{it} ()) -> &{it} ()");
        }
        let ty = self.ty(id)?;
        let (derive, field) = match destructor {
            None => ("#[derive(Clone, Copy)]\n", format!("mir::{ty}")),
            // Its methods may write through a `&`, which only this lets them. `mir::` types have no destructor.
            Some(_) => ("", format!("core::cell::UnsafeCell<mir::{ty}>")),
        };
        // The marker takes `Send` and `Sync` away, and keeps a longer lifetime from becoming shorter.
        let mut text = format!(
            "/// `{path}`. Only translated code makes one, so it has the invariant that Rattle proved.\n{derive}#[repr(transparent)]\n\
             pub struct {name}{generics}({field}, core::marker::PhantomData<({marker},)>);\n\n"
        );
        if let Some(function) = destructor {
            let _ = write!(
                text,
                "impl{generics} Drop for {name}{generics} {{\n    #[inline]\n    fn drop(&mut self) {{\n        \
                 // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.\n        \
                 unsafe {{ mir::{function}(self.0.get().cast()) }}\n    }}\n}}\n\n"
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
        Ok(text + &self.conversions(name)?)
    }

    /// The conversions from and to a type, unless another type's text already has them.
    fn conversions(&mut self, name: &str) -> Result<String> {
        let interface: &Interface = self.interface;
        let mut text = String::new();
        for (index, it) in interface.impls.iter().enumerate() {
            let mentions = |text: &str| {
                text.split(|it: char| !it.is_ascii_alphanumeric() && it != '_')
                    .any(|it| it == name)
            };
            // One may be between two of the crate's types.
            if (mentions(&it.trait_text) || mentions(&it.type_text)) && self.converted.insert(index)
            {
                text += &self.conversion(it)?;
            }
        }
        Ok(text)
    }

    /// A Rust enum with the same variants, and what makes a value of either from one of the other. Safe Rust can make
    /// any of its values, so none may break what Rattle's proof assumes of one.
    fn enumeration(&mut self, name: &str, id: Id, path: &str, shape: &Shape) -> Result<String> {
        let variants = shape.variants.as_deref().unwrap_or_default();
        if shape.has_owns {
            return Err("its own `Owns` can be an invariant, which safe Rust could break".into());
        }
        for variant in variants {
            if let Some(ghost) = variant.ghosts.first() {
                return Err(format!(
                    "its variant `{}` has the invariant `{ghost}`, which safe Rust could break",
                    variant.name
                ));
            }
        }
        let is_copy = self.is_copy(id)?;
        match &shape.drop {
            _ if is_copy => {}
            None => return Err(LINEAR.into()),
            // Rust then drops what each field has, as this does.
            Some(it) if *it == format!("{path}::impl-Drop::drop") => {}
            Some(_) => {
                return Err("it has a destructor of its own, which Rust wouldn't run".into());
            }
        }
        let own = self.types.variants(path, &[])?;
        if own.len() != variants.len() || own.is_empty() {
            return Err(format!("its MIR has {} variants", own.len()));
        }
        // `as` gives these in Rust too, but only for an enum with no fields.
        let numbers = &self.types.program.definitions[path].repr.discriminants;
        let has_numbers = numbers.len() == own.len() && own.iter().all(Vec::is_empty);
        let is_struct = self.is_struct(id)?;

        let mut markers = [true, true];
        let (mut declared, mut into, mut from) = (String::new(), String::new(), String::new());
        for (index, (variant, own)) in variants.iter().zip(&own).enumerate() {
            if own.len() != variant.fields.len() {
                return Err(format!(
                    "its variant `{}` has {} fields in its MIR",
                    variant.name,
                    own.len()
                ));
            }
            let (mut types, mut incoming, mut outgoing) = (Vec::new(), Vec::new(), Vec::new());
            for (at, ((field, ty), &own)) in variant.fields.iter().zip(own).enumerate() {
                let refused =
                    |error: String| format!("its field `{}.{field}`: {error}", variant.name);
                let surface = Surface::parse(ty).map_err(refused)?;
                if surface.has_reference() || matches!(surface, Surface::Callback(_)) {
                    return Err(refused(format!("no translation for `{ty}` in an enum")));
                }
                self.check(&surface, own).map_err(refused)?;
                markers[0] &= self.is_marked(&surface, own, true)?;
                markers[1] &= self.is_marked(&surface, own, false)?;
                types.push(surface.rust());
                let value = self.incoming(&surface, own, &format!("f{at}"));
                incoming.push(value.map_err(refused)?);
                let value = match is_struct {
                    true => self.outgoing(&surface, own, &format!("it.f{at}")),
                    false => self.payload(&surface, id, own, (index, at)),
                };
                outgoing.push(value.map_err(refused)?);
            }
            // `Name`, `Name(..)` or `Name { field: .. }`.
            let whole = |parts: Vec<String>| match variant.form {
                Form::Unit => variant.name.clone(),
                Form::Tuple => format!("{}({})", variant.name, parts.join(", ")),
                Form::Named => {
                    let fields = variant.fields.iter().zip(&parts);
                    let fields: Vec<String> = fields
                        .map(|((it, _), part)| format!("{it}: {part}"))
                        .collect();
                    format!("{} {{ {} }}", variant.name, fields.join(", "))
                }
            };
            let number = match has_numbers {
                true => format!(" = {}", numbers[index]),
                false => String::new(),
            };
            let names = (0..own.len()).map(|it| format!("f{it}")).collect();
            let value = self.construct(id, index, &incoming)?;
            let _ = writeln!(declared, "    {}{number},", whole(types));
            let _ = writeln!(into, "        {name}::{} => {value},", whole(names));
            let _ = writeln!(from, "        {index} => {name}::{},", whole(outgoing));
        }
        for (marker, in_rust, is_proved) in [
            ("Send", markers[0], shape.is_send),
            ("Sync", markers[1], shape.is_sync),
        ] {
            if in_rust && !is_proved {
                return Err(format!("Rust would make it `{marker}`, and Rattle doesn't"));
            }
        }

        let derive = if is_copy {
            "#[derive(Clone, Copy)]\n"
        } else {
            ""
        };
        let generics = lifetimes(&shape.lifetimes);
        let ty = self.ty(id)?;
        let variant = match is_struct {
            true => "0",
            false => "rt::Enum::variant_of(&it)",
        };
        Ok(format!(
            "/// `{path}`. It has no invariant, so any value will do.\n{derive}pub enum {name}{generics} {{\n{declared}}}\n\n\
             /// # Safety\n/// Only MIR may have the result, which owns what the enum did.\n#[inline]\n\
             unsafe fn {name}__into_mir{generics}(it: {name}{generics}) -> mir::{ty} {{\n    match it {{\n{into}    }}\n}}\n\n\
             /// # Safety\n/// The value has to be MIR's, which may not use it again.\n#[inline]\n\
             unsafe fn {name}__from_mir{generics}(it: mir::{ty}) -> {name}{generics} {{\n    match {variant} {{\n{from}        \
             _ => rt::unreachable(),\n    }}\n}}\n\n"
        ))
    }

    /// Whether Rust's type is `Send`, or else `Sync`.
    fn is_marked(&self, surface: &Surface, id: Id, is_send: bool) -> Result<bool> {
        Ok(match (surface, self.types.get(id)) {
            (Surface::Named { .. }, Type::Named(path, _)) => {
                let shape = &self.interface.types[path];
                if is_send {
                    shape.is_send
                } else {
                    shape.is_sync
                }
            }
            // A `&[T]` is `Send` if a `T` is `Sync`.
            (
                Surface::Slice {
                    is_mut, element, ..
                },
                Type::Named(_, arguments),
            ) => self.is_marked(element, arguments[0], is_send && *is_mut)?,
            (Surface::Option(inner), Type::Named(_, arguments)) => {
                self.is_marked(inner, arguments[0], is_send)?
            }
            (Surface::Result(ok, err), Type::Named(_, arguments)) => {
                self.is_marked(ok, arguments[0], is_send)?
                    && self.is_marked(err, arguments[1], is_send)?
            }
            _ => true,
        })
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

    /// `TryFrom` or `From`. Other traits aren't safe Rust's to call, so they don't matter.
    fn conversion(&mut self, it: &Impl) -> Result<String> {
        let trait_text = it.trait_text.trim();
        let (trait_name, method) = if trait_text.starts_with("TryFrom") {
            ("TryFrom", "try_from")
        } else if trait_text.starts_with("From") {
            ("From", "from")
        } else {
            return Ok(String::new());
        };
        let whole = format!("{trait_text} for {}", it.type_text);
        let argument = trait_text[trait_name.len()..]
            .trim()
            .strip_prefix('<')
            .and_then(|it| it.strip_suffix('>'));
        let Some(argument) = argument else {
            return Ok(String::new());
        };
        let refused = |error: String| format!("its `{whole}`: {error}");
        if it.is_bounded {
            return Err(refused("no translation for its bounds".into()));
        }
        let from = Surface::parse(argument).map_err(refused)?;
        let to = Surface::parse(&it.type_text).map_err(refused)?;
        self.conversion_text(it, trait_name, method, &from, &to)
            .map_err(refused)
    }

    fn conversion_text(
        &mut self,
        it: &Impl,
        trait_name: &str,
        method: &str,
        from: &Surface,
        to: &Surface,
    ) -> Result<String> {
        let start = format!("{}::impl-{trait_name}-", it.module);
        let end = format!("::{method}");
        let program = self.types.program;
        let mut found = Vec::new();
        for (path, function) in &program.functions {
            if !path.starts_with(&start)
                || !path.ends_with(&end)
                || path[start.len()..path.len() - end.len()].contains("::")
                || function.generics.parameters > 0
            {
                continue;
            }
            let (parameters, result) = self.signature(path, &[])?;
            let [parameter] = parameters[..] else {
                continue;
            };
            let (own, error) = match (trait_name, self.types.get(result)) {
                ("TryFrom", Type::Named(_, arguments)) if arguments.len() == 2 => {
                    (arguments[0], Some(arguments[1]))
                }
                ("From", _) => (result, None),
                _ => continue,
            };
            if self.check(from, parameter).is_ok() && self.check(to, own).is_ok() {
                found.push((path, parameter, result, error));
            }
        }
        let [(path, parameter, result, error)] = found[..] else {
            return Err(format!("its MIR has {} functions for it", found.len()));
        };

        let mut names = BTreeSet::new();
        for text in [&it.trait_text, &it.type_text] {
            for part in text.split('\'').skip(1) {
                let end = part.find(|it: char| !it.is_ascii_alphanumeric() && it != '_');
                names.insert(format!("'{}", &part[..end.unwrap_or(part.len())]));
            }
        }
        names.retain(|it| it != "'_" && it != "'static");
        let generics = lifetimes(&names.into_iter().collect::<Vec<_>>());

        let argument = self.incoming(from, parameter, "value")?;
        let name = self.function(path, &[])?;
        let call = format!("mir::{name}({argument})");
        let (given, error_line) = match error {
            None => (to.clone(), String::new()),
            Some(error) => {
                let error = self.error_surface(error)?;
                let line = format!("    type Error = {};\n\n", error.rust());
                (Surface::Result(Box::new(to.clone()), Box::new(error)), line)
            }
        };
        let value = self.outgoing(&given, result, &call)?;
        Ok(format!(
            "impl{generics} {trait_name}<{}> for {} {{\n{error_line}    #[inline]\n    fn {method}(value: {}) -> {} {{\n        \
             // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.\n        unsafe {{ {value} }}\n    }}\n}}\n\n",
            from.rust(),
            to.rust(),
            from.rust(),
            given.rust()
        ))
    }

    /// The source doesn't say what a `TryFrom`'s error is, except in words that may name another type.
    fn error_surface(&self, id: Id) -> Result<Surface> {
        let own = self.types.get(id);
        match (own, Scalar::of(own)) {
            (Type::Unit, _) => Ok(Surface::Unit),
            (_, Some(Scalar::Bool | Scalar::Number(_))) => Ok(Surface::Scalar(self.types.name(id))),
            _ => Err(format!(
                "no safe Rust type for its error {}",
                self.types.name(id)
            )),
        }
    }

    fn path_of(&self, id: Id) -> Result<String> {
        match self.types.get(id) {
            Type::Named(path, _) => Ok(path.clone()),
            _ => Err(format!("{} isn't the crate's", self.types.name(id))),
        }
    }

    // ---- Callbacks

    /// The table that stands for a closure of this type, whatever it is.
    pub fn external(&mut self, callback: &Callback) -> Result<String> {
        let own = Callback {
            lifetime: None,
            ..callback.clone()
        };
        let index = match self.externals.iter().position(|it| *it == own) {
            Some(index) => index,
            None => {
                self.externals.push(own.clone());
                self.externals.len() - 1
            }
        };
        Ok(format!(
            "rt::table_for::<{}, {}>()",
            own.rust(),
            external_number(index)
        ))
    }

    /// The arms of a dispatch that call Rust's closures. An impl that Rust's don't have gets none, and aborts.
    pub fn external_arms(&mut self, dispatch: &Dispatch) -> Result<String> {
        let mut arms = String::new();
        let Purpose::Call(method) = &dispatch.purpose else {
            return Ok(arms);
        };
        for (index, callback) in self.externals.clone().into_iter().enumerate() {
            let name = if callback.is_mut { FN_MUT } else { FN };
            let [_, tuple] = method.parameters[..] else {
                continue;
            };
            if dispatch.trait_name != name || method.index != 0 || !method.more.is_empty() {
                continue;
            }
            let fields = match self.types.get(tuple).clone() {
                Type::Unit => Vec::new(),
                Type::Named(path, arguments) => {
                    match self.types.variants(&path, &arguments)?.as_slice() {
                        [fields] => fields.clone(),
                        _ => continue,
                    }
                }
                _ => continue,
            };
            let mut is_same = fields.len() == callback.parameters.len()
                && self.check(&callback.result, method.result).is_ok();
            for (surface, &field) in callback.parameters.iter().zip(&fields) {
                is_same &= self.check(surface, field).is_ok();
            }
            if !is_same {
                continue;
            }
            let mut arguments = Vec::new();
            for (at, (surface, &field)) in callback.parameters.iter().zip(&fields).enumerate() {
                arguments.push(self.outgoing(surface, field, &format!("a1.f{at}"))?);
            }
            let result = self.incoming(&callback.result, method.result, "result")?;
            let _ = writeln!(
                arms,
                "        {} => rt::no_unwind(|| {{ let result = (*a0.cast::<{}>())({}); {result} }}),",
                external_number(index),
                callback.rust(),
                arguments.join(", "),
            );
        }
        Ok(arms)
    }

    // ---- Other crates

    /// The Rust that takes the place of a function of a crate that only stands in for a Rust one.
    pub fn stand_in(&mut self, name: &str, path: &str, module: &str) -> Result<String> {
        let (own, own_result) = self.signature(path, &[])?;
        let mut parameters = Vec::new();
        for (index, id) in own.iter().chain([&own_result]).enumerate() {
            match Scalar::of(self.types.get(*id)) {
                Some(Scalar::Bool | Scalar::Number(_)) => {}
                _ => {
                    return Err(format!(
                        "a stand-in takes and gives only numbers and `bool`, and not {}",
                        self.types.name(*id)
                    ));
                }
            }
            if index < own.len() {
                parameters.push(format!("a{index}: {}", self.ty(*id)?));
            }
        }
        let arguments: Vec<String> = (0..own.len()).map(|it| format!("a{it}")).collect();
        let (_, end) = path.split_once("::").ok_or("it isn't in a crate")?;
        Ok(format!(
            "pub unsafe fn {name}({}) -> {} {{\n    rt::no_unwind(|| ::{module}::{end}({}))\n}}\n",
            parameters.join(", "),
            self.ty(own_result)?,
            arguments.join(", ")
        ))
    }

    /// What has to stop a build for a target that Rattle's proof says nothing of.
    pub fn target_check(&self) -> Result<String> {
        let mut text = String::new();
        for name in &self.crates {
            if LIBRARY.contains(&name.as_str()) || self.stand_ins.contains_key(name) {
                continue;
            }
            let targets = self.interface.targets.get(name);
            if *name != self.interface.name && targets.is_none() {
                return Err(format!(
                    "no translation for the crate {name}, which has no interface here"
                ));
            }
            if let Some(targets) = targets.filter(|it| !it.is_empty()) {
                let _ = writeln!(
                    text,
                    "#[cfg(not(target_pointer_width = \"64\"))]\ncompile_error!(\"Rattle proved `{name}` only for {}, which has 64 bits\");\n",
                    targets.join(", ")
                );
            }
        }
        Ok(text)
    }
}

/// The type of `self`, `&self` or `&mut self`.
fn receiver_surface(receiver: &Written, owner: Option<&Surface>) -> Result<Surface> {
    let text = &receiver.text;
    let refused = || format!("no translation for its receiver `{text}`");
    let start = text.strip_suffix("self").ok_or_else(refused)?;
    let written = Written {
        text: format!("{start}Self"),
        paths: receiver.paths.clone(),
    };
    Surface::read(&written, owner).map_err(|_| refused())
}

fn check_contract(signature: &Signature) -> Result<()> {
    if signature.is_unsafe {
        return Err("it is `unsafe`".into());
    }
    if let Some(it) = signature.generics.first() {
        return Err(format!(
            "no translation for its generic parameter or bound `{it}`"
        ));
    }
    for clause in &signature.clauses {
        match clause.as_str() {
            // These only promise something.
            "ensures" | "total_if" | "panics_only_if" => {}
            "requires" | "requires*" => {
                return Err(format!(
                    "it has a `{clause}`, which safe Rust can't prove. Take a type whose invariant says the same"
                ));
            }
            _ => return Err(format!("no translation for its `{clause}`")),
        }
    }
    Ok(())
}

fn lifetimes(names: &[String]) -> String {
    match names {
        [] => String::new(),
        _ => format!("<{}>", names.join(", ")),
    }
}
