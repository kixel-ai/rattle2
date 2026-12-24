//! `replay LANGUAGE FOLDER`: writes C, C++ or Python to stdout, as LANGUAGE says, that makes each call which Rattle's interpreter
//! recorded of a crate, and compares each answer. FOLDER is the crate's own in `rattle/`. With `--outline`, it writes what the
//! header of C or C++ declares instead.
//!
//! It knows the C ABI and the names in each language, and never reads the glue.
//!
//! `replay go FOLDER OUT` writes the crate's Go package to the Go module in OUT, and a test that makes the same calls with it.

mod c;
mod cpp;
#[path = "../../replay/refused.rs"]
mod refused;
mod walk;

use snek_ffi::abi::Abi;
use snek_ffi::ir::{Function, Int, Type};
use std::path::PathBuf;
use std::process::ExitCode;

type Error = Box<dyn std::error::Error>;

/// What a call that is left out changed the answer of.
const LATER: &str =
    r#"{"call":"Journal::bytes","args":[{"object":"journal of the last"}],"result":"0907"}"#;

/// Leaves out the calls of what no language gets, and what only they made or changed.
fn leave_out(calls: &mut Vec<serde_json::Value>) -> Result<(), Error> {
    let later: serde_json::Value = serde_json::from_str(LATER)?;
    let names = refused::left_out().map(|it| {
        let mut parts = it.rsplit("::");
        let name = parts.next().unwrap_or_default();
        match parts.next().and_then(|it| it.strip_prefix("impl-")) {
            Some(owner) => format!("{owner}::{name}"),
            None => name.to_string(),
        }
    });
    let names: Vec<String> = names.collect();
    let before = calls.len();
    calls.retain(|it| {
        it["call"]
            .as_str()
            .is_none_or(|it| !names.iter().any(|name| name == it))
    });
    calls.retain(|it| *it != later);
    let text: String = calls.iter().map(|it| it["result"].to_string()).collect();
    calls.retain(|it| {
        it["drop"]
            .as_str()
            .is_none_or(|it| text.contains(&format!("{{\"object\":\"{it}\"}}")))
    });
    // Each of them, `later` and the drop of a `Loan`.
    match before - calls.len() {
        19 => Ok(()),
        n => Err(format!("{n} calls of rattle/boundary were left out, and not 19").into()),
    }
}

fn write() -> Result<(), Error> {
    let mut words = std::env::args().skip(1);
    let mut words = words.by_ref().peekable();
    let is_outline = words.next_if(|it| it == "--outline").is_some();
    let usage = "replay [--outline] c|cpp FOLDER, replay python FOLDER, or replay go FOLDER OUT";
    let language = words.next().ok_or(usage)?;
    let folder = PathBuf::from(words.next().ok_or(usage)?);
    let is_boundary = folder.ends_with("boundary");
    let library = match is_boundary {
        true => refused::boundary(&folder, None)?,
        false => snek_ffi::read(&folder)?,
    };
    if is_outline {
        let outline = match language.as_str() {
            "c" => library.outline()?,
            "cpp" => snek_ffi::cpp::outline(&library)?,
            _ => return Err(usage.into()),
        };
        print!("{outline}");
        return Ok(());
    }
    let calls = std::fs::read_to_string(folder.join("mir/calls.txt"))?;
    let mut calls: Vec<serde_json::Value> = (calls.lines())
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    if is_boundary {
        leave_out(&mut calls)?;
    }
    // The functions that have a file in `mir/` with an answer for each line of `cases.txt`.
    let mut answered: Vec<&Function> = Vec::new();
    for it in &library.api.functions {
        let has_answers = folder.join(format!("mir/{}.txt", it.name())).exists();
        if has_answers && it.params.len() == 1 && it.ok == Type::Int(Int::U64) {
            answered.push(it);
        }
    }
    let abi = Abi::new(&library.api, &library.name)?;
    let program = match language.as_str() {
        "c" => c::program(&abi, &calls, &answered)?,
        "cpp" => cpp::program(&abi, &calls, &answered)?,
        _ => return Err(usage.into()),
    };
    print!("{program}");
    Ok(())
}

fn main() -> ExitCode {
    match write() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
