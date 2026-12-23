//! Copies moq-net's ledger, which is private to it, so that `src/ledger.rs` can include it.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=Cargo.lock");
    let output = Command::new(std::env::var_os("CARGO").expect("cargo sets it"))
        .args(["metadata", "--format-version", "1", "--offline"])
        .output()
        .expect("cargo runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON");
    let manifest = metadata["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|it| it["name"] == "moq-net")
        .and_then(|it| it["manifest_path"].as_str())
        .expect("a dependency");
    let source = Path::new(manifest).with_file_name("src/ledger.rs");
    let text = std::fs::read_to_string(&source).expect("moq-net has a ledger");
    // Comments on a whole module can't be included in the middle of one.
    let text: String = text
        .lines()
        .filter(|it| !it.starts_with("//!"))
        .map(|it| format!("{it}\n"))
        .collect();
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets it")).join("ledger.rs");
    std::fs::write(out, text).expect("cargo made the folder");
}
