//! MIR to check the translation of: a crate's, or that of a file.

use crate::llvm;
use crate::module::{Module, Report};
use mir2llvm::web::{Description, Source as WebSource};
use mir2llvm::{
    Binding, Facts, Features, Machine, NativeOptions, Options, ProvenProgram, Request, Target,
    UnprovedProgram, Wasm32Feature, Wasm32Options,
};
use rattle_ir::interface::Interface;
use rattle_ir::pkg::Package;
use rattle_ir::syntax::Program;
use rattle_ir::types::Types;
use rattle_lower::lines::Lines;
use snek_manifest::Aliases;
use std::num::NonZeroUsize;
use std::path::Path;

mod description;

#[derive(Clone, Copy, Default)]
pub(crate) enum Build {
    #[default]
    Plain,
    X86V3,
    Simd128,
    Units(NonZeroUsize),
}

pub struct Subject {
    program: Program,
    interface: Option<Interface>,
    stand_ins: Vec<String>,
    model_only: Vec<String>,
    /// What JavaScript calls the modules.
    aliases: Aliases,
    exports: Vec<String>,
    options: Options,
    /// Where each statement is written, for messages. Most crates have none.
    lines: Option<Lines>,
    binding: Option<mir2llvm::CheckedBinding>,
    web: Option<WebSource>,
    plain: Vec<String>,
}

impl Subject {
    /// Reads a crate's folder, without those of its exports that have no translation for this target.
    pub fn of_crate(
        folder: &Path,
        package: Package,
        target: Target,
        untranslated: &[String],
    ) -> Result<Subject, String> {
        Self::of_crate_kind(folder, package, target, untranslated, None)
    }

    /// Check both sets of wasm32 shells against a single graph of internal bodies.
    /// Plain exclusions never remove a requested web export.
    pub fn of_web_crate(
        folder: &Path,
        package: Package,
        untranslated: &[String],
        selected: &[String],
    ) -> Result<Subject, String> {
        Self::of_crate_kind(
            folder,
            package,
            Target::Wasm32,
            untranslated,
            Some(selected),
        )
    }

    /// The same shells of a package that no proof is of, such as a random one, whose exports all cross.
    pub fn of_web_source(package: Package, source: WebSource, exports: &[String]) -> Subject {
        Subject {
            program: package.program,
            interface: Some(package.interface),
            stand_ins: Vec::new(),
            aliases: Aliases::default(),
            model_only: Vec::new(),
            exports: exports.to_vec(),
            options: Wasm32Options::default().into(),
            lines: None,
            binding: None,
            web: Some(source),
            plain: exports.to_vec(),
        }
    }

    fn of_crate_kind(
        folder: &Path,
        package: Package,
        target: Target,
        untranslated: &[String],
        selected: Option<&[String]>,
    ) -> Result<Subject, String> {
        let path = folder.join("snek.toml");
        let text = std::fs::read_to_string(&path).map_err(|it| format!("{path:?}: {it}"))?;
        let manifest: snek_manifest::Entry =
            toml::from_str(&text).map_err(|it| format!("{path:?}: {it}"))?;
        let binding = manifest
            .c
            .as_ref()
            .map(|c| Binding::from(c).verify(folder, &package.program, &package.interface))
            .transpose()?;
        let mut exports: Vec<String> = match (&binding, &manifest.rs, &manifest.js) {
            (Some(binding), _, _) => binding.exports.keys().cloned().collect(),
            (None, Some(rs), _) => rs.exports.clone(),
            (None, None, Some(js)) => js.exports.keys().cloned().collect(),
            _ => return Err("the crate has no [rs], [c] or [js]".into()),
        };
        let web_paths = selected.map(|paths| {
            if paths.is_empty() {
                exports.clone()
            } else {
                paths.to_vec()
            }
        });
        let stand_ins = manifest
            .rs
            .into_iter()
            .flat_map(|rs| rs.stand_ins.into_keys())
            .collect();
        if exports.is_empty() {
            return Err("the crate exports nothing".into());
        }
        if selected.is_some() && binding.is_some() {
            return Err("a web subject cannot have a C binding".into());
        }
        let Package { program, interface } = package;
        for it in untranslated {
            if let Some(index) = exports.iter().position(|own| own == it) {
                exports.remove(index);
            } else {
                return Err(format!("{it} isn't an export"));
            }
        }
        let (web, plain) = if let Some(paths) = web_paths {
            let plain = std::mem::replace(&mut exports, paths);
            (Some(WebSource::read(folder, exports.clone())?), plain)
        } else {
            (None, Vec::new())
        };
        let own = Subject {
            program,
            interface: Some(interface),
            stand_ins,
            model_only: rattle_lower::library::config::model_only(folder)?,
            aliases: rattle_lower::library::config::aliases(folder)?,
            exports,
            options: Self::options(target, Build::Plain)?,
            // Nothing that is checked depends on them.
            lines: Lines::read(folder).ok(),
            binding,
            plain,
            web,
        };
        for it in untranslated {
            if own.translate(std::slice::from_ref(it)).is_ok() {
                return Err(format!(
                    "{it} has a translation now, so take it off the list"
                ));
            }
        }
        Ok(own)
    }

    /// Takes the MIR of a file.
    pub fn of_file(path: &Path, target: Target, exports: Vec<String>) -> Result<Subject, String> {
        let mir = std::fs::read_to_string(path).map_err(|it| format!("{path:?}: {it}"))?;
        Ok(Subject {
            program: rattle_ir::parse::parse(&mir)?,
            interface: None,
            stand_ins: Vec::new(),
            model_only: Vec::new(),
            aliases: Aliases::default(),
            exports,
            options: Self::options(target, Build::Plain)?,
            lines: None,
            binding: None,
            web: None,
            plain: Vec::new(),
        })
    }

    /// Rattle proves each fact for 64 bits alone.
    fn options(target: Target, build: Build) -> Result<Options, String> {
        Ok(match (target, build) {
            (Target::Native(target), Build::X86V3) => NativeOptions {
                facts: Facts::ALL,
                ..NativeOptions::new(Machine::parse(target, "x86-64-v3", "")?)
            }
            .into(),
            (Target::Native(target), Build::Plain | Build::Units(_)) => NativeOptions {
                facts: Facts::ALL,
                ..NativeOptions::new(target)
            }
            .into(),
            (Target::Wasm32, Build::Simd128) => Wasm32Options {
                features: Features::default().with(Wasm32Feature::Simd128),
                ..Wasm32Options::default()
            }
            .into(),
            (Target::Wasm32, Build::Plain) => Wasm32Options::default().into(),
            _ => return Err(format!("{} has no such build", target.name())),
        })
    }

    /// The MIR, whose proof `mir2llvm-tv` takes for granted as `snek` does.
    fn proven(&self) -> ProvenProgram<'_> {
        UnprovedProgram::new(&self.program).assume_proven_for_testing()
    }

    fn request<'a>(&'a self, exports: &'a [String]) -> Request<'a> {
        Request {
            exports: if self.binding.is_some() { &[] } else { exports },
            binding: self.binding.as_ref(),
            interface: self.interface.as_ref(),
            stand_ins: &self.stand_ins,
            model_only: &self.model_only,
            ..Request::default()
        }
    }

    fn translate(&self, exports: &[String]) -> Result<String, String> {
        mir2llvm::translate(self.proven(), &self.request(exports), self.options).map(|it| it.text)
    }

    fn check_target(&self, module: &llvm::Module) -> Result<(), String> {
        if !module.target.matches(self.options.target())
            || module.target_cpu.as_deref().unwrap_or_default() != self.options.cpu()
            || module.features != self.options.features()
        {
            return Err(format!(
                "wrong target or features for {}",
                self.options.target().name()
            ));
        }
        Ok(())
    }

    /// Goes through all of it, as [`walk`] does of a plain program.
    pub fn reports(self) -> Result<Vec<Report>, String> {
        self.walk(Build::Plain)
    }

    pub(crate) fn walk(mut self, build: Build) -> Result<Vec<Report>, String> {
        self.options = Self::options(self.options.target(), build)?;
        if let (Some(source), Options::Wasm32(options)) = (&self.web, &self.options) {
            let web = mir2llvm::web::emit(source, options, &self.plain)?;
            return walk_web(&self, &web.module.text, &web.description);
        }
        let module = if let (Build::Units(count), Options::Native(options)) = (build, &self.options)
        {
            let units = mir2llvm::translate_units(
                self.proven(),
                &self.request(&self.exports),
                options,
                count,
            )?;
            if units.len() != count.get() {
                return Err(format!(
                    "expected {count} codegen units, got {}",
                    units.len()
                ));
            }
            let texts: Vec<_> = units.into_iter().map(|unit| unit.text).collect();
            llvm::parse_units(&texts)?
        } else {
            let module = self.translate(&self.exports).map_err(|why| {
                let is_wrong = |it: &&String| self.translate(std::slice::from_ref(it)).is_err();
                let wrong: Vec<&String> = self.exports.iter().filter(is_wrong).collect();
                format!("{why}\nthese exports have no translation: {wrong:?}")
            })?;
            llvm::parse_imports(
                &module,
                self.binding
                    .iter()
                    .flat_map(|binding| binding.imports.values()),
            )?
        };
        self.check_target(&module)?;
        let mut checker = Module::new(Types::new(&self.program), &module);
        let mut reports = if let Some(binding) = &self.binding {
            checker.check_c(
                binding,
                self.interface.as_ref().ok_or("missing C interface")?,
            )
        } else {
            checker.check(&self.exports)
        };
        if let Some(lines) = &self.lines {
            reports.iter_mut().for_each(|it| it.add_lines(lines));
        }
        Ok(reports)
    }
}

/// Goes through all of a module and the MIR that it should be. What it reports is only true once [`settle`](crate::verdict::settle)
/// has every goal proved.
pub fn walk(program: &Program, module: &str, exports: &[String]) -> Result<Vec<Report>, String> {
    let module = llvm::parse(module)?;
    Ok(Module::new(Types::new(program), &module).check(exports))
}

/// Check a plain split program against its MIR, then settle the reports as for a single module.
pub fn walk_units(
    program: &Program,
    modules: &[String],
    exports: &[String],
) -> Result<Vec<Report>, String> {
    let module = llvm::parse_units(modules)?;
    Ok(Module::new(Types::new(program), &module).check(exports))
}

#[cfg(test)]
fn walk_c(
    program: &Program,
    module: &str,
    interface: &Interface,
    binding: &Binding,
) -> Result<Vec<Report>, String> {
    let module = llvm::parse_imports(module, binding.imports.values())?;
    Ok(Module::new(Types::new(program), &module).check_c(binding, interface))
}

fn walk_web(
    subject: &Subject,
    module: &str,
    description: &Description,
) -> Result<Vec<Report>, String> {
    let drops = description::validate(subject, description)?;
    let parsed = llvm::parse(module)?;
    subject.check_target(&parsed)?;
    Ok(
        Module::new(Types::new(&subject.program), &parsed).check_web(
            description,
            &drops,
            &subject.plain,
        ),
    )
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod controls;
