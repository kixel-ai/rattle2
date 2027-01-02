//! Reads what `rattle/hosted` writes: the MIR of a whole program, such as Rattle's own compiler, and the shims by which it calls Rust.
//!
//! It is one JSON object with a `program` as a crate's package has it, a `hosted_version` in place of the `schema_version`, and the
//! `shims`. Each has:
//!
//! - `function`: the `extern "Rust"` function. Its MIR has the signature, and does nothing but call the adapter.
//! - `adapter`: what Rattle's own linker writes for that call. It has no MIR, so it is only a number.
//! - `symbol`: the function of Rust that the adapter calls.
//! - `slices`: for each parameter, whether that function takes it as an address and a length.

use super::{Result, decode, deserialize, wire};
use crate::syntax::{Callee, Function, Operand, Program, Shim, Statement};
use serde::Deserialize;
use std::collections::BTreeSet;

/// The only version that this reads. `HOSTED_VERSION` in `rattle/hosted/src/main.rt` is the one that is written.
pub const HOSTED_VERSION: u32 = 1;

/// What the compiler starts the name of each shim with.
const PREFIX: &str = "rattle_shim_";

#[derive(Deserialize)]
struct Version {
    hosted_version: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hosted<'a> {
    hosted_version: u32,
    #[serde(borrow)]
    program: Vec<wire::Item<'a>>,
    shims: Vec<Import>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Import {
    adapter: String,
    function: String,
    slices: Vec<bool>,
    symbol: String,
}

fn wrong_hosted_version(version: u32) -> String {
    format!("this program has the hosted version {version}, and this only reads {HOSTED_VERSION}")
}

/// Reads the program, with its [`shims`](Program::shims).
pub fn hosted(json: &[u8]) -> Result<Program> {
    let damaged = |it: serde_json::Error| format!("this isn't what `rattle/hosted` writes: {it}");
    let mut whole: Hosted = match deserialize(json) {
        Ok(whole) => whole,
        Err(error) => {
            let version: Version = deserialize(json).map_err(damaged)?;
            if version.hosted_version != HOSTED_VERSION {
                return Err(wrong_hosted_version(version.hosted_version));
            }
            return Err(damaged(error));
        }
    };
    if whole.hosted_version != HOSTED_VERSION {
        return Err(wrong_hosted_version(whole.hosted_version));
    }
    // The independent hosted format uses an empty list for implicit numbering.
    for item in &mut whole.program {
        if let wire::Item::Type(ty) = item
            && ty.discriminants.is_empty()
        {
            ty.discriminants = (0..ty.variants.len() as i64).collect();
        }
    }
    let mut program = decode::program(&whole.program)?;
    let mut symbols = BTreeSet::new();
    for it in whole.shims {
        let path = it.function.clone();
        let own = program.functions.get(&path);
        let own = own.ok_or_else(|| format!("{path} has a shim, and isn't in the program"))?;
        it.check(own).map_err(|error| format!("{path}: {error}"))?;
        if !symbols.insert(it.symbol.clone()) {
            return Err(format!("two functions have the shim {}", it.symbol));
        }
        let shim = Shim {
            symbol: it.symbol,
            slices: it.slices,
        };
        if program.shims.insert(path.clone(), shim).is_some() {
            return Err(format!("{path} has two shims"));
        }
    }
    Ok(program)
}

impl Import {
    /// Refuses a shim that would take the place of anything else than a call of its adapter.
    fn check(&self, own: &Function) -> Result<()> {
        let rest = self.symbol.strip_prefix(PREFIX);
        let is_plain = |it: char| it.is_ascii_alphanumeric() || it == '_';
        if !rest.is_some_and(|it| !it.is_empty() && it.chars().all(is_plain)) {
            return Err(format!("`{}` isn't the name of a shim", self.symbol));
        }
        if self.slices.len() != own.parameters {
            return Err("its shim has another number of parameters".into());
        }
        let Ok(
            [
                Statement::Call(given, callee, arguments),
                Statement::Return(result),
            ],
        ) = own.body.as_deref()
        else {
            return Err("it has a shim, and does more than call it".into());
        };
        let passed = (0..own.parameters).map(Operand::Copy);
        let is_adapter = matches!(callee, Callee::Function(path, more, _) if *path == self.adapter && more.is_empty());
        if !is_adapter
            || own.generics.parameters != 0
            || !arguments.iter().copied().eq(passed)
            || *result != Operand::Copy(*given)
        {
            return Err("it has a shim, and does something else than call it".into());
        }
        Ok(())
    }
}
