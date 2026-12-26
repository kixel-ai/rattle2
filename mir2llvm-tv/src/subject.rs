//! MIR to check the translation of: a crate's, or that of a file.

use crate::llvm;
use crate::module::{Module, Report};
use mir2llvm::{Facts, Options, Request, Target};
use rattle_ir::interface::Interface;
use rattle_ir::pkg::Package;
use rattle_ir::syntax::Program;
use rattle_ir::types::Types;
use rattle_lower::lines::Lines;
use std::path::Path;

pub struct Subject {
    program: Program,
    interface: Option<Interface>,
    stand_ins: Vec<String>,
    exports: Vec<String>,
    /// Where each statement is written, for messages. Most crates have none.
    lines: Option<Lines>,
}

impl Subject {
    /// Reads a crate's folder, without those of its exports that have no translation.
    pub fn of_crate(folder: &Path, untranslated: &[String]) -> Result<Subject, String> {
        let path = folder.join("snek.toml");
        let text = std::fs::read_to_string(&path).map_err(|it| format!("{path:?}: {it}"))?;
        let manifest: toml::Table = text.parse().map_err(|it| format!("{path:?}: {it}"))?;
        let rs = manifest.get("rs").ok_or("the crate has no [rs]")?;
        let exports = rs.get("exports").and_then(|it| it.as_array());
        let mut exports: Vec<String> = exports
            .into_iter()
            .flatten()
            .filter_map(|it| Some(it.as_str()?.to_string()))
            .collect();
        let stand_ins = rs.get("stand-ins").and_then(|it| it.as_table());
        if exports.is_empty() {
            return Err("the crate exports nothing".into());
        }
        let Package { program, interface } = rattle_ir::proof::package(folder)?;
        for it in untranslated {
            let index = exports.iter().position(|own| own == it);
            exports.remove(index.ok_or_else(|| format!("{it} isn't an export"))?);
        }
        let own = Subject {
            program,
            interface: Some(interface),
            stand_ins: stand_ins
                .into_iter()
                .flatten()
                .map(|it| it.0.clone())
                .collect(),
            exports,
            // Nothing that is checked depends on them.
            lines: Lines::read(folder).ok(),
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
    pub fn of_file(path: &Path, exports: Vec<String>) -> Result<Subject, String> {
        let mir = std::fs::read_to_string(path).map_err(|it| format!("{path:?}: {it}"))?;
        Ok(Subject {
            program: rattle_ir::parse::parse(&mir)?,
            interface: None,
            stand_ins: Vec::new(),
            exports,
            lines: None,
        })
    }

    /// The module as `snek` ships it, with every fact on.
    fn translate(&self, exports: &[String]) -> Result<String, String> {
        let request = Request {
            exports,
            interface: self.interface.as_ref(),
            stand_ins: &self.stand_ins,
            ..Request::default()
        };
        let options = Options {
            target: Target::LinuxX64,
            facts: Facts::ALL,
            ..Options::default()
        };
        mir2llvm::translate(&self.program, &request, &options).map(|it| it.text)
    }

    /// Translates it, and goes through all of both.
    pub fn walk(&self) -> Result<Vec<Report>, String> {
        let module = self.translate(&self.exports).map_err(|why| {
            let is_wrong = |it: &&String| self.translate(std::slice::from_ref(it)).is_err();
            let wrong: Vec<&String> = self.exports.iter().filter(is_wrong).collect();
            format!("{why}\nthese exports have no translation: {wrong:?}")
        })?;
        let mut reports = walk(&self.program, &module, &self.exports)?;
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
