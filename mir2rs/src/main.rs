//! The command line of `mir2rs`.

use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "\
usage: mir2rs [--check] CONFIG...
           write the crate of each mir2rs.toml, or check that it is what this would write
       mir2rs --entries PATH... < program.mir > mir.rs
           write only the unsafe functions at these paths, and those that they call";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let outcome = match words[..] {
        ["--entries", ref entries @ ..] if !entries.is_empty() => translate(entries),
        ["--check", ref configs @ ..] if !configs.is_empty() => each(configs, check),
        [first, ..] if !first.starts_with('-') => each(&words, write),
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

fn each(configs: &[&str], act: fn(&Path, &str) -> Result<(), String>) -> Result<(), String> {
    for config in configs {
        for (path, text) in mir2rs::generate(Path::new(config))
            .map_err(|error| format!("{config}: {error}"))?
        {
            act(&path, &text)?;
        }
    }
    Ok(())
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|error| format!("can't write {}: {error}", path.display()))
}

fn check(path: &Path, text: &str) -> Result<(), String> {
    let found = std::fs::read_to_string(path)
        .map_err(|error| format!("can't read {}: {error}", path.display()))?;
    if found == text {
        return Ok(());
    }
    Err(format!(
        "{} isn't what mir2rs writes now. Run `just mir2rs`",
        path.display()
    ))
}
