//! What the tests and the measurements share.

pub mod caller;
pub mod cases;
pub mod lines;
pub mod packaged;
pub mod platforms;
pub mod replay;
pub mod tools;

use mir2llvm::python::Extension;
use mir2llvm::{Binding, Module, Options, Request};
use rattle_ir::pkg::Package;
use rattle_ir::{parse, proof};
use rattle_lower::lines::{LINES, Lines};
use std::collections::BTreeSet;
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
}

pub fn foreign(folder: &Path) -> Result<Foreign, String> {
    let path = folder.join("snek.toml");
    let text = std::fs::read_to_string(&path).map_err(|it| format!("{path:?}: {it}"))?;
    let manifest: toml::Table = text.parse().map_err(|it| format!("{path:?}: {it}"))?;
    let c = manifest.get("c").ok_or("the crate has no [c]")?;
    let names = |key: &str| {
        let all = c.get(key).and_then(|it| it.as_table());
        let all = all.into_iter().flatten();
        all.filter_map(|(path, name)| Some((path.clone(), name.as_str()?.to_string())))
            .collect()
    };
    let list = |key: &str| {
        let all = c.get(key).and_then(|it| it.as_array());
        let all = all.into_iter().flatten();
        all.filter_map(|it| Some(it.as_str()?.to_string()))
            .collect::<Vec<_>>()
    };
    let python = c.get("python").map(|it| it.clone().try_into::<Extension>());
    Ok(Foreign {
        binding: Binding {
            exports: names("exports"),
            imports: names("imports"),
            opaque: list("opaque").into_iter().collect(),
            handles: list("handles").into_iter().collect(),
            pointers: list("pointers").into_iter().collect(),
            borrows: list("borrows").into_iter().collect(),
            values: names("values"),
        },
        sources: list("sources").iter().map(|it| folder.join(it)).collect(),
        host: list("host").into_iter().collect(),
        python: python.transpose().map_err(|it| format!("{path:?}: {it}"))?,
    })
}

/// Translates a text of our own.
pub fn translate(mir: &str, request: &Request, options: &Options) -> Result<String, String> {
    module(mir, request, options).map(|it| it.text)
}

/// The same, with what else a library has to know of it.
pub fn module(mir: &str, request: &Request, options: &Options) -> Result<Module, String> {
    mir2llvm::translate(&parse::parse(mir)?, request, options)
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

    pub fn translate(&self, exports: &[String], options: &Options) -> Result<String, String> {
        self.module(exports, options).map(|it| it.text)
    }

    pub fn module(&self, exports: &[String], options: &Options) -> Result<Module, String> {
        let has_lines = options.has_simd_report && self.folder.join(LINES).exists();
        let lines = (options.has_debug || has_lines).then(|| Lines::read(&self.folder));
        let lines = lines.transpose()?;
        let request = Request {
            exports,
            interface: Some(&self.package.interface),
            stand_ins: &self.stand_ins,
            lines: lines.as_ref(),
            ..Request::default()
        };
        mir2llvm::translate(&self.package.program, &request, options)
    }
}
