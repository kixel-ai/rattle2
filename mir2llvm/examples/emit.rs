//! Writes one crate's module to standard output, to look at it and to measure:
//! `cargo run -p mir2llvm --example emit -- rattle/spike [--facts wraps,casts,values] [--target linux-arm64] [--cpu x86-64-v3]
//! [--features +ssse3,-avx] [--simd-report] [--checked] [--asan] [--debug] [--export PATH]...`
//!
//! `--simd-report` writes each vector operation that goes lane by lane to standard error.
//!
//! For a hosted process use --hosted CRATE::main --mir PROGRAM.json with the output of mirtext program.
//!
//! `--wide` writes the module of the proven helpers that LLVM calls for numbers of 128 bits.
//!
//! For `bench/bench.py`, `--mir FILE` is the MIR instead, `--rust FOLDER` writes `mir2rs`'s files in place of ours, and
//! `--package FOLDER` writes `bench.rs` and the Rust that calls our object, and prints what that has to export.

#[path = "../tests/kit/mod.rs"]
#[allow(dead_code, reason = "the tests use the rest")]
mod kit;

use mir2llvm::{Facts, Machine, NativeOptions, NativeTarget};
use std::path::{Path, PathBuf};

fn main() -> Result<(), String> {
    let mut options = NativeOptions::new(NativeTarget::LinuxX64);
    let (mut target, mut cpu, mut features) = (options.target(), String::new(), String::new());
    let mut exports = Vec::new();
    let (mut folder, mut mir, mut rust, mut package, mut hosted) = (None, None, None, None, None);
    let mut arguments = std::env::args().skip(1);
    let mut wide = false;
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
            "--target" => target = NativeTarget::named(&value()?)?,
            "--cpu" => cpu = value()?,
            "--features" => features = value()?,
            "--simd-report" => options.has_simd_report = true,
            "--checked" => options.is_checked = true,
            "--debug" => options.has_debug = true,
            "--asan" => options.is_sanitized = true,
            "--hosted" => hosted = Some(value()?),
            "--export" => exports.push(value()?),
            "--mir" => mir = Some(value()?),
            "--rust" => rust = Some(PathBuf::from(value()?)),
            "--wide" => wide = true,
            "--package" => package = Some(PathBuf::from(value()?)),
            _ => folder = Some(argument),
        }
    }
    options.machine = Machine::parse(target, &cpu, &features)?;
    if wide {
        print!("{}", mir2llvm::wide(options)?.text);
        return Ok(());
    }
    if let Some(entry) = hosted {
        if !exports.is_empty() || folder.is_some() || rust.is_some() || package.is_some() {
            return Err("--hosted takes a program from --mir without library exports".into());
        }
        let path = mir.as_ref().ok_or("--hosted needs --mir PROGRAM.json")?;
        let bytes = std::fs::read(path).map_err(|it| format!("{path}: {it}"))?;
        let program = rattle_ir::pkg::unproved_program(&bytes)?;
        let input: mir2llvm::Input = if options.facts == Facts::NONE {
            (&program).into()
        } else {
            kit::proven(&program).into()
        };
        let module = mir2llvm::hosted::translate(input, &entry, &options)?;
        print!("{}", module.text);
        return Ok(());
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
