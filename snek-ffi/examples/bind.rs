//! `bind FOLDER LANGUAGE OUT`: writes the binding of a library as `snek ffi` does. FOLDER is a crate's own in `rattle/`, of which
//! `boundary` and `lent` are without what the language refuses, or that of a C library written by hand, whose `Api` is in its `api.json`. Go's package goes to `go/NAME` in OUT.

#[path = "../replay/by_language.rs"]
mod by_language;

use snek_ffi::{Caller, Library, go, read};
use std::fs;
use std::path::Path;
use std::process::ExitCode;

type Error = Box<dyn std::error::Error>;

fn library(folder: &Path) -> Result<Library, Error> {
    if folder.starts_with("rattle") {
        return Ok(read(folder, Caller::C)?);
    }
    let name = folder.file_name().and_then(|it| it.to_str());
    Ok(Library {
        name: name.ok_or("a folder has a name")?.into(),
        api: serde_json::from_str(&fs::read_to_string(folder.join("api.json"))?)?,
        sources: Default::default(),
    })
}

fn write() -> Result<(), Error> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [folder, language, out] = &words[..] else {
        return Err("bind FOLDER LANGUAGE OUT".into());
    };
    let folder = Path::new(folder);
    let library = library(folder)?;
    let left_out: Vec<&str> = (by_language::refused_by(language).iter().copied())
        .filter(|it| it.starts_with(&format!("{}::", library.name)))
        .collect();
    let files = match language.as_str() {
        "go" => go::files_without(&library, &left_out)?,
        other => return Err(format!("no language {other}").into()),
    };
    for (path, text) in files {
        // The path has its language's folder.
        let path = Path::new(out).join(path);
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
