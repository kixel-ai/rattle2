//! `replay LANGUAGE FOLDER`: writes C, C++ or Python to stdout, as LANGUAGE says, that makes each call which Rattle's interpreter
//! recorded of a crate, and compares each answer. FOLDER is the crate's own in `rattle/`. `python-names` is the Python that passes
//! each argument by its name. With `--outline`, it writes what the header of C or C++ declares instead.
//!
//! It knows the C ABI and the names in each language, and never reads the glue.
//!
//! `replay go FOLDER OUT` writes the crate's Go package to the Go module in OUT, and a test that makes the same calls with it.

#[path = "../../replay/by_language.rs"]
mod by_language;
mod c;
mod cpp;
mod go;
mod python;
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

/// Leaves out the calls of what a language doesn't get, and what only they made or changed. It gives how many.
fn leave_out(calls: &mut Vec<serde_json::Value>, paths: &[&str]) -> Result<usize, Error> {
    let later: serde_json::Value = serde_json::from_str(LATER)?;
    let names = paths.iter().map(|it| {
        let mut parts = it.rsplit("::");
        let name = parts.next().unwrap_or_default();
        let owner = parts.next().map(|it| it.trim_start_matches("impl-"));
        match owner.filter(|it| it.starts_with(char::is_uppercase)) {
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
    Ok(before - calls.len())
}

fn write() -> Result<(), Error> {
    let mut words = std::env::args().skip(1);
    let mut words = words.by_ref().peekable();
    let is_outline = words.next_if(|it| it == "--outline").is_some();
    let usage = "replay [--outline] c|cpp FOLDER, replay python|python-names FOLDER, or replay go FOLDER OUT";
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
    // The Python that passes names is no language of its own.
    let is_named = language == "python-names";
    let language = language.trim_end_matches("-names");
    let refused = match is_boundary {
        true => by_language::refused_by(language),
        false => &[],
    };
    // How many calls are left out. Of `boundary`, that is each of what no language gets, `later` and the drop of a `Loan`.
    let count = match (is_boundary, language) {
        (true, "go") => 24,
        (true, "python") => 27,
        (true, _) => 19,
        (false, _) => 0,
    };
    let mut left_out = refused.to_vec();
    left_out.extend(refused::left_out().filter(|_| is_boundary));
    match leave_out(&mut calls, &left_out)? {
        n if n == count => {}
        n => {
            return Err(format!(
                "{n} calls of {} were left out, and not {count}",
                library.name
            )
            .into());
        }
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
    let program = match language {
        "c" => c::program(&abi, &calls, &answered)?,
        "cpp" => cpp::program(&abi, &calls, &answered)?,
        "go" => {
            let out = PathBuf::from(words.next().ok_or(usage)?);
            for (path, text) in snek_ffi::go::files_without(&library, refused)? {
                let path = out.join(path);
                std::fs::create_dir_all(path.parent().ok_or("no folder")?)?;
                std::fs::write(path, text)?;
            }
            let program = go::program(&abi, &calls, &answered)?;
            let name = format!("{}_replay_test.go", library.name);
            return Ok(std::fs::write(out.join(name), program)?);
        }
        "python" => {
            let api = snek_ffi::collect::with_parts(&library.api)?;
            python::program(&library.name, &api, refused, &calls, &answered, is_named)?
        }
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
