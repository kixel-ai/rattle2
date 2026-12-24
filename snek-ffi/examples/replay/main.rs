//! `replay LANGUAGE FOLDER`: writes C, C++ or Python to stdout, as LANGUAGE says, that makes each call which Rattle's interpreter
//! recorded of a crate, and compares each answer. FOLDER is the crate's own in `rattle/`. With `--outline`, it writes what the
//! header of C or C++ declares instead.
//!
//! It makes them twice: with the plain functions, and with their `_ref` twins. It knows the C ABI and the names in C++, and never
//! reads the glue.
//!
//! `replay go FOLDER OUT` writes the crate's Go package to the Go module in OUT, and a test that makes the same calls with it.

mod c;
mod cpp;
mod go;
mod python;
#[path = "../../replay/refused.rs"]
mod refused;

use snek_ffi::abi::Abi;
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
        16 => Ok(()),
        n => Err(format!("{n} calls of rattle/boundary were left out, and not 16").into()),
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
            "cpp" => snek_ffi::cpp::outline(&library)?,
            "c" => library.outline()?,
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
    let mut answered = Vec::new();
    for it in std::fs::read_dir(folder.join("mir"))? {
        let name = it?
            .file_name()
            .into_string()
            .map_err(|_| "a file's name isn't text")?;
        answered.extend(name.strip_suffix(".txt").map(str::to_string));
    }
    let program = match language.as_str() {
        "go" => {
            let out = PathBuf::from(words.next().ok_or(usage)?);
            let abi = Abi::new(&library.api, &library.name)?;
            let mut files = snek_ffi::go::files(&library)?;
            let test = go::program(&abi, &calls, &answered)?;
            files.push((format!("{}_test.go", snek_ffi::go::package(&abi)), test));
            for (path, text) in files {
                let path = out.join(path);
                std::fs::create_dir_all(path.parent().ok_or("no folder")?)?;
                std::fs::write(path, text)?;
            }
            return Ok(());
        }
        "python" => python::program(&library, &calls, &answered)?,
        "cpp" => cpp::program(&Abi::new(&library.api, &library.name)?, &calls, &answered)?,
        "c" => c::program(&Abi::new(&library.api, &library.name)?, &calls, &answered)?,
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
