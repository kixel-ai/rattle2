//! Writes one crate's module to standard output, to look at it and to measure:
//! `cargo run -p mir2llvm --example emit -- rattle/spike [--facts wraps,casts,values] [--target linux-arm64] [--cpu x86-64-v3]
//! [--features +ssse3,-avx] [--simd-report] [--checked] [--asan] [--debug] [--export PATH]...`
//!
//! `--simd-report` writes each vector operation that goes lane by lane to standard error.
//!
//! For `bench/bench.py`, `--mir FILE` is the MIR instead, `--rust FOLDER` writes `mir2rs`'s files in place of ours, and
//! `--package FOLDER` writes `bench.rs` and the Rust that calls our object, and prints what that has to export.

#[path = "../tests/kit/mod.rs"]
#[allow(dead_code, reason = "the tests use the rest")]
mod kit;

use mir2llvm::{Facts, Options, Target};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut options = Options::default();
    let mut exports = Vec::new();
    let (mut folder, mut mir, mut rust, mut package) = (None, None, None, None);
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        let mut value = || arguments.next().ok_or(format!("{argument} needs a value"));
        match argument.as_str() {
            "--facts" => {
                for it in value()?.split(',') {
                    match it {
                        "wraps" => options.facts.wraps = true,
                        "casts" => options.facts.casts = true,
                        "values" => options.facts.values = true,
                        "all" => options.facts = Facts::ALL,
                        "none" => options.facts = Facts::default(),
                        _ => return Err(format!("there is no kind of fact `{it}`")),
                    }
                }
            }
            "--target" => {
                options.target = Target::named(&value()?)?;
            }
            "--cpu" => options.cpu = value()?,
            "--features" => options.features = value()?,
            "--simd-report" => options.has_simd_report = true,
            "--checked" => options.is_checked = true,
            "--debug" => options.has_debug = true,
            "--asan" => options.is_sanitized = true,
            "--export" => exports.push(value()?),
            "--mir" => mir = Some(value()?),
            "--rust" => rust = Some(PathBuf::from(value()?)),
            "--package" => package = Some(PathBuf::from(value()?)),
            _ => folder = Some(argument),
        }
    }
    let folder = folder.ok_or("which crate's folder?")?;
    let mut own = kit::Crate::read(Path::new(&folder))?;
    if let Some(path) = mir {
        let text = std::fs::read_to_string(&path).map_err(|it| format!("{path}: {it}"))?;
        own.package.program = rattle_ir::parse::parse(&text)?;
    }
    if let Some(out) = rust {
        return kit::replay::write_rust(&own, &out);
    }
    if let Some(out) = package {
        let mut subjects = kit::replay::SUBJECTS.iter();
        let subject = subjects.find(|it| own.folder.ends_with(it.name));
        let subject = subject.ok_or("the tests have no such crate")?;
        let root = std::env::current_dir().map_err(|it| it.to_string())?;
        let program = kit::replay::benchmark(&root, subject.name)?;
        let exports = kit::replay::write(&own, subject, &root, &out)?;
        std::fs::write(out.join("bench.rs"), program).map_err(|it| it.to_string())?;
        println!("{}", exports.join("\n"));
        return Ok(());
    }
    let exports = if exports.is_empty() {
        own.exports.clone()
    } else {
        exports
    };
    let module = own.module(&exports, &options)?;
    print!("{}", module.text);
    for it in module.scalarized {
        eprintln!("{it}");
    }
    Ok(())
}
