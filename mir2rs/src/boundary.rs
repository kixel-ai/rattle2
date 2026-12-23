//! Writes functions that safe Rust can call. It refuses one that asks a caller for more than its types say.

use crate::emit::{Dispatch, Emitter, Purpose, short};
use crate::interface::{Impl, Interface, Signature};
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
const TAKEN: [&str; 4] = ["Option", "Result", "TryFrom", "From"];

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
            if !names.insert(short(path)) {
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
        let (own, own_result) = self.signature(path, &[])?;
        if own.len() != signature.parameters.len() {
            return Err("its MIR has another number of parameters".into());
        }

        let mut parameters = Vec::new();
        let mut lines = String::new();
        let mut values = Vec::new();
        for (index, (text, id)) in signature.parameters.iter().zip(own).enumerate() {
            let surface = Surface::parse(text)?;
            let name = format!("a{index}");
            if let Surface::Callback(_) = surface {
                let _ = writeln!(lines, "    let mut {name} = {name};");
            }
            parameters.push(format!("{name}: {}", surface.rust()));
            values.push(self.incoming(&surface, id, &name)?);
        }
        let result = match &signature.result {
            Some(text) => Surface::parse(text)?,
            None => Surface::Unit,
        };
        // The callback is only there until the function returns.
        if !lines.is_empty() && result.may_borrow() {
            return Err("its result could keep the callback".into());
        }
        let name = self.function(path, &[])?;
        let call = format!("mir::{name}({})", values.join(", "));
        let value = self.outgoing(&result, own_result, &call)?;
        let generics = lifetimes(&signature.lifetimes);
        Ok(format!(
            "/// `{path}`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.\npub fn {}{generics}({}) -> {} {{\n{lines}    \
             // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.\n    unsafe {{ {value} }}\n}}\n\n",
            short(path),
            parameters.join(", "),
            result.rust(),
        ))
    }

    fn wrapper(&mut self, name: &str, id: Id) -> Result<String> {
        let path = self.path_of(id)?;
        let interface: &Interface = self.interface;
        let shape = &interface.types[&path];
        let has = |derive: &str| shape.derives.iter().any(|it| it == derive);
        if let Some(it) = shape.generics.first() {
            return Err(format!(
                "no translation for its generic parameter or bound `{it}`"
            ));
        }
        if let Some(field) = shape.exposed.first() {
            return Err(format!("its invariant mentions its public field `{field}`"));
        }
        if !has("Copy") {
            return Err(match has("Drop") {
                true => "no translation for a type that isn't `Copy`".into(),
                false => "it is linear, and safe Rust can forget a value. Give it `Copy` or `Drop`"
                    .into(),
            });
        }

        let generics = lifetimes(&shape.lifetimes);
        let mut marker = "*mut ()".to_string();
        for it in &shape.lifetimes {
            let _ = write!(marker, ", fn(&{it} ()) -> &{it} ()");
        }
        let ty = self.ty(id)?;
        // Nothing here says whether another thread may have one, or whether a longer lifetime may become shorter.
        let mut text = format!(
            "/// `{path}`. Only translated code makes one, so it has the invariant that Rattle proved.\n#[derive(Clone, Copy)]\n\
             pub struct {name}{generics}(mir::{ty}, core::marker::PhantomData<({marker},)>);\n\n"
        );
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
            "impl{generics} {trait_name}<{}> for {} {{\n{error_line}    fn {method}(value: {}) -> {} {{\n        \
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
            if *name != self.interface.name {
                return Err(format!(
                    "no translation for the crate {name}, which has no interface here"
                ));
            }
            if let Some(targets) = self.interface.targets.get(name) {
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
