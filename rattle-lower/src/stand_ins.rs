//! The crates that Rust stands in for, and those that nothing may be made of.
//!
//! Rattle proves a crate against the Rattle crate that a module of Rust then takes the place of. So the translation is only as good as
//! that Rust, which has to keep each contract that the proof took as given. [`AXIOMS`] in the crate's folder has these, each with why
//! it holds. A crate that is `model-only` has bodies which only show that a contract can be kept, so [`mono`](crate::mono) refuses
//! each function of it that nothing stands in for.
//!
//! Only tests check any of this, and the Rust that stands in.

use crate::binding::{CheckedBinding, add_contract, check_contract_axioms};
use crate::export::ExportSchema;
use crate::library::{crate_of, short};
use crate::mono::{ExternPolicy, FuncKind, LoweredUnit, Request, lower};
use rattle_ir::interface::Interface;
use rattle_ir::pkg::Package;
use rattle_ir::types::Types;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// The file in a crate's folder with the contracts that the Rust in the place of other crates is trusted to keep.
pub const AXIOMS: &str = "stand-ins.axioms";

/// What the Rust that is made with stand-ins is worth, whatever is proven of the MIR.
pub const CONDITIONAL: &str = "conditional (stand-ins.axioms)";

/// The start of that file.
const HEAD: &str = "the translation to Rust holds only if the module in the place of each crate keeps these contracts and none of these functions unwinds, and nothing here is proven of Rust\n";

/// Refuses an entry that could replace what the translation itself relies on, or whose module is no path of Rust.
pub fn check(root: &str, stand_ins: &BTreeMap<String, String>) -> Result<()> {
    for (of, module) in stand_ins {
        if rattle_ir::stdlib::names().contains(&of.as_str()) {
            return Err(format!(
                "nothing can stand in for `{of}`, which comes with Rattle"
            ));
        }
        if of == root {
            return Err(format!(
                "nothing can stand in for `{of}`, which is the crate itself"
            ));
        }
        if !module.split("::").all(is_segment) {
            return Err(format!(
                "`{module}`, which stands in for `{of}`, isn't the path of a module of Rust, such as `stand_ins::clock`"
            ));
        }
    }
    Ok(())
}

fn is_segment(name: &str) -> bool {
    let is_start = |it: char| it == '_' || it.is_ascii_alphabetic();
    name != "_"
        && name.starts_with(is_start)
        && name.chars().all(|it| is_start(it) || it.is_ascii_digit())
}

/// All that a program takes as given of the Rust in the place of other crates: the contract of each function that it calls there. The
/// file has this text, with a line for each that says why it holds.
pub fn axioms(
    unit: &LoweredUnit,
    interface: &Interface,
    stand_ins: &BTreeMap<String, String>,
) -> Result<String> {
    let reached: BTreeSet<&str> = unit
        .program
        .functions()
        .filter(|(_, it)| matches!(it.kind, FuncKind::StandIn(_)))
        .map(|(_, it)| it.path)
        .collect();
    if let Some(of) = stand_ins
        .keys()
        .find(|of| !reached.iter().any(|it| crate_of(it) == of.as_str()))
    {
        return Err(format!(
            "nothing that is exported calls `{of}`, so its stand-in replaces no function: take it out of [rs.stand-ins]"
        ));
    }
    let mut text = HEAD.to_owned();
    let mut symbols = BTreeMap::new();
    for path in reached {
        let module = stand_ins
            .get(crate_of(path))
            .ok_or_else(|| format!("nothing stands in for {path}"))?;
        let it = interface.declared.get(path).ok_or_else(|| {
            format!("{path} has no declaration whose contract {AXIOMS} could have, as a trait's method or what a macro makes. Rust can only stand in for a public function")
        })?;
        let symbol = format!("::{module}::{}", short(path));
        if let Some(other) = symbols.insert(symbol.clone(), path) {
            return Err(format!(
                "{path} and {other} have the same stand-in `{symbol}`"
            ));
        }
        let _ = writeln!(text, "\naxiom {path}, of `{symbol}`");
        add_contract(&mut text, it.is_total, &it.source);
    }
    Ok(text)
}

/// Refuses a program whose C or JavaScript would run the body of a `model-only` crate.
pub fn check_models(
    package: &Package,
    binding: Option<&CheckedBinding>,
    exports: &[String],
    model_only: &[String],
) -> Result<()> {
    let entries: Vec<_> = exports.iter().map(|it| (it.clone(), Vec::new())).collect();
    let request = Request {
        entries: &entries,
        extern_policy: binding.map_or(ExternPolicy::Refuse, ExternPolicy::Checked),
        model_only,
        ..Request::default()
    };
    let schema = ExportSchema::new(Vec::new(), binding.map(|it| &**it), &[]);
    lower(Types::new(&package.program), schema, &request).refuse_models()
}

/// Compares the file in this folder with that text.
pub(crate) fn check_axioms(folder: &Path, expected: &str) -> Result<()> {
    let path = folder.join(AXIOMS);
    let committed = match path.exists() {
        true => rattle_ir::proof::read(&path)?,
        false => String::new(),
    };
    check_contract_axioms(expected, &committed, "Rust")
        .map_err(|it| format!("{}: {it}", path.display()))
}

/// Refuses a file that says something of Rust which no crate here calls.
pub(crate) fn check_none(folder: &Path) -> Result<()> {
    let path = folder.join(AXIOMS);
    match path.exists() {
        true => Err(format!(
            "{} is of no use, as nothing stands in for another crate",
            path.display()
        )),
        false => Ok(()),
    }
}
