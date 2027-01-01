//! What the tests and the measurements share.

#![allow(clippy::disallowed_methods, reason = "tests pick their own programs")]

pub mod caller;
pub mod cases;
pub mod lines;
pub mod packaged;
pub mod platforms;
pub mod replay;
pub mod shims;
pub mod tools;

use mir2llvm::node::Addon;
use mir2llvm::python::Extension;
use mir2llvm::{Binding, Module, NativeOptions, Options, ProvenProgram, Request, UnprovedProgram};
use rattle_ir::pkg::Package;
use rattle_ir::syntax::Program;
use rattle_ir::{parse, proof};
use rattle_lower::lines::{LINES, Lines};
use std::collections::BTreeSet;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

/// What the `[c]` of a crate says.
pub struct Foreign {
    pub binding: Binding,
    /// The C files that are part of the library.
    pub sources: Vec<PathBuf>,
    /// The names that only the process has which loads it.
    pub host: BTreeSet<String>,
    /// The tables of an extension of CPython's.
    pub python: Option<Extension>,
    /// The functions of a Node-API addon.
    pub node: Option<Addon>,
}

pub fn foreign(folder: &Path) -> Result<Foreign, String> {
    let path = folder.join("snek.toml");
    let text = std::fs::read_to_string(&path).map_err(|it| format!("{path:?}: {it}"))?;
    let manifest: snek_manifest::Entry =
        toml::from_str(&text).map_err(|it| format!("{path:?}: {it}"))?;
    let c = manifest.c.ok_or("the crate has no [c]")?;
    Ok(Foreign {
        binding: Binding::from(&c),
        sources: c.sources.iter().map(|it| folder.join(it)).collect(),
        host: c.host,
        python: c.python,
        node: c.node,
    })
}

/// Synthetic and deliberately modified bindings still go through all three checks.
pub fn checked(
    binding: &Binding,
    program: &Program,
    interface: &rattle_ir::interface::Interface,
) -> Result<mir2llvm::CheckedBinding, String> {
    let dir = tempfile::tempdir().map_err(|it| it.to_string())?;
    if !binding.imports.is_empty() {
        let mut text = String::new();
        for line in binding.axioms(interface)?.lines() {
            text.push_str(line);
            text.push('\n');
            if line.starts_with("axiom ") {
                text.push_str("    // Why: synthetic ABI test fixture\n");
            }
        }
        std::fs::write(dir.path().join(mir2llvm::AXIOMS), text).map_err(|it| it.to_string())?;
    }
    binding.clone().verify(dir.path(), program, interface)
}

/// Takes a program at its word, as its answers are compared with others and nothing of it ships.
pub fn proven(program: &Program) -> ProvenProgram<'_> {
    UnprovedProgram::new(program).assume_proven_for_testing()
}

/// Translates a text of our own.
pub fn translate(
    mir: &str,
    request: &Request,
    options: impl Into<Options>,
) -> Result<String, String> {
    module(mir, request, options).map(|it| it.text)
}

/// The same, with what else a library has to know of it.
pub fn module(mir: &str, request: &Request, options: impl Into<Options>) -> Result<Module, String> {
    mir2llvm::translate(proven(&parse::parse(mir)?), request, options)
}

/// The last name of a path.
pub fn end(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// A Rattle crate that has a translation.
pub struct Crate {
    pub folder: PathBuf,
    pub package: Package,
    /// The functions that `snek.toml` exports to Rust.
    pub exports: Vec<String>,
    /// The functions that `snek.toml` has the interpreter run.
    interpreted: Vec<String>,
    /// The crates that a module of Rust stands in for.
    pub stand_ins: Vec<String>,
}

impl Crate {
    pub fn read(folder: &Path) -> Result<Crate, String> {
        let path = folder.join("snek.toml");
        let text = std::fs::read_to_string(&path).map_err(|it| format!("{path:?}: {it}"))?;
        let manifest: toml::Table = text.parse().map_err(|it| format!("{path:?}: {it}"))?;
        let rs = manifest.get("rs").ok_or("the crate has no [rs]")?;
        let list = |key: &str| -> Vec<String> {
            let all = rs.get(key).and_then(|it| it.as_array());
            let all = all.into_iter().flatten();
            all.filter_map(|it| it.as_str().map(String::from)).collect()
        };
        let exports = list("exports");
        let stand_ins = rs.get("stand-ins").and_then(|it| it.as_table());
        let stand_ins = stand_ins.map(|it| it.keys().cloned().collect());
        Ok(Crate {
            folder: folder.into(),
            package: proof::package(folder)?,
            exports,
            interpreted: list("interpreted"),
            stand_ins: stand_ins.unwrap_or_default(),
        })
    }

    /// The functions that Rattle's interpreter ran on lines of `mir/cases.txt`, but those that only a program of the tests has.
    pub fn recorded(&self) -> Result<Vec<String>, String> {
        let is_recorded = |it: &&String| self.package.program.functions.contains_key(*it);
        Ok(self
            .interpreted
            .iter()
            .filter(is_recorded)
            .cloned()
            .collect())
    }

    pub fn translate(&self, exports: &[String], options: &NativeOptions) -> Result<String, String> {
        self.module(exports, options).map(|it| it.text)
    }

    pub fn module(&self, exports: &[String], options: &NativeOptions) -> Result<Module, String> {
        self.requested(exports, options, |request| {
            mir2llvm::translate(proven(&self.package.program), request, options)
        })
    }

    pub fn units(
        &self,
        exports: &[String],
        options: &NativeOptions,
        count: NonZeroUsize,
    ) -> Result<Vec<Module>, String> {
        self.requested(exports, options, |request| {
            mir2llvm::translate_units(proven(&self.package.program), request, options, count)
        })
    }

    fn requested<T>(
        &self,
        exports: &[String],
        options: &NativeOptions,
        translate: impl Fn(&Request) -> Result<T, String>,
    ) -> Result<T, String> {
        let has_lines = options.has_simd_report && self.folder.join(LINES).exists();
        let lines = (options.has_debug || has_lines)
            .then(|| Lines::read(&self.folder, &self.package.program));
        let lines = lines.transpose()?;
        translate(&Request {
            exports,
            interface: Some(&self.package.interface),
            stand_ins: &self.stand_ins,
            lines: lines.as_ref(),
            ..Request::default()
        })
    }
}
