//! What a crate's package exports, by the signatures that its interface has.

use crate::config::OfVec;
use crate::describe::{Describer, Description, Function};
use crate::element::{Element, Elements};
use crate::emit::Emitter;
use crate::shell::{self, Parameter, Shell};
use rattle_ir::interface::{self, Access, Interface, Signature};
use rattle_ir::surface::{STRING, Surface, VEC};
use rattle_ir::types::{Result, Type};
use std::collections::{BTreeMap, BTreeSet};

pub struct Module<'i> {
    describer: Describer<'i>,
    elements: Elements,
    /// The shells, by the numbers of the exports that they call.
    shells: BTreeMap<usize, Shell>,
    /// How many exports there are.
    count: usize,
}

impl<'i> Module<'i> {
    /// `library` has the elements that the library has functions for.
    pub fn new(interface: &'i Interface, library: &[Element]) -> Self {
        Module {
            describer: Describer::new(interface),
            elements: Elements::new(library),
            shells: BTreeMap::new(),
            count: 0,
        }
    }

    /// Exports the functions of a `Vec` of this element.
    pub fn export_vec(
        &mut self,
        emitter: &mut Emitter,
        interface: &Interface,
        of: &OfVec,
        element: &Element,
    ) -> Result<()> {
        for path in element.functions(of) {
            self.export(emitter, interface, path, None, Some(element))?;
        }
        Ok(())
    }

    /// Exports the functions of each `Vec` that an export has and that the library, whose interface this is, hasn't.
    pub fn export_vecs(
        &mut self,
        emitter: &mut Emitter,
        (library, of): (&Interface, &OfVec),
    ) -> Result<()> {
        let mut done = BTreeSet::new();
        loop {
            let others = self
                .elements
                .others(emitter, self.describer.interface, &done)?;
            if others.is_empty() {
                return Ok(());
            }
            for it in others {
                self.export_vec(emitter, library, of, &it)?;
                done.insert(it.ty);
            }
        }
    }

    /// Exports the function at a path, whose signature is in `interface`. A generic one is of a `Vec`, and is for one element.
    pub fn export(
        &mut self,
        emitter: &mut Emitter,
        interface: &Interface,
        path: &str,
        name: Option<&str>,
        element: Option<&Element>,
    ) -> Result<()> {
        let signature = interface.functions.get(path);
        let signature =
            signature.ok_or_else(|| format!("{path} isn't a public function of the crate"))?;
        check(signature, element.is_some()).map_err(|error| format!("in {path}: {error}"))?;
        let last = path.rsplit("::").next().unwrap_or(path);
        let own_type = signature.owner.as_ref().map(|it| &it.ty);
        let owner = match own_type {
            Some(it) => Some(Surface::read(it, None)?),
            None => None,
        };
        let (call, own) = match (&owner, element) {
            (Some(Surface::Named { name, .. }), None) => {
                (format!("{name}::{last}"), format!("{name}_{last}"))
            }
            (Some(it), _) => {
                return Err(format!("no translation for a method of `{}`", it.rust()));
            }
            (None, Some(it)) => (
                format!("{last}<{}>", it.name),
                format!("Vec_{}_{last}", it.js_name),
            ),
            (None, None) => (last.to_string(), last.to_string()),
        };
        let name = name.map_or(own, str::to_string);
        let arguments = match element {
            Some(it) => it.arguments(emitter, path)?,
            None => Vec::new(),
        };

        let (own, own_result, vars) =
            emitter
                .export(path, &arguments, &name)
                .map_err(|error| match element {
                    Some(it) => format!("in what a `Vec<{}>` needs: {error}", it.name),
                    None => error,
                })?;
        let number = self.count;
        self.count += 1;
        let read = |ty: &interface::Type| match element {
            Some(it) => filled(ty, &it.surface),
            None => whole(ty, |it| Surface::read(it, own_type)),
        };
        let mut surfaces = Vec::new();
        if let Some(it) = &signature.receiver {
            surfaces.push(("self_", Surface::read(it, own_type)?));
        }
        for it in &signature.parameters {
            surfaces.push((&it.name, read(&it.ty)?));
        }
        if surfaces.len() != own.len() {
            return Err(format!("{path} has {} parameters in its MIR", own.len()));
        }
        let within = |error| format!("in {path}: {error}");
        let (mut given, mut parameters, mut changes) = (Vec::new(), Vec::new(), Vec::new());
        let mut rest = &vars[..];
        for (at, ((name, surface), id)) in surfaces.iter().zip(own).enumerate() {
            if let Surface::Reference { is_mut: true, .. } | Surface::Slice { is_mut: true, .. } =
                surface
            {
                changes.push(at);
            }
            let vars;
            (vars, rest) = rest.split_at(emitter.form(id)?.pointers);
            let pieces = self.elements.pieces(emitter, surface, id, vars, (0, &[]));
            given.push(Parameter {
                name: match *name {
                    "_" => format!("_{at}"),
                    name => name.to_string(),
                },
                is_slice: matches!(surface, Surface::Slice { .. } | Surface::Str { .. }),
                id,
                pieces: pieces.map_err(within)?,
            });
            parameters.push(self.describer.number(emitter, surface, id)?);
        }
        let result = read(&signature.result)?;
        let gives = self
            .elements
            .pieces(emitter, &result, own_result, rest, (0, &[]));
        let gives = gives.map_err(within)?;
        let result = self.describer.number(emitter, &result, own_result)?;
        self.describer.description.functions.push(Function {
            call,
            export: name.clone(),
            parameters,
            takes: given.iter().map(|it| it.pieces.clone()).collect(),
            result,
            gives: gives.clone(),
            changes,
        });
        if given
            .iter()
            .map(|it| &it.pieces)
            .chain([&gives])
            .any(|it| shell::is_needed(it))
        {
            emitter.hide();
            let shell = Shell {
                name,
                path: format!(
                    "{path}{}",
                    element.map_or(String::new(), |it| format!("<{}>", it.name))
                ),
                docs: signature.docs.clone(),
                parameters: given,
                result: own_result,
                gives,
                vars,
            };
            self.shells.insert(number, shell);
        }
        Ok(())
    }

    /// Writes all of them with the emitter, and gives the text of the shells.
    pub fn finish(mut self, emitter: &mut Emitter) -> Result<(String, Description)> {
        let drops = std::mem::take(&mut self.describer.drops);
        // The path of a type, by that of its destructor.
        let mut owners = Vec::new();
        for path in drops.keys() {
            let owner = path.rsplitn(3, "::").nth(2);
            owners.push(owner.ok_or_else(|| format!("{path} is no destructor of a type"))?);
        }
        let name_of = |owner: &str| {
            let last = |it: &str| it.rsplit("::").next().unwrap_or(it).to_string();
            let is_only = owners.iter().filter(|it| last(it) == last(owner)).count() == 1;
            // Two modules may have a type of the same name each.
            match (is_only, owner.split_once("::")) {
                (false, Some((_, inside))) => format!("{}_drop", inside.replace("::", "_")),
                _ => format!("{}_drop", last(owner)),
            }
        };
        let names: Vec<String> = owners.iter().map(|it| name_of(it)).collect();
        for ((path, numbers), name) in drops.iter().zip(names) {
            let (parameters, ..) = emitter.export(path, &[], &name)?;
            let is_address =
                |it: &_| matches!(emitter.types.get(*it), Type::NonNull | Type::RawPointer);
            if parameters.len() != 1 || !parameters.iter().all(is_address) {
                return Err(format!("{path} doesn't take just the address of a value"));
            }
            for &number in numbers {
                let drops = &mut self.describer.description.drops;
                drops.insert(number, name.clone());
            }
        }
        let names = emitter.finish()?;
        let mut text = String::new();
        for (number, shell) in &self.shells {
            let (inner, known) = names.get(*number).ok_or("a shell has no function")?;
            text += &shell.write(emitter, inner, known)?;
        }
        Ok((text, self.describer.description))
    }
}

/// The parameter of each function of a `Vec`, until its element takes its place. No crate has a type at this path.
const ELEMENT: &str = "T";

/// A type in the signature of a function of a `Vec`, with this element for its `T`.
fn filled(ty: &interface::Type, element: &Surface) -> Result<Surface> {
    fn named(ty: &interface::Type) -> interface::Type {
        let mut ty = ty.clone();
        match &mut ty {
            interface::Type::Parameter(name) if name == ELEMENT => {
                ty = interface::Type::Named {
                    arguments: Vec::new(),
                    lifetimes: Vec::new(),
                    path: ELEMENT.into(),
                };
            }
            interface::Type::Named { arguments, .. } => {
                arguments.iter_mut().for_each(|it| *it = named(it));
            }
            interface::Type::Reference { target, .. } => **target = named(target),
            _ => {}
        }
        ty
    }
    fn fill(surface: &mut Surface, element: &Surface) -> Result<()> {
        match surface {
            Surface::Named { path, .. } if path == ELEMENT => *surface = element.clone(),
            Surface::Named { path, .. } => {
                return Err(format!("no rule for the type {path} in what a `Vec` has"));
            }
            Surface::Vec(it)
            | Surface::Option(it)
            | Surface::Slice { element: it, .. }
            | Surface::Reference { target: it, .. } => fill(it, element)?,
            _ => {}
        }
        Ok(())
    }
    let mut surface = whole(&named(ty), |it| Surface::read(it, None))?;
    fill(&mut surface, element)?;
    Ok(surface)
}

/// A type in a signature, as `read` gives it. That has no rule for a `&Vec` or a `&String`, since Rust has a slice for either, but
/// JavaScript has the whole value.
fn whole(
    ty: &interface::Type,
    read: impl Fn(&interface::Type) -> Result<Surface>,
) -> Result<Surface> {
    match ty {
        interface::Type::Reference {
            access: Access::Shared,
            target,
            ..
        } if [Some(VEC), Some(STRING)].contains(&target.path()) => Ok(Surface::Reference {
            lifetime: None,
            is_mut: false,
            target: Box::new(read(target)?),
        }),
        _ => read(ty),
    }
}

/// Refuses what a caller would have to prove.
fn check(signature: &Signature, is_of_vec: bool) -> Result<()> {
    if signature.is_unsafe {
        return Err("it is `unsafe`".into());
    }
    match (&signature.generics[..], is_of_vec) {
        ([], false) => {}
        ([it], true) if it == "T" => {}
        ([], true) => return Err("it isn't generic, and so not for a `Vec` of anything".into()),
        ([it, ..], _) => {
            return Err(format!(
                "no translation for its generic parameter or bound `{it}`"
            ));
        }
    }
    for clause in &signature.clauses {
        match clause.as_str() {
            // Rattle proved that the function keeps to these.
            "ensures" | "total_if" | "panics_only_if" => {}
            _ => return Err(format!("it has a `{clause}`, which nothing here checks")),
        }
    }
    Ok(())
}
