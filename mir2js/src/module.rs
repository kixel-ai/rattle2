//! What a crate's package exports, by the signatures that its interface has.

use crate::config::{Exports, OfVec};
use crate::describe::{Describer, Description, Function};
use crate::element::{Element, Elements};
use crate::emit::{Emitter, Scheme};
use crate::layout::Layouts;
use crate::shell::{self, Parameter, Shell};
use rattle_ir::export::{Crossing, ExportId, ExportSchema};
use rattle_ir::interface::Interface;
use rattle_ir::surface::Surface;
use rattle_ir::types::{Result, Type, Types};
use std::collections::{BTreeMap, BTreeSet};

/// The exports of a package, in order.
pub struct Plan {
    exports: Vec<Export>,
    elements: Elements,
}

struct Export {
    id: ExportId,
    /// Its name in `mir/calls.txt`, and in JavaScript.
    call: String,
    name: String,
    /// The name of its element, if it is a function of a `Vec`.
    element: Option<String>,
}

impl Plan {
    /// `library` has the elements that the library has functions for.
    pub fn new(library: &[Element]) -> Plan {
        Plan {
            exports: Vec::new(),
            elements: Elements::new(library),
        }
    }
}

/// Finds what each package exports, before anything is translated.
pub struct Planner<'t, 'p> {
    pub types: &'t mut Types<'p>,
    pub schema: ExportSchema<'p>,
}

impl Planner<'_, '_> {
    /// Adds what a crate's `snek.toml` names, but for the functions of a `Vec`.
    pub fn exports(&mut self, plan: &mut Plan, interface: &Interface, all: &Exports) -> Result<()> {
        for path in &all.plain {
            self.export(plan, interface, path, None, None)?;
        }
        for (path, name) in &all.named {
            self.export(plan, interface, path, Some(name), None)?;
        }
        Ok(())
    }

    /// Exports the functions of a `Vec` of this element.
    pub fn export_vec(
        &mut self,
        plan: &mut Plan,
        interface: &Interface,
        of: &OfVec,
        element: &Element,
    ) -> Result<()> {
        for path in element.functions(of) {
            self.export(plan, interface, path, None, Some(element))?;
        }
        Ok(())
    }

    /// Exports the functions of each `Vec` that an export has and that the library, whose interface comes with them, hasn't.
    pub fn export_vecs(
        &mut self,
        plan: &mut Plan,
        interface: &Interface,
        (library, of): (&Interface, &OfVec),
    ) -> Result<()> {
        let mut done = BTreeSet::new();
        loop {
            let others = plan.elements.others(self.types, interface, &done)?;
            if others.is_empty() {
                return Ok(());
            }
            for it in others {
                self.export_vec(plan, library, of, &it)?;
                done.insert(it.ty);
            }
        }
    }

    /// Exports the function at a path, whose signature is in `interface`. A generic one is of a `Vec`, and is for one element.
    fn export(
        &mut self,
        plan: &mut Plan,
        interface: &Interface,
        path: &str,
        name: Option<&str>,
        element: Option<&Element>,
    ) -> Result<()> {
        let signature = interface.functions.get(path);
        let signature =
            signature.ok_or_else(|| format!("{path} isn't a public function of the crate"))?;
        let within = |error| format!("in {path}: {error}");
        let arguments = match element {
            Some(it) => it.arguments(self.types, path)?,
            None => Vec::new(),
        };
        let surface = element.map(|it| &it.surface);
        let id = self.schema.add(self.types, path, &arguments, surface)?;
        // JavaScript proves nothing.
        self.schema.check_safe(id).map_err(within)?;
        let own = self.schema.function(id);
        for it in own.parameters.iter().chain([&own.result]) {
            let found = it.described.clone();
            let found = found.and_then(|it| plan.elements.find(self.types, &self.schema, it));
            found.map_err(within)?;
        }

        let last = path.rsplit("::").next().unwrap_or(path);
        let owner = match &signature.owner {
            Some(it) => Some(Surface::read(&it.ty, None)?),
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
        plan.exports.push(Export {
            id,
            call,
            name: name.map_or(own, str::to_string),
            element: element.map(|it| it.name.clone()),
        });
        Ok(())
    }
}

/// A package on its way.
#[derive(Default)]
pub struct Module<'t> {
    describer: Describer<'t>,
    /// The shells, by the numbers of the exports that they call.
    shells: BTreeMap<usize, Shell>,
}

impl<'t> Module<'t> {
    /// Writes all exports with the emitter, and gives the text of the shells.
    pub fn write(emitter: &mut Emitter<'t>, plan: &Plan) -> Result<(String, Description)> {
        let mut module = Module::default();
        for (number, it) in plan.exports.iter().enumerate() {
            module.export(emitter, plan, number, it)?;
        }
        module.finish(emitter)
    }

    fn export(
        &mut self,
        emitter: &mut Emitter<'t>,
        plan: &Plan,
        number: usize,
        export: &Export,
    ) -> Result<()> {
        let own = emitter.unit.exports.function(export.id);
        let instance = emitter.unit.program.function(&own.path, &own.arguments);
        let found = instance.and_then(|it| emitter.export(it, &export.name));
        let Scheme { vars, .. } = found.map_err(|error| match &export.element {
            Some(it) => format!("in what a `Vec<{it}>` needs: {error}"),
            None => error,
        })?;
        let within = |error| format!("in {}: {error}", own.path);
        let (mut given, mut parameters, mut changes) = (Vec::new(), Vec::new(), Vec::new());
        let mut rest = &vars[..];
        for (at, it) in own.parameters.iter().enumerate() {
            if let Crossing::Borrow { is_mut: true } | Crossing::Slice { is_mut: true } =
                it.crossing
            {
                changes.push(at);
            }
            let leads;
            (leads, rest) = rest.split_at(emitter.form(it.ty)?.pointers);
            let of = it.described.clone()?;
            let pieces = shell::pieces(emitter, &plan.elements.names, of, leads, (0, &[]));
            given.push(Parameter {
                name: match it.name {
                    "_" => format!("_{at}"),
                    "self" => "self_".into(),
                    name => name.to_string(),
                },
                is_slice: matches!(it.crossing, Crossing::Slice { .. }),
                id: it.ty,
                pieces: pieces.map_err(within)?,
            });
            parameters.push(self.describer.number(emitter, of)?);
        }
        let of = own.result.described.clone()?;
        let gives = shell::pieces(emitter, &plan.elements.names, of, rest, (0, &[]));
        let gives = gives.map_err(within)?;
        let result = self.describer.number(emitter, of)?;
        self.describer.description.functions.push(Function {
            call: export.call.clone(),
            export: export.name.clone(),
            parameters,
            takes: given.iter().map(|it| it.pieces.clone()).collect(),
            result,
            gives: gives.clone(),
            changes,
        });
        if shell::is_needed(&gives) || given.iter().any(|it| shell::is_needed(&it.pieces)) {
            emitter.hide();
            let element = export.element.as_ref();
            let element = element.map_or(String::new(), |it| format!("<{it}>"));
            let shell = Shell {
                name: export.name.clone(),
                path: format!("{}{element}", own.path),
                docs: own.signature.map_or(Vec::new(), |it| it.docs.clone()),
                parameters: given,
                result: own.result.ty,
                gives,
                vars,
            };
            self.shells.insert(number, shell);
        }
        Ok(())
    }

    fn finish(mut self, emitter: &mut Emitter<'t>) -> Result<(String, Description)> {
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
            let own = emitter.unit.program.function(path, &[])?;
            let parameters = &emitter.export(own, &name)?.signature.parameters;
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
        let (mut text, mut layouts) = (String::new(), Layouts::default());
        for (number, shell) in &self.shells {
            let (inner, known) = names.get(*number).ok_or("a shell has no function")?;
            text += &shell.write(emitter, &mut layouts, inner, known)?;
        }
        text += &layouts.write(emitter)?;
        Ok((text, self.describer.description))
    }
}
