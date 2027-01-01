//! Installed only in the private workspace of `snek test --allow-stale-mir`.
use std::{env, fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    check_wasm();
    println!("cargo::rustc-check-cfg=cfg(mir2rs_scalar)");
    println!("cargo::rustc-check-cfg=cfg(mir2rs_test_sets)");
    let goal = match env::var("OPT_LEVEL").unwrap().as_str() {
        "s" | "z" => "size",
        _ => "speed",
    };
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let source = root
        .join("../../.tmp")
        .join(goal)
        .join(env::var("CARGO_PKG_NAME").unwrap());
    println!("cargo::rerun-if-changed={}", source.display());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        fs::copy(entry.path(), out.join(entry.file_name()))?;
    }
    Ok(())
}
