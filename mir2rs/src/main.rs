//! The command line of `mir2rs`.

use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "\
usage: mir2rs [--speed | --size] CONFIG FOLDER
           write the Rust of this mir2rs.toml's crate to this folder, as the crate's build for speed or size does
       mir2rs --entries PATH... < program.mir > mir.rs
           write only the unsafe functions at these paths, and those that they call";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let outcome = match words[..] {
        ["--entries", ref entries @ ..] if !entries.is_empty() => translate(entries),
        [config, folder] | ["--speed", config, folder] if !config.starts_with('-') => {
            mir2rs::write(Path::new(config), Path::new(folder), mir2rs::Goal::Speed)
        }
        ["--size", config, folder] => {
            mir2rs::write(Path::new(config), Path::new(folder), mir2rs::Goal::Size)
        }
        _ => Err(USAGE.to_string()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn translate(entries: &[&str]) -> Result<(), String> {
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|error| format!("can't read the MIR: {error}"))?;
    let entries: Vec<String> = entries.iter().map(|it| it.to_string()).collect();
    print!("{}", mir2rs::translate(&text, &entries)?);
    Ok(())
}
