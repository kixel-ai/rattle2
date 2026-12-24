//! Turns a crate of Rust into native Rattle, as far as that is mechanical. `rattle/migrate.sh` runs all of its steps.
//!
//! Adapted from `tools/native` and `tools/port` of <https://github.com/pingdotgg/ts-rattle> at c0af881d (MIT, see
//! `LICENSE`). Its `bounds` and `casts` read lists from a changed compiler, and ours read what Rattle prints.

mod bounds;
mod casts;
mod cfg;
mod conditions;
mod drops;
mod edit;
mod files;
mod layout;
mod log;
mod modules;
mod strip;
mod view;

use std::io::Read;
use std::process::ExitCode;

const USAGE: &str = "\
migrate strip FROM TO [--on CONDITION | --off CONDITION]...
    copies a folder of Rust to a new one, where each .rs file is a .rt file, with its conditions resolved for Rattle's
    target, and without tests, debug assertions and lints. A CONDITION is a name, like `kani`, or `feature=NAME`
migrate drops FOLDER
    gives each type `#[derive(Drop)]` that needs it
migrate bounds FOLDER [OTHER]... < LOG
    adds the `Drop` bounds that Rattle asks for in LOG, the output of `snek prove --raw`, to parameters, their
    associated types and each `impl Trait`. OTHER is the folder of a crate that this one uses
migrate casts FOLDER < LOG
    makes each cast that Rattle can't prove exact in LOG say that it truncates, saturates or rounds

FOLDER is a crate's, or its src/. The last two steps print what they leave, and exit with 3 if they change nothing.";

/// The exit status if a step had nothing to change.
const UNCHANGED: u8 = 3;

fn log() -> Result<String, String> {
    let mut log = String::new();
    std::io::stdin()
        .read_to_string(&mut log)
        .map_err(|error| format!("can't read the log: {error}"))?;
    Ok(log)
}

fn run(words: &[&str]) -> Result<Outcome, String> {
    match words {
        ["strip", from, to, options @ ..] => strip::run(from.as_ref(), to.as_ref(), options),
        ["drops", folder] => drops::run(folder.as_ref()),
        ["bounds", folder, others @ ..] => bounds::run(folder.as_ref(), others, &log()?),
        ["casts", folder] => casts::run(folder.as_ref(), &log()?),
        _ => Err(USAGE.to_owned()),
    }
}

/// What a step did.
#[derive(Debug, Default, PartialEq, Eq)]
struct Outcome {
    changes: usize,
    /// What it would have changed, but can't, and why.
    left: Vec<String>,
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match run(&words) {
        Ok(outcome) => {
            for it in &outcome.left {
                eprintln!("left: {it}");
            }
            eprintln!("{}: {} changes", words[0], outcome.changes);
            if outcome.changes == 0 {
                ExitCode::from(UNCHANGED)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
