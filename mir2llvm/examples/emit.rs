//! Writes one crate's module to standard output, to look at it and to measure:
//! `cargo run -p mir2llvm --example emit -- rattle/spike [--facts wraps,casts,values] [--target linux-arm64] [--cpu x86-64-v3]
//! [--checked] [--asan] [--mistake no-alias] [--export PATH]...`

#[path = "../tests/kit/mod.rs"]
#[allow(dead_code, reason = "the tests use the rest")]
mod kit;

use mir2llvm::{Facts, Mistake, Options, Target};
use std::path::Path;

fn main() -> Result<(), String> {
    let mut options = Options::default();
    let mut exports = Vec::new();
    let mut folder = None;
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
            _ => folder = Some(argument),
        }
    }
    let folder = folder.ok_or("which crate's folder?")?;
    let own = kit::Crate::read(Path::new(&folder))?;
    let exports = if exports.is_empty() {
        own.exports.clone()
    } else {
        exports
    };
    print!("{}", own.translate(&exports, &options)?);
    Ok(())
}
