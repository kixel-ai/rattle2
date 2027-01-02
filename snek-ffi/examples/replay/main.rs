//! `replay LANGUAGE FOLDER`: writes C, C++ or Python to stdout, as LANGUAGE says, that makes each call which Rattle's interpreter
//! recorded of a crate, and compares each answer. FOLDER is the crate's own in `rattle/`, or `ffi`, whose library has several: that
//! makes the calls of each one. `python-names` is the Python that passes
//! each argument by its name. With `--outline`, it writes what the header of C or C++ declares instead.
//!
//! It knows the C ABI and the names in each language, and never reads the glue.
//!
//! `replay --swift FOLDER` writes a client of the generated Swift module `Bindings`.
//! `replay go FOLDER OUT` writes the crate's Go package to the Go module in OUT, and a test that makes the same calls with it.

#[path = "../../replay/by_language.rs"]
mod by_language;
mod c;
mod cpp;
mod go;
mod kotlin;
mod python;
mod swift;
mod walk;

use serde_json::{Value, json};
use snek_ffi::Caller;
use snek_ffi::abi::Abi;
use snek_ffi::ir::{Api, Function, Int, Type};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use walk::Recorded;

type Error = Box<dyn std::error::Error>;

/// What a call that is left out changed the answer of.
const LATER: &str =
    r#"{"call":"Journal::bytes","args":[{"object":"journal of the last"}],"result":"0907"}"#;

/// How many of a crate's calls `ffi`'s library has no function for, with the calls that take what only those make. It exports a part of each.
const NOT_IN_FFI: [(&str, usize); 4] = [
    ("moq_wire", 278),
    ("slab", 19),
    ("moq_auth", 10),
    ("moq_mux_core", 69),
];

/// What a crate's `calls.txt` has.
fn recorded(folder: &Path, module: Option<String>) -> Result<Recorded, Error> {
    let calls = std::fs::read_to_string(folder.join("mir/calls.txt"))?;
    let calls = calls.lines().enumerate();
    let calls = calls.map(|(n, it)| Ok::<_, Error>((n + 1, serde_json::from_str(it)?)));
    let of = folder.file_name().and_then(|it| it.to_str());
    Ok(Recorded {
        module,
        of: of.ok_or("a folder without a name")?.into(),
        calls: calls.collect::<Result<_, _>>()?,
    })
}

/// Leaves out some calls, and those that take what only they made or changed. It fails if those aren't `count`.
fn leave_out(
    all: &mut Recorded,
    count: usize,
    is_left_out: impl Fn(&Recorded, &str) -> bool,
) -> Result<(), Error> {
    let later: Value = serde_json::from_str(LATER)?;
    let mut calls = std::mem::take(&mut all.calls);
    let before = calls.len();
    let named = |it: &str| json!({ "object": it }).to_string();
    let objects: BTreeSet<String> = (calls.iter())
        .filter_map(|(_, it)| it["result"]["object"].as_str().map(named))
        .collect();
    calls.retain(|(_, it)| it["call"].as_str().is_none_or(|it| !is_left_out(all, it)));
    calls.retain(|(_, it)| *it != later);
    // Each may have made what another takes, and that one something else.
    loop {
        let made: String = calls.iter().map(|it| it.1["result"].to_string()).collect();
        let len = calls.len();
        calls.retain(|(_, it)| {
            let args = it["args"].to_string();
            let of_drop = it["drop"].as_str().map(named);
            of_drop.is_none_or(|it| made.contains(&it))
                && !objects
                    .iter()
                    .any(|it| args.contains(it) && !made.contains(it))
        });
        if calls.len() == len {
            break;
        }
    }
    let left_out = before - calls.len();
    all.calls = calls;
    if left_out != count {
        let of = &all.of;
        return Err(format!("{left_out} calls of {of} were left out, and not {count}").into());
    }
    Ok(())
}

/// The calls of each crate of a library, but for those of what it doesn't export.
fn of_library(folder: &Path, api: &Api) -> Result<Vec<Recorded>, Error> {
    let mut all = Vec::new();
    let library = rattle_lower::library::Library::read(folder)?;
    for (at, module) in library.modules().iter().enumerate() {
        let counted = NOT_IN_FFI.iter().find(|it| it.0 == module.of);
        let count = counted.ok_or_else(|| format!("no count for {}", module.of))?;
        let mut one = recorded(
            &Path::new("rattle").join(&module.of),
            library.modules().name(at).map(str::to_owned),
        )?;
        leave_out(&mut one, count.1, |all, name| {
            !api.all().any(|(_, it)| all.is(it, name))
        })?;
        all.push(one);
    }
    Ok(all)
}

/// The calls of one crate, but for those of what a language doesn't get.
fn of_crate(
    folder: &Path,
    language: &str,
    caller: Caller,
    refused: &[&str],
) -> Result<Vec<Recorded>, Error> {
    let mut one = recorded(folder, None)?;
    if folder.ends_with("boundary") {
        let left_out = snek_ffi::refused(folder, caller)?;
        let left_out = left_out.iter().map(String::as_str);
        let names = refused.iter().copied().chain(left_out).map(|it| {
            let mut parts = it.rsplit("::");
            let name = parts.next().unwrap_or_default();
            let owner = parts.next().map(|it| it.trim_start_matches("impl-"));
            match owner.filter(|it| it.starts_with(char::is_uppercase)) {
                Some(owner) => format!("{owner}::{name}"),
                None => name.to_string(),
            }
        });
        let names: Vec<String> = names.collect();
        // Each of what no language gets, `LATER` and the drop of a `Loan`.
        let count = match language {
            "go" => 46,
            "python" => 49,
            _ => 40,
        };
        leave_out(&mut one, count, |_, name| names.iter().any(|it| it == name))?;
    }
    Ok(vec![one])
}

fn write() -> Result<(), Error> {
    let mut words = std::env::args().skip(1);
    let mut words = words.by_ref().peekable();
    let is_outline = words.next_if(|it| it == "--outline").is_some();
    let usage = "replay [--outline] c|cpp FOLDER, replay swift|python|kotlin|python-names FOLDER, or replay go FOLDER OUT";
    let language = words.next().ok_or(usage)?;
    let folder = PathBuf::from(words.next().ok_or(usage)?);
    let is_boundary = folder.ends_with("boundary");
    let caller = match language.as_str() {
        "python" | "python-names" => Caller::Python,
        "kotlin" => Caller::Kotlin,
        _ => Caller::C,
    };
    let library = snek_ffi::read(&folder, caller)?;
    if is_outline {
        let outline = match language.as_str() {
            "c" => library.outline()?,
            "cpp" => snek_ffi::cpp::outline(&library)?,
            _ => return Err(usage.into()),
        };
        print!("{outline}");
        return Ok(());
    }
    // The Python that passes names is no language of its own.
    let is_named = language == "python-names";
    let language = language.trim_end_matches("-names");
    let refused = match is_boundary {
        true => by_language::refused_by(language),
        false => &[],
    };
    let calls = match folder.join(snek_ffi::MANIFEST).exists() {
        true => of_library(&folder, &library.api)?,
        false => of_crate(&folder, language, caller, refused)?,
    };
    // The functions that `cases.txt` has lines of.
    let cases = std::fs::read_to_string(folder.join("mir/cases.txt")).unwrap_or_default();
    let mut answered: Vec<&Function> = Vec::new();
    for it in &library.api.functions {
        let name = it.name();
        let has_answers = cases.lines().any(|it| it.split(' ').next() == Some(name));
        if has_answers && it.params.len() == 1 && it.ok == Type::Int(Int::U64) {
            answered.push(it);
        }
    }
    // A Python replay needs no C layout, just like the extension it calls.
    let abi = || Abi::new(&library.api, &library.name);
    let program = match language {
        "c" => c::program(&abi()?, &calls, &answered)?,
        "cpp" => cpp::program(&abi()?, &calls, &answered)?,
        "swift" | "--swift" => swift::program(&abi()?, &calls, &answered, &cases)?,
        "go" => {
            let out = PathBuf::from(words.next().ok_or(usage)?);
            for (path, text) in snek_ffi::go::files_without(&library, refused)? {
                let path = out.join(path);
                std::fs::create_dir_all(path.parent().ok_or("no folder")?)?;
                std::fs::write(path, text)?;
            }
            let program = go::program(&abi()?, &calls, &answered)?;
            let name = format!("{}_replay_test.go", library.name);
            return Ok(std::fs::write(out.join(name), program)?);
        }
        "python" => {
            let api = snek_ffi::collect::with_parts(&library.api)?;
            python::program(&library.name, &api, refused, &calls, &answered, is_named)?
        }
        "kotlin" => kotlin::program(&abi()?, &calls, &answered, &cases)?,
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
