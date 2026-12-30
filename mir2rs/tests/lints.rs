//! That a crate which denies warnings, supports Rust 1.91 and declares the runtime `cfg`s can have what `mir2rs` writes.

use std::path::Path;
use std::process::Command;

const RUST: &str = "rust-version = \"1.91\"\n";

/// Runs Clippy on the Rust of this crate, as a package with nothing else.
#[track_caller]
fn lint(name: &str, rust: &str, arguments: &[&str], flags: &str) {
    let package = tempfile::tempdir().expect("a folder");
    let source = package.path().join("src");
    std::fs::create_dir(&source).expect("a folder");
    let folder = Path::new("../rattle").join(name);
    mir2rs::write(&folder, &source, mir2rs::Goal::Speed, None).expect("a translation");
    let manifest = format!("[package]\nname = \"consumer\"\nedition = \"2024\"\n{rust}");
    std::fs::write(package.path().join("Cargo.toml"), manifest).expect("a file");
    std::fs::write(
        package.path().join("build.rs"),
        r#"fn main() {
            println!("cargo::rustc-check-cfg=cfg(mir2rs_scalar)");
            println!("cargo::rustc-check-cfg=cfg(mir2rs_test_sets)");
        }"#,
    )
    .expect("a build script");
    let output = Command::new("cargo")
        .args(["clippy", "--offline"])
        .args(arguments)
        // `api.rs` and `mir.rs` allow all of Clippy, which would hide a function that Rust 1.91 lacks.
        .args(["--", "-D", "warnings"])
        .args(["--force-warn", "clippy::incompatible_msrv"])
        .current_dir(package.path())
        .env("CARGO_TARGET_DIR", package.path().join("target"))
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env("RUSTFLAGS", flags)
        .output()
        .expect("it starts");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{name}: {errors}");
    assert!(!errors.contains("current MSRV"), "{name}: {errors}");
}

/// The first has a second copy for AVX2, whose `cfg`s no other crate has.
#[test]
fn a_crate_for_rust_1_91_has_no_warnings() {
    lint("wire_simd", RUST, &[], "");
    lint("slab", RUST, &[], "");
    // Clippy then asks for what only its own Rust has.
    lint("slab", "", &[], "");
}

/// A part of `simd.rs` is only for this.
#[test]
fn a_crate_for_wasm32_has_no_warnings() {
    let target = ["--target", "wasm32-unknown-unknown"];
    lint("wire_simd", RUST, &target, "-Ctarget-feature=+simd128");
}
