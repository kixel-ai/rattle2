//! Write the three files of a web package. Only the MIR is proven.
use crate::Source;
use std::{fs, path::Path, process::Command};

/// Build one module and optimize it with the Binaryen pinned by flake.lock.
pub fn package(sources: Vec<Source>, out: &Path) -> Result<(), String> {
    let (module, description) = crate::config::web(sources)?;
    let version = Command::new("wasm-opt")
        .arg("--version")
        .output()
        .map_err(|e| format!("snek js needs wasm-opt from the dev shell: {e}"))?;
    if !version.status.success() || version.stdout != b"wasm-opt version 133\n" {
        return Err("snek js needs wasm-opt version 133 from the dev shell".into());
    }
    let io = |error: std::io::Error| error.to_string();
    let dir = tempfile::tempdir().map_err(io)?;
    let raw = dir.path().join("raw.wasm");
    let wasm = dir.path().join("index.wasm");
    fs::write(&raw, module).map_err(io)?;
    let status = Command::new("wasm-opt")
        .args([
            "--enable-gc",
            "--enable-reference-types",
            "--enable-simd",
            "--enable-bulk-memory",
            "--enable-multivalue",
            "--enable-nontrapping-float-to-int",
            "--enable-sign-ext",
            "--enable-mutable-globals",
            "-O3",
        ])
        .arg(raw)
        .arg("-o")
        .arg(&wasm)
        .status()
        .map_err(io)?;
    if !status.success() {
        return Err(format!("wasm-opt failed with {status}"));
    }
    fs::create_dir_all(out).map_err(io)?;
    fs::copy(wasm, out.join("index.wasm")).map_err(io)?;
    let declarations: crate::describe::Description =
        serde_json::from_str(&description).map_err(|error| error.to_string())?;
    fs::write(out.join("index.json"), description).map_err(io)?;
    fs::write(
        out.join("index.d.ts"),
        crate::typescript::generate(&declarations).map_err(|error| error.to_string())?,
    )
    .map_err(io)?;
    fs::write(
        out.join("index.d.mts"),
        crate::typescript::generate(&declarations).map_err(|error| error.to_string())?,
    )
    .map_err(io)?;
    fs::write(out.join("index.mjs"), include_str!("../web.mjs")).map_err(io)?;
    Ok(())
}
