//! `replay FOLDER`: writes C to stdout that makes each call which Rattle's interpreter recorded of a crate, and
//! compares each answer. FOLDER is the crate's own in `rattle/`. With `--outline`, it writes what the C header declares instead.
//!
//! It makes them up to three times: with the plain functions, with their `_ref` twins, and with both on a thread of Rust's where
//! there is a `_homed` one. It knows the C ABI, and never reads the glue.
//!
//! `replay --go OUT FOLDER` writes the crate's Go package to the Go module in OUT, and a test that makes the same calls with it.

mod c;
mod go;

use snek_ffi::abi::Abi;
use std::path::PathBuf;
use std::process::ExitCode;

type Error = Box<dyn std::error::Error>;

fn write() -> Result<(), Error> {
    let mut words = std::env::args().skip(1);
    let mut words = words.by_ref().peekable();
    let is_outline = words.next_if(|it| it == "--outline").is_some();
    let usage = "replay [--outline | --go OUT] FOLDER";
    let go = match words.next_if(|it| it == "--go") {
        Some(_) => Some(PathBuf::from(words.next().ok_or(usage)?)),
        None => None,
    };
    let folder = PathBuf::from(words.next().ok_or(usage)?);
    let library = snek_ffi::read(&folder)?;
    if is_outline {
        print!("{}", library.outline()?);
        return Ok(());
    }
    let abi = Abi::new(&library.api, &library.name)?;
    let calls = std::fs::read_to_string(folder.join("mir/calls.txt"))?;
    let calls: Vec<serde_json::Value> = (calls.lines())
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    let mut answered = Vec::new();
    for it in std::fs::read_dir(folder.join("mir"))? {
        let name = it?
            .file_name()
            .into_string()
            .map_err(|_| "a file's name isn't text")?;
        answered.extend(name.strip_suffix(".txt").map(str::to_string));
    }
    if let Some(out) = go {
        let mut files = snek_ffi::go_files(&library)?;
        let test = go::program(&abi, &calls, &answered)?;
        files.push((format!("{}_test.go", snek_ffi::go::package(&abi)), test));
        for (path, text) in files {
            let path = out.join(path);
            std::fs::create_dir_all(path.parent().ok_or("no folder")?)?;
            std::fs::write(path, text)?;
        }
        return Ok(());
    }
    print!("{}", c::program(&abi, &calls, &answered)?);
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
