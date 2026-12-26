//! Writes functions that safe Rust can call. It refuses one that asks a caller for more than its types say.

use crate::api;
use crate::emit::{Dispatch, Emitter, Purpose, number, short};
use crate::fold;
use crate::interface::{self, Form, Impl, Interface, Shape, Signature, Variant};
use crate::surface::{Callback, Kind, Part, Surface, Traits, Value};
use crate::types::{Id, Type};
use std::collections::BTreeSet;
use std::fmt::Write;
use std::rc::Rc;

type Result<T> = std::result::Result<T, String>;

/// How the pinned Rattle names its closure traits in MIR.
const FN: &str = "#439e1941fee4bcdf";
const FN_MUT: &str = "#3021f60df3e50959";

/// The crates that come with Rattle. It proves them for 64 bits.
const LIBRARY: [&str; 7] = ["access", "alloc", "core", "global", "heap", "os", "std"];

/// What the wrappers' own code uses.
const TAKEN: [&str; 16] = [
    "Option", "Some", "None", "Result", "Ok", "Err", "TryFrom", "From", "Drop", "Send", "Sync",
    "Copy", "Clone", "Self", "Vec", "String",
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

/// `Name`, `Name(..)` or `Name { field: .. }`.
fn whole(name: &str, form: Form, parts: &[Part], values: Vec<String>) -> String {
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
        let mut names = Vec::new();
        for (at, module) in self.modules.all.iter().enumerate() {
            self.modules.at = at;
            let mut own = BTreeSet::new();
            for path in &module.exports {
                let owner = self
                    .interface
                    .functions
                    .get(path)
                    .and_then(|it| it.owner.as_ref());
                // Two types may each have a method of this name.
                let name = match owner {
                    Some(owner) => {
                        format!("{}::{}", owner.ty.path().unwrap_or_default(), short(path))
                    }
                    None => short(path),
                };
                if !own.insert(name) {
                    let of = self.modules.of(at);
                    return Err(format!("two exports{of} are called {}", short(path)));
                }
                let text = self
                    .export(path)
                    .map_err(|error| format!("can't export {path}: {error}"))?;
                self.modules.texts[at] += &text;
            }
            names.push(own);
        }
        // A type's conversions may need another type.
        let mut done = 0;
        while let Some(wrapped) = self.modules.wrapped.get(done) {
            done += 1;
            let (name, id, at) = (wrapped.name.clone(), wrapped.id, wrapped.module);
            self.modules.at = at;
            let others = self.modules.wrapped[..done - 1].iter();
            let mut others = others.filter(|it| it.module == at && it.name == name);
            if let Some(other) = others.next().map(|it| it.id) {
                return Err(self.one_name(other, id, at)?);
            }
            if TAKEN.contains(&name.as_str()) || !names[at].insert(name.clone()) {
                let of = self.modules.of(at);
                return Err(format!("can't export a type{of} that is called {name}"));
            }
            let text = self
                .wrapper(&name, id)
                .map_err(|error| format!("can't export the type {name}: {error}"))?;
            self.modules.texts[at] += &text;
        }
        // Only an export lends, so each type is there by now. One may need another.
        let mut done = 0;
        while let Some(&id) = self.shared.get(done) {
            done += 1;
            let wrapped = self.modules.wrapped.iter().find(|it| it.id == id);
            let Some((name, at)) = wrapped.map(|it| (it.name.clone(), it.module)) else {
                return Err(format!("{} has no Rust type", self.types.name(id)));
            };
            self.modules.at = at;
            let text = self
                .shared_text(&name, id)
                .map_err(|error| format!("can't lend the type {name}: {error}"))?;
            self.modules.texts[at] += &text;
        }
        Ok(())
    }

    /// Why a module can't have both of these types.
    pub fn one_name(&self, one: Id, two: Id, module: usize) -> Result<String> {
        let [one, two] = [self.path_of(one)?, self.path_of(two)?];
        let of = self.modules.of(module);
        Ok(format!(
            "can't export {one} and {two}, which have one name in Rust{of}"
        ))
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
        signature.check_elided()?;
        let own_type = signature.owner.as_ref().map(|it| &it.ty);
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
        // The body has names of its own, so that none of the source's can hide what it uses.
        let (mut places, mut names) = (Vec::new(), Vec::new());
        let mut has_callback = false;
        let (mut own_receiver, mut surfaces) = (None, Vec::new());
        let mut values = Vec::new();
        // What MIR only has for the call, and what Rust gets back after it.
        let (mut before, mut after) = (String::new(), String::new());
        if let Some(receiver) = &signature.receiver {
            let surface = Surface::read(receiver, own_type)?;
            parameters.push(receiver_text(&surface)?);
            values.push(match self.lent(&surface, own[0], "self")? {
                Some(it) => it.add(&mut before, &mut after),
                None => self.incoming(&surface, own[0], "self")?,
            });
            own_receiver = Some(surface);
        }
        for (index, (parameter, &id)) in signature
            .parameters
            .iter()
            .zip(&own[receiver_count..])
            .enumerate()
        {
            check_name(index, &parameter.name)?;
            let surface = Surface::read(&parameter.ty, own_type)?;
            let name = format!("a{index}");
            let is_callback = matches!(surface, Surface::Callback(_));
            has_callback |= is_callback;
            places.push(format!("{}{name}", if is_callback { "mut " } else { "" }));
            names.push(parameter.name.clone());
            parameters.push(format!(
                "{}: {}",
                parameter.name,
                self.modules.rust(&surface)
            ));
            values.push(match self.lent(&surface, id, &name)? {
                Some(it) => it.add(&mut before, &mut after),
                None => self.incoming(&surface, id, &name)?,
            });
            surfaces.push((parameter.name.clone(), surface));
        }
        let result = Surface::read(&signature.result, own_type)?;
        // The callback is only there until the function returns.
        if self.may_borrow(&result) {
            if has_callback {
                return Err("its result could keep the callback".into());
            }
            if !before.is_empty() {
                return Err("its result could keep a value that MIR only has for the call".into());
            }
        }
        let name = self.function(path, &[])?;
        let values = values.join(", ");
        // Rust's closures aren't compiled for another set, so MIR that calls one stays with the build's own.
        let call = match has_callback {
            true => format!("mir::{name}({values})"),
            false => fold::call(&name, &values),
        };
        let value = match before.is_empty() {
            true => self.outgoing(&result, own_result, &call)?,
            false => format!(
                "{before}let result = {call}; {after}{}",
                self.outgoing(&result, own_result, "result")?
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
        let generics = lifetimes(&signature.lifetimes);
        let (start, end) = match (&signature.owner, &owner) {
            (Some(it), Some(surface)) => (
                format!(
                    "impl{} {} {{\n",
                    lifetimes(&it.lifetimes),
                    self.modules.rust(surface)
                ),
                "}\n",
            ),
            _ => (String::new(), ""),
        };
        let text = format!(
            "{start}{docs}/// `{path}`. Rattle proved that its MIR has no undefined behavior{ends}, whatever the arguments.\n#[inline]\npub fn {}{generics}({}) -> {} {{\n{binding}    \
             // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.\n    unsafe {{ {value} }}\n}}\n{end}\n",
            short(path),
            parameters.join(", "),
            self.modules.rust(&result),
        );
        self.api.functions.push(api::Function {
            path: path.to_string(),
            module: self.modules.name(),
            name: short(path),
            docs: signature.docs.clone(),
            owner,
            receiver: own_receiver,
            parameters: surfaces,
            result,
            is_total: signature.is_total,
        });
        Ok(text)
    }

    /// What a reference leads to, if Rust lays that out in its own way. MIR then gets a value of its own, and gives it back
    /// if it may have changed. It is gone after the call, so the lifetime mustn't have a name that something longer could
    /// share.
    fn lent(&mut self, surface: &Surface, id: Id, place: &str) -> Result<Option<Lent>> {
        let Surface::Reference {
            lifetime,
            is_mut,
            target,
        } = surface
        else {
            return Ok(None);
        };
        let own = self.target(target)?;
        if !self.is_lent(target, own)? {
            return Ok(None);
        }
        self.check(surface, id)?;
        if lifetime.as_ref().is_some_and(|it| it != "'_") {
            return Err(format!(
                "`{}` could be kept after the call, for which alone MIR has what it leads to",
                surface.rust()
            ));
        }
        if !self.is_shallow(target, own, false)? {
            return Err(format!(
                "each call would convert every element of a `Vec` in `{}`. Take it by value",
                surface.rust()
            ));
        }
        // For the call, MIR's value and Rust's lead to the same blocks.
        if !is_mut && !self.is_shallow(target, own, true)? {
            return Err(format!(
                "`{}` leads to an opaque type that isn't `Copy` or to a `&mut`, of which MIR can't have a second one",
                surface.rust()
            ));
        }
        // Nothing unwinds between the two, so nobody sees the place without its value.
        let value = match is_mut {
            true => self.incoming(target, own, &format!("core::ptr::read({place})"))?,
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
        Ok(Some(Lent { name, value, back }))
    }

    fn wrapper(&mut self, name: &str, id: Id) -> Result<String> {
        let path = self.path_of(id)?;
        let interface: &Interface = self.interface;
        let shape = &interface.types[&path];
        let kind = self.kind(id)?;
        let described = self.describe(name, &path, id)?;
        self.api.types.push(described);
        let reason = match &*kind {
            Kind::Value(it) => {
                return Ok(self.value_text(name, id, it)? + &self.conversions(id)?);
            }
            Kind::Opaque(Some(it)) => format!(" It is opaque, since {it}."),
            Kind::Opaque(None) => String::new(),
        };
        let is_copy = self.is_copy(id)?;
        let destructor = match (is_copy, &shape.drop) {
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
        let docs = docs(&shape.docs, "");
        let mut text = format!(
            "{docs}/// `{path}`. Only translated code makes one, so it has the invariant that Rattle proved.{reason}\n{derive}#[repr(transparent)]\n\
             pub struct {name}{generics}({inside}{field}, {inside}core::marker::PhantomData<({marker},)>);\n\n",
            inside = self.modules.inside()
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
        if self.is_eq(id)? {
            text += &self.equal_text(name, &generics, id)?;
        }
        Ok(text + &self.conversions(id)?)
    }

    /// The `==` that Rattle derives for a type of numbers, and a hash of the same ones unless the crate has its own.
    fn equal_text(&mut self, name: &str, generics: &str, id: Id) -> Result<String> {
        let all = self.numbers(id, "self.0")?.unwrap_or_default();
        let equal: Vec<String> = all
            .iter()
            .map(|it| format!("{it} == {}", it.replacen("self", "other", 1)))
            .collect();
        let equal = match equal.is_empty() {
            true => "{ let _ = other; true }".to_string(),
            false => equal.join(" && "),
        };
        let mut text = format!(
            "impl{generics} PartialEq for {name}{generics} {{\n    #[inline]\n    fn eq(&self, other: &Self) -> bool {{\n        {equal}\n    }}\n}}\n\n\
             impl{generics} Eq for {name}{generics} {{}}\n\n"
        );
        if !self.is_hash(id)? {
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

    /// The conversions from and to a type, unless another type's text already has them.
    fn conversions(&mut self, id: Id) -> Result<String> {
        let interface: &Interface = self.interface;
        let path = self.path_of(id)?;
        let is_own = |it: &interface::Type| it.path() == Some(&path);
        let mut text = String::new();
        for (index, it) in interface.impls.iter().enumerate() {
            let mut types = it.arguments.iter().chain([&it.ty]);
            // One may be between two of the crate's types.
            if types.any(|it| it.any(&is_own)) && self.converted.insert(index) {
                text += &self.conversion(it)?;
            }
        }
        Ok(text)
    }

    /// What a public type of the crate is in Rust, or why it can't be anything.
    pub fn kind(&mut self, id: Id) -> Result<Rc<Kind>> {
        match self.kinds.get(&id) {
            Some(Some(it)) => return it.clone(),
            Some(None) => return Err(format!("{} holds itself", self.types.name(id))),
            None => {}
        }
        self.kinds.insert(id, None);
        let kind = self.find_kind(id).map(Rc::new);
        self.kinds.insert(id, Some(kind.clone()));
        kind
    }

    fn find_kind(&mut self, id: Id) -> Result<Kind> {
        let path = self.path_of(id)?;
        let interface: &Interface = self.interface;
        let name = path.split("::").next().unwrap_or_default();
        if self.stand_ins.contains_key(name) {
            return Err(format!(
                "{path} is of a crate that a Rust module stands in for"
            ));
        }
        let shape = interface
            .types
            .get(&path)
            .ok_or_else(|| format!("{path} isn't a public type of the crate"))?;
        if let Some(it) = shape.generics.first() {
            return Err(format!(
                "no translation for its generic parameter or bound `{it}`"
            ));
        }
        if let Some(field) = shape.exposed.first() {
            return Err(format!("its invariant mentions its public field `{field}`"));
        }
        if let Some(variants) = &shape.variants {
            return Ok(Kind::Value(self.value(id, &path, shape, variants)?));
        }
        if shape.fields.is_empty() || shape.fields.iter().any(|it| !it.is_public) {
            return Ok(Kind::Opaque(None));
        }
        let is_tuple = shape.fields[0].name == "0";
        let only = Variant {
            name: String::new(),
            docs: Vec::new(),
            form: if is_tuple { Form::Tuple } else { Form::Named },
            fields: shape.fields.clone(),
            ghosts: shape.ghosts.clone(),
        };
        Ok(match self.value(id, &path, shape, &[only]) {
            Ok(it) => Kind::Value(it),
            Err(error) => Kind::Opaque(Some(error)),
        })
    }

    /// Safe Rust can make any value of a type with these variants, so none may break what Rattle's proof assumes of one.
    fn value(&mut self, id: Id, path: &str, shape: &Shape, variants: &[Variant]) -> Result<Value> {
        let part = |variant: &str, field: &str| match variant {
            "" => format!("its field `{field}`"),
            _ => format!("its field `{variant}.{field}`"),
        };
        let whole = |variant: &str| match variant {
            "" => "it".to_string(),
            _ => format!("its variant `{variant}`"),
        };
        if shape.has_owns {
            return Err("its own `Owns` can be an invariant, which safe Rust could break".into());
        }
        for variant in variants {
            if let Some(ghost) = variant.ghosts.first() {
                return Err(format!(
                    "{} has the invariant `{ghost}`, which safe Rust could break",
                    whole(&variant.name)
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

        let mut markers = [true, true];
        let mut traits = Traits::ALL;
        let mut is_exact = shape.variants.is_none() && self.is_struct(id)?;
        let (mut found, mut owners) = (Vec::new(), 0);
        for (variant, own) in variants.iter().zip(&own) {
            if own.len() != variant.fields.len() {
                return Err(format!(
                    "{} has {} fields in its MIR",
                    whole(&variant.name),
                    own.len()
                ));
            }
            let mut parts = Vec::new();
            for (field, &own) in variant.fields.iter().zip(own) {
                let (ty, docs) = (&field.ty, field.docs.clone());
                let field = &field.name;
                let refused = |error: String| format!("{}: {error}", part(&variant.name, field));
                let surface = Surface::read(ty, None).map_err(refused)?;
                if surface.has_reference() || matches!(surface, Surface::Callback(_)) {
                    let place = if shape.variants.is_some() {
                        "an enum"
                    } else {
                        "a struct"
                    };
                    return Err(refused(format!("no translation for `{ty}` in {place}")));
                }
                self.check(&surface, own).map_err(refused)?;
                markers[0] &= self.is_marked(&surface, own, true)?;
                markers[1] &= self.is_marked(&surface, own, false)?;
                // This also finds what a type in it can't be.
                traits = traits.and(self.traits_of(&surface, own).map_err(refused)?);
                is_exact &= self.is_exact(&surface, own).map_err(refused)?;
                owners += usize::from(self.has_drop(&surface, own)?);
                parts.push(Part {
                    name: field.clone(),
                    docs,
                    surface,
                    id: own,
                });
            }
            found.push((variant.name.clone(), variant.form, parts));
        }
        for (marker, in_rust, is_proved) in [
            ("Send", markers[0], shape.is_send),
            ("Sync", markers[1], shape.is_sync),
        ] {
            if in_rust && !is_proved {
                return Err(format!("Rust would make it `{marker}`, and Rattle doesn't"));
            }
        }

        // The crate's own comparison may be another one than Rust would derive.
        for name in &shape.implements {
            if !shape.has_own(name) {
                continue;
            }
            match name.as_str() {
                "PartialEq" => {
                    traits.partial_eq = false;
                    traits.eq = false;
                }
                "Eq" => traits.eq = false,
                "Hash" => traits.hash = false,
                "Clone" => traits.clone = false,
                "Debug" => traits.debug = false,
                _ => return Err(format!("no rule for its `{name}`")),
            }
        }

        let count = own[0].len();
        let order = match self.types.program.definitions[path].repr.orders.first() {
            Some(it) if !it.is_empty() => it.clone(),
            _ => (0..count).collect(),
        };
        // Fields that have only numbers keep their order, and so do two that Rust drops, in the order that it declares them.
        let is_ordered = order.is_sorted() || (variants[0].form == Form::Named && owners < 2);
        Ok(Value {
            variants: found,
            order: (is_exact && is_ordered).then_some(order),
            traits,
        })
    }

    /// A Rust type with the same variants or fields, and what makes a value of either from one of the other.
    fn value_text(&mut self, name: &str, id: Id, value: &Value) -> Result<String> {
        let path = self.path_of(id)?;
        let interface: &Interface = self.interface;
        let shape = &interface.types[&path];
        let is_enum = shape.variants.is_some();
        // `as` gives these in Rust too, but only for an enum with no fields.
        let numbers = &self.types.program.definitions[&path].repr.discriminants;
        let is_fieldless = value.variants.iter().all(|(.., parts)| parts.is_empty());
        let has_numbers = is_enum && numbers.len() == value.variants.len() && is_fieldless;
        let is_struct = self.is_struct(id)?;

        let (mut declared, mut into, mut from) = (String::new(), String::new(), String::new());
        for (index, (variant, form, parts)) in value.variants.iter().enumerate() {
            let refused = |part: &Part, error: String| {
                format!("its field `{variant}.{}`: {error}", part.name)
            };
            let (mut types, mut incoming, mut outgoing) = (Vec::new(), Vec::new(), Vec::new());
            for (at, part) in parts.iter().enumerate() {
                let (surface, own) = (&part.surface, part.id);
                types.push(self.modules.rust(surface));
                let value = self.incoming(surface, own, &format!("f{at}"));
                incoming.push(value.map_err(|it| refused(part, it))?);
                let value = match is_struct {
                    true => self.outgoing(surface, own, &format!("it.f{at}")),
                    false => self.payload(surface, id, own, (index, at)),
                };
                outgoing.push(value.map_err(|it| refused(part, it))?);
            }
            let whole = |name: &str, values| whole(name, *form, parts, values);
            let rust = match is_enum {
                true => format!("{name}::{variant}"),
                false => name.to_string(),
            };
            let names = (0..parts.len()).map(|it| format!("f{it}")).collect();
            let value_of_mir = self.construct(id, index, &incoming)?;
            let _ = writeln!(into, "        {} => {value_of_mir},", whole(&rust, names));
            let _ = writeln!(from, "        {index} => {},", whole(&rust, outgoing));
            if let Some(variants) = &shape.variants {
                let number = match has_numbers {
                    true => format!(" = {}", numbers[index]),
                    false => String::new(),
                };
                declared += &docs(&variants[index].docs, "    ");
                if parts.iter().all(|it| it.docs.is_empty()) {
                    let _ = writeln!(declared, "    {}{number},", whole(variant, types));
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
                let _ = writeln!(declared, "    {end},");
                continue;
            }
            let order = match &value.order {
                Some(it) => it.clone(),
                None => (0..parts.len()).collect(),
            };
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
        let ty = self.ty(id)?;
        let mut derived = Vec::new();
        let is_copy = self.is_copy(id)?;
        for (is_there, name) in [
            (is_copy || value.traits.clone, "Clone"),
            (is_copy, "Copy"),
            (value.traits.debug, "Debug"),
            (value.traits.partial_eq, "PartialEq"),
            (value.traits.partial_eq && value.traits.eq, "Eq"),
            (
                value.traits.partial_eq && value.traits.eq && value.traits.hash,
                "Hash",
            ),
        ] {
            if is_there {
                derived.push(name);
            }
        }
        let mut attributes = match derived[..] {
            [] => String::new(),
            _ => format!("#[derive({})]\n", derived.join(", ")),
        };
        let mut check = String::new();
        if value.order.is_some() {
            attributes += &match self.types.program.definitions[&path].repr.align {
                1 => "#[repr(C)]\n".to_string(),
                align => format!("#[repr(C, align({align}))]\n"),
            };
            let fixed = vec!["'static".to_string(); shape.lifetimes.len()];
            let fixed = format!("{name}{}", lifetimes(&fixed));
            let layouts = self.layouts(id)?;
            check = format!(
                "// MIR and Rust use each other's addresses of one.\nconst _: () = {{\n    rt::check_layout::<{fixed}>({}, {});\n",
                number(layouts[0].size, layouts[1].size),
                number(layouts[0].align, layouts[1].align)
            );
            for (at, part) in value.variants[0].2.iter().enumerate() {
                let offset = number(layouts[0].offsets[0][at], layouts[1].offsets[0][at]);
                let field = &part.name;
                let _ = writeln!(
                    check,
                    "    assert!(core::mem::offset_of!({fixed}, {field}) == {offset});"
                );
            }
            check += "};\n\n";
        }
        let declaration = match (is_enum, value.variants[0].1) {
            (true, _) => format!("pub enum {name}{generics} {{\n{declared}}}"),
            (false, Form::Tuple) => format!("pub struct {name}{generics}(\n{declared});"),
            (false, _) => format!("pub struct {name}{generics} {{\n{declared}}}"),
        };
        let variant = match is_struct {
            true => "0",
            false => "rt::Enum::variant_of(&it)",
        };
        let docs = docs(&shape.docs, "");
        Ok(format!(
            "{docs}/// `{path}`. It has no invariant, so any value will do.\n{attributes}{declaration}\n\n{check}\
             /// # Safety\n/// Only MIR may have the result, which owns what this did.\n#[inline]\n\
             {inside}unsafe fn {name}__into_mir{generics}(it: {name}{generics}) -> mir::{ty} {{\n    match it {{\n{into}    }}\n}}\n\n\
             /// # Safety\n/// The value has to be MIR's, which may not use it again.\n#[inline]\n\
             {inside}unsafe fn {name}__from_mir{generics}(it: mir::{ty}) -> {name}{generics} {{\n    match {variant} {{\n{from}        \
             _ => rt::unreachable(),\n    }}\n}}\n\n",
            inside = self.modules.inside()
        ))
    }

    /// What makes MIR's value from a `&` of a type of [`Self::value_text`], which Rust keeps.
    fn shared_text(&mut self, name: &str, id: Id) -> Result<String> {
        let path = self.path_of(id)?;
        let kind = self.kind(id)?;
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
             {}unsafe fn {name}__ref_into_mir{generics}(it: &{name}{generics}) -> mir::{} {{\n    match it {{\n{arms}    }}\n}}\n\n",
            self.modules.inside(),
            self.ty(id)?,
            generics = lifetimes(&shape.lifetimes),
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
            (Surface::Option(inner) | Surface::Vec(inner), Type::Named(_, arguments)) => {
                self.is_marked(inner, arguments[0], is_send)?
            }
            (Surface::Array { element, .. }, &Type::Array(own, _)) => {
                self.is_marked(element, own, is_send)?
            }
            (Surface::Tuple(fields), Type::Named(_, arguments)) => {
                let mut all = true;
                for (surface, &own) in fields.iter().zip(arguments) {
                    all &= self.is_marked(surface, own, is_send)?;
                }
                all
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

    /// `TryFrom` or `From`. An interface has no other, as they aren't safe Rust's to call.
    fn conversion(&mut self, it: &Impl) -> Result<String> {
        let method = match it.trait_name.as_str() {
            "TryFrom" => "try_from",
            "From" => "from",
            _ => return Err(format!("no rule for its `{}`", it.trait_name)),
        };
        let [argument] = &it.arguments[..] else {
            return Err(format!("its `{}` isn't of one type", it.trait_name));
        };
        let whole = format!("{}<{argument}> for {}", it.trait_name, it.ty);
        let refused = |error: String| format!("its `{whole}`: {error}");
        if self.is_internal(argument) {
            return Ok(String::new());
        }
        if it.is_bounded {
            return Err(refused("no translation for its bounds".into()));
        }
        let from = Surface::read(argument, None).map_err(refused)?;
        let to = Surface::read(&it.ty, None).map_err(refused)?;
        self.conversion_text(it, method, &from, &to)
            .map_err(refused)
    }

    /// Whether it is another crate's type that nothing which is exported has. Rust has no such type to convert.
    fn is_internal(&self, ty: &interface::Type) -> bool {
        let Some((of, _)) = ty.path().and_then(|it| it.split_once("::")) else {
            return false;
        };
        let start = format!("{of}::");
        !ty.path()
            .is_some_and(|it| self.interface.types.contains_key(it))
            && !self.modules.is_own(of)
            && !LIBRARY.contains(&of)
            && self
                .types
                .program
                .functions
                .keys()
                .any(|it| it.starts_with(&start))
    }

    fn conversion_text(
        &mut self,
        it: &Impl,
        method: &str,
        from: &Surface,
        to: &Surface,
    ) -> Result<String> {
        let trait_name = it.trait_name.as_str();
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
        let names = it.arguments.iter().chain([&it.ty]);
        let mut names: BTreeSet<&str> = names.flat_map(interface::Type::lifetimes).collect();
        names.retain(|it| !interface::is_elided(it) && *it != "'static");
        let generics = lifetimes(&names.into_iter().map(str::to_owned).collect::<Vec<_>>());

        let argument = self.incoming(from, parameter, "value")?;
        let name = self.function(path, &[])?;
        let call = format!("mir::{name}({argument})");
        let mut given_error = None;
        let (given, error_line) = match error {
            None => (to.clone(), String::new()),
            Some(error) => {
                // The source doesn't say what it is, except in words that may name another type.
                let error = self
                    .surface_of(error)
                    .map_err(|it| format!("its error: {it}"))?;
                let line = format!("    type Error = {};\n\n", self.modules.rust(&error));
                given_error = Some(error.clone());
                (Surface::Result(Box::new(to.clone()), Box::new(error)), line)
            }
        };
        let value = self.outgoing(&given, result, &call)?;
        self.api.conversions.push(api::Conversion {
            from: from.clone(),
            to: to.clone(),
            error: given_error,
        });
        Ok(format!(
            "impl{generics} {trait_name}<{}> for {} {{\n{error_line}    #[inline]\n    fn {method}(value: {}) -> {} {{\n        \
             // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.\n        unsafe {{ {value} }}\n    }}\n}}\n\n",
            self.modules.rust(from),
            self.modules.rust(to),
            self.modules.rust(from),
            self.modules.rust(&given)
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
        for surface in callback.named() {
            let id = self.target(surface)?;
            self.wrap(surface, id);
        }
        let index = self.modules.external(callback);
        Ok(format!(
            "rt::table_for::<{}, {}>()",
            self.modules.callback(callback),
            external_number(index)
        ))
    }

    /// The arms of a dispatch that call Rust's closures. An impl that Rust's don't have gets none, and aborts. The library
    /// has names for the crate's types, so what converts them is there.
    pub fn external_arms(&mut self, dispatch: &Dispatch) -> Result<String> {
        let mut arms = String::new();
        let Purpose::Call(method) = &dispatch.purpose else {
            return Ok(arms);
        };
        for (index, (module, callback)) in self.modules.externals.clone().into_iter().enumerate() {
            self.modules.at = module;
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
            // Another closure's types are no error, but its own that Rust can't have are.
            let mut is_same = fields.len() == callback.parameters.len();
            let own = callback.parameters.iter().zip(fields.iter().copied());
            for (surface, id) in own.chain([(&*callback.result, method.result)]) {
                is_same = is_same
                    && self
                        .is_same(surface, id)
                        .map_err(|error| format!("a callback's `{}`: {error}", surface.rust()))?;
            }
            if !is_same {
                continue;
            }
            let mut arguments = Vec::new();
            for (at, (surface, &field)) in callback.parameters.iter().zip(&fields).enumerate() {
                let value = format!("a1.f{at}");
                arguments.push(self.outgoing(surface, field, &value)?);
            }
            let result = self.incoming(&callback.result, method.result, "result")?;
            let [tuple, given] = [self.ty(tuple)?, self.ty(method.result)?];
            self.modules.callers.insert(
                index,
                format!(
                    "/// Calls Rust's closure for MIR.\n///\n/// # Safety\n/// `a0` has to lead to a `{0}`.\n#[inline]\n\
                     pub(crate) unsafe fn call{index}(a0: *mut u8, a1: {tuple}) -> {given} {{\n    \
                     rt::no_unwind(|| {{ let result = (*a0.cast::<{0}>())({1}); {result} }})\n}}\n\n",
                    self.modules.callback(&callback),
                    arguments.join(", "),
                ),
            );
            let number = external_number(index);
            let _ = writeln!(
                arms,
                "        {number} => {}::call{index}(a0, a1),",
                self.modules.path(module)
            );
        }
        Ok(arms)
    }

    // ---- Other crates

    /// The Rust that takes the place of a function of a crate that only stands in for a Rust one.
    pub fn stand_in(&mut self, name: &str, path: &str, module: &str) -> Result<String> {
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
            "pub unsafe fn {name}({}) -> {} {{\n    rt::no_unwind(|| {{ let result = ::{module}::{end}({}); {result} }})\n}}\n",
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
        let surface = self.surface_of(id)?;
        // The stand-in has no name for these.
        if surface.has_named() {
            return Err(format!("no safe Rust type for {name}"));
        }
        Ok(surface)
    }

    /// What has to stop a build for a target that Rattle's proof says nothing of.
    pub fn target_check(&self) -> Result<String> {
        let mut text = String::new();
        for name in &self.crates {
            if LIBRARY.contains(&name.as_str()) || self.stand_ins.contains_key(name) {
                continue;
            }
            let targets = self.interface.targets.get(name);
            if !self.modules.is_own(name) && targets.is_none() {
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

/// How Rust declares a `self`, `&self` or `&mut self`.
fn receiver_text(surface: &Surface) -> Result<String> {
    let text = surface.rust();
    match text.strip_suffix("Self") {
        Some(start) => Ok(format!("{start}self")),
        None => Err(format!("no translation for its receiver `{text}`")),
    }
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

/// Rattle reserves each word that Rust does, so any plain name will do.
fn check_name(index: usize, name: &str) -> Result<()> {
    let is_plain = name.starts_with(|it: char| it.is_ascii_alphabetic() || it == '_')
        && name
            .chars()
            .all(|it| it.is_ascii_alphanumeric() || it == '_')
        && name.contains(|it| it != '_');
    if is_plain {
        return Ok(());
    }
    let number = index + 1;
    Err(match name {
        "_" => format!("its parameter {number} has no name, which a caller would need"),
        _ => format!("its parameter {number} is called `{name}`, which isn't a plain name"),
    })
}

/// The source's docs, before what mir2rs says itself. Code in them is Rattle's, and Rust would run it as a test.
fn docs(lines: &[String], indent: &str) -> String {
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

fn lifetimes(names: &[String]) -> String {
    match names {
        [] => String::new(),
        _ => format!("<{}>", names.join(", ")),
    }
}
