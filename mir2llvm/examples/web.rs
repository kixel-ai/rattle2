//! Writes a web package of some crates, joined to one module:
//! `cargo run -p mir2llvm --example web -- OUT rattle/moq_auth [rattle/moq_wire]... [--size] [--features +simd128] [--export PATH]...`
//!
//! It needs the LLVM shell, `nix develop .#llvm`, and its `wasm-opt`. `OUT/index.mjs` is what a program loads. `--size` is for the
//! smallest one, and else it is the fastest. With `--export`, only these paths are exports.

#[path = "../tests/kit/mod.rs"]
#[allow(dead_code, reason = "the tests use the rest")]
mod kit;

use mir2llvm::Features;
use mir2llvm::web::{Built, Level, Source};
use std::path::Path;

fn main() -> Result<(), String> {
    let (mut level, mut features, mut exports) = (Level::Speed, Features::default(), Vec::new());
    let mut paths = Vec::new();
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        let mut value = || arguments.next().ok_or(format!("{argument} needs a value"));
        match argument.as_str() {
            "--size" => level = Level::Size,
            "--features" => features = features.parse(&value()?)?,
            "--export" => exports.push(value()?),
            it if it.starts_with("--") => return Err(format!("there is no {it}")),
            _ => paths.push(argument),
        }
    }
    let [out, crates @ ..] = &paths[..] else {
        return Err("which folder is it for?".into());
    };
    let mut sources = Vec::new();
    for it in crates {
        let folder = Path::new(it);
        let own = match &exports[..] {
            [] => kit::Crate::read(folder)?.exports,
            all => {
                let name = folder.file_name().and_then(|it| it.to_str());
                let start = format!("{}::", name.ok_or("a crate's folder has a name")?);
                all.iter()
                    .filter(|it| it.starts_with(&start))
                    .cloned()
                    .collect()
            }
        };
        sources.push(Source::read(folder, own)?);
    }
    let source = Source::join(sources)?;
    let work = tempfile::tempdir().map_err(|it| it.to_string())?;
    Built::new(&source, features, level, work.path())?.write(Path::new(out))
}
