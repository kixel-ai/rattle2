//! Has `snek` write the Rust of this crate's proven MIR, unless the package has it already, as each published one does.

use std::{env, path::Path, process::Command};

fn main() {
    println!("cargo::rustc-check-cfg=cfg(rattle_packaged)");
    let here = env::var("CARGO_MANIFEST_DIR").unwrap();
    let here = Path::new(&here);
    if here.join("src/generated/lib.rs").exists() {
        println!("cargo::rerun-if-changed=src/generated");
        println!("cargo::rustc-cfg=rattle_packaged");
        return;
    }
    println!("cargo::rerun-if-changed=snek.toml");
    println!("cargo::rerun-if-changed=mir/rpkg.sha256");
    // Another `snek` may write other Rust.
    let folders = env::var_os("PATH").unwrap_or_default();
    let mut found = env::split_paths(&folders).map(|it| it.join("snek"));
    if let Some(snek) = found.find(|it| it.is_file()) {
        println!("cargo::rerun-if-changed={}", snek.display());
    }
    let name = here.file_name().unwrap().to_str().unwrap();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("generated");
    let mut snek = Command::new("snek");
    snek.args(["rs", "emit", name, "--out"]).arg(out);
    if matches!(env::var("OPT_LEVEL").unwrap().as_str(), "s" | "z") {
        snek.arg("--size");
    }
    match snek.status() {
        Ok(status) if status.success() => {}
        Ok(status) => panic!(
            "`snek rs emit` failed with {status}: if this host lacks the MIR, run `snek fetch {name}`"
        ),
        Err(error) => panic!(
            "can't run `snek`, which a Git checkout needs and the crate on crates.io doesn't: {error}. Install it from https://github.com/kixel-ai/rattle2"
        ),
    }
}
