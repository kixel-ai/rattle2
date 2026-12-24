//! Writes one crate's module to standard output, to look at it and to measure:
//! `cargo run -p mir2llvm --example emit -- rattle/spike [--facts wraps,casts,values] [--target linux-arm64] [--cpu x86-64-v3]
//! [--checked] [--asan] [--mistake no-alias] [--export PATH]...`
//!
//! For `bench/bench.py`, `--mir FILE` is the MIR instead, `--rust FOLDER` writes `mir2rs`'s files in place of ours, and
//! `--packages FOLDER` writes the packages of the benchmark and prints what our object has to export.

#[path = "../tests/kit/mod.rs"]
#[allow(dead_code, reason = "the tests use the rest")]
mod kit;

use mir2llvm::{Facts, Mistake, Options, Target};
use std::path::{Path, PathBuf};

fn main() -> Result<(), String> {
    let mut options = Options::default();
    let mut exports = Vec::new();
    let (mut folder, mut mir, mut rust, mut packages) = (None, None, None, None);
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
                let name = value()?;
                let mut all = Target::ALL.into_iter();
                options.target = all
                    .find(|it| kit::name(*it) == name)
                    .ok_or(format!("there is no target `{name}`"))?;
            }
            "--cpu" => options.cpu = value()?,
            "--checked" => options.is_checked = true,
            "--asan" => options.is_sanitized = true,
            "--mistake" => {
                options.mistake = Some(match value()?.as_str() {
                    "no-alias" => Mistake::NoAlias,
                    it => return Err(format!("only the tests plant `{it}`")),
                })
            }
            "--export" => exports.push(value()?),
            "--mir" => mir = Some(value()?),
            "--rust" => rust = Some(PathBuf::from(value()?)),
            "--packages" => packages = Some(PathBuf::from(value()?)),
            _ => folder = Some(argument),
        }
    }
    let folder = folder.ok_or("which crate's folder?")?;
    let mut own = kit::Crate::read(Path::new(&folder))?;
    if let Some(path) = mir {
        own.mir = std::fs::read_to_string(&path).map_err(|it| format!("{path}: {it}"))?;
    }
    if let Some(out) = rust {
        for (name, text) in mir2rs::generate(&own.folder, &own.mir, mir2rs::Goal::Speed, None)? {
            std::fs::write(out.join(name), text).map_err(|it| format!("{name}: {it}"))?;
        }
        return Ok(());
    }
    if let Some(out) = packages {
        let mut subjects = kit::replay::SUBJECTS.iter();
        let subject = subjects.find(|it| own.folder.ends_with(it.name));
        let subject = subject.ok_or("no benchmark has that crate")?;
        let root = std::env::current_dir().map_err(|it| it.to_string())?;
        kit::replay::write_rust(&own, subject.name, &root, &out.join(format!("rs_{}", subject.name)))?;
        let exports = kit::replay::write(&own, subject, &root, &out.join(subject.name))?;
        println!("{}", exports.join("\n"));
        return Ok(());
    }
    let exports = if exports.is_empty() {
        own.exports.clone()
    } else {
        exports
    };
    print!("{}", own.translate(&exports, &options)?);
    Ok(())
}
