//! `bind FOLDER LANGUAGE OUT`: writes the binding of a library as `snek ffi` does. FOLDER is a crate's own in `rattle/`, of which `boundary` is without what the language refuses, or that of a crate written by
//! hand with its `Api` in `api.json`. Python's goes to a folder `python` in OUT, and Go's package to `go/NAME` there.

#[path = "../replay/by_language.rs"]
mod by_language;

use snek_ffi::{Caller, Library, go, python, read};
use std::fs;
use std::path::Path;
use std::process::ExitCode;

type Error = Box<dyn std::error::Error>;

fn library(folder: &Path, caller: Caller) -> Result<(Library, &'static str), Error> {
    if folder.starts_with("rattle") {
        return Ok((read(folder, caller)?, "generated"));
    }
    let name = folder.file_name().and_then(|it| it.to_str());
    let library = Library {
        may_panic: false,
        name: name.ok_or("a folder has a name")?.into(),
        api: serde_json::from_str(&fs::read_to_string(folder.join("api.json"))?)?,
        sources: Default::default(),
    };
    Ok((library, "snek-ffi"))
}

fn write() -> Result<(), Error> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [folder, language, out] = &words[..] else {
        return Err("bind FOLDER LANGUAGE OUT".into());
    };
    let folder = Path::new(folder);
    let caller = match language.as_str() {
        "python" => Caller::Rust,
        _ => Caller::C,
    };
    let (library, crates) = library(folder, caller)?;
    let left_out = match folder.ends_with("boundary") {
        true => by_language::refused_by(language),
        false => &[],
    };
    let here = std::env::current_dir()?;
    let here = |it: &str| here.join(it).display().to_string();
    let files = match language.as_str() {
        "python" => python::files_without(
            &library,
            &python::Paths {
                runtime: here("snek-python"),
                crates: here(crates),
            },
            left_out,
        )?,
        "go" => go::files_without(&library, left_out)?,
        other => return Err(format!("no language {other}").into()),
    };
    // The paths of Go's have its folder.
    let out = match language.as_str() {
        "go" => Path::new(out).into(),
        _ => Path::new(out).join(language),
    };
    for (path, text) in files {
        let path = out.join(path);
        fs::create_dir_all(path.parent().ok_or("a file is in a folder")?)?;
        fs::write(path, text)?;
    }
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
