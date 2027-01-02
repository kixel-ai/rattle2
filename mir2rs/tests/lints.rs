//! That a crate which denies warnings, forbids `clippy::disallowed_methods`, builds docs with `-D warnings`,
//! supports Rust 1.91 and declares the runtime `cfg`s can have what `mir2rs` writes.

use std::path::Path;
use std::process::Command;

const RUST: &str = "rust-version = \"1.91\"\n";

/// Bare rustc lint names known to Rust 1.88 `rustc` and `rustdoc`, so generated files never trigger `unknown_lints` there.
const RUST_1_88_LINTS: &[&str] = &[
    "dead_code",
    "improper_ctypes_definitions",
    "non_camel_case_types",
    "non_snake_case",
    "non_upper_case_globals",
    "unreachable_code",
    "unsafe_op_in_unsafe_fn",
    "unused_assignments",
    "unused_braces",
    "unused_comparisons",
    "unused_imports",
    "unused_labels",
    "unused_macros",
    "unused_mut",
    "unused_parens",
    "unused_unsafe",
    "unused_variables",
];

/// Clippy lint groups whose allowance conflicts with `-F clippy::...` on any member lint.
const CLIPPY_GROUPS: &[&str] = &[
    "clippy::all",
    "clippy::cargo",
    "clippy::complexity",
    "clippy::correctness",
    "clippy::default",
    "clippy::nursery",
    "clippy::pedantic",
    "clippy::perf",
    "clippy::restriction",
    "clippy::style",
    "clippy::suspicious",
];

/// Writes a standalone consumer package containing the translated crate.
fn consumer_package(name: &str, rust: &str) -> tempfile::TempDir {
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
            println!("cargo::rustc-check-cfg=cfg(mir2rs_wasm_simd128_lshr_ok)");
            println!("cargo::rustc-check-cfg=cfg(mir2rs_scalar)");
            println!("cargo::rustc-check-cfg=cfg(mir2rs_test_sets)");
        }"#,
    )
    .expect("a build script");
    package
}

/// Runs Clippy, `cargo check` and `cargo doc` on the Rust of this crate, as a package with nothing else.
#[track_caller]
fn lint(name: &str, rust: &str, arguments: &[&str], flags: &str, refused: bool) {
    let package = consumer_package(name, rust);
    let target_dir = package.path().join("target");
    let output = Command::new("cargo")
        .args(["clippy", "--offline", "--lib"])
        .args(arguments)
        .args([
            "--",
            "-D",
            "warnings",
            "-F",
            "clippy::disallowed_methods",
            "--force-warn",
            "clippy::incompatible_msrv",
        ])
        .current_dir(package.path())
        .env("CARGO_TARGET_DIR", &target_dir)
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env("RUSTFLAGS", flags)
        .output()
        .expect("it starts");
    let errors = String::from_utf8_lossy(&output.stderr);
    if refused {
        assert!(
            !output.status.success()
                && errors.contains("https://github.com/kixel-ai/snek/issues/887"),
            "{errors}"
        );
        return;
    }
    assert!(output.status.success(), "{name} clippy: {errors}");
    assert!(!errors.contains("current MSRV"), "{name} msrv: {errors}");

    let check_flags = if flags.is_empty() {
        "-D warnings -F clippy::disallowed_methods".to_string()
    } else {
        format!("{flags} -D warnings -F clippy::disallowed_methods")
    };
    let check = Command::new("cargo")
        .args(["check", "--offline", "--lib"])
        .args(arguments)
        .current_dir(package.path())
        .env("CARGO_TARGET_DIR", &target_dir)
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env("RUSTFLAGS", check_flags)
        .output()
        .expect("it starts");
    let check_errors = String::from_utf8_lossy(&check.stderr);
    assert!(check.status.success(), "{name} check: {check_errors}");

    let doc_flags = if flags.is_empty() {
        "-D warnings".to_string()
    } else {
        format!("{flags} -D warnings")
    };
    let doc = Command::new("cargo")
        .args(["doc", "--offline", "--no-deps"])
        .args(arguments)
        .current_dir(package.path())
        .env("CARGO_TARGET_DIR", &target_dir)
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env("RUSTDOCFLAGS", doc_flags)
        .output()
        .expect("it starts");
    let doc_errors = String::from_utf8_lossy(&doc.stderr);
    assert!(doc.status.success(), "{name} doc: {doc_errors}");
}

/// The first has a second copy for AVX2, whose `cfg`s no other crate has.
/// `views` exercises borrowed views and lifetimes without needing `mismatched_lifetime_syntaxes`.
#[test]
fn a_crate_for_rust_1_91_has_no_warnings() {
    lint("wire_simd", RUST, &[], "", false);
    lint("slab", RUST, &[], "", false);
    lint("views", RUST, &[], "", false);
    // Clippy then asks for what only its own Rust has.
    lint("slab", "", &[], "", false);
}

/// A part of `simd.rs` is only for this.
#[test]
fn a_crate_for_wasm32_has_no_warnings() {
    let target = ["--target", "wasm32-unknown-unknown"];
    lint(
        "wire_simd",
        RUST,
        &target,
        "-Ctarget-feature=+simd128",
        true,
    );
    // #887: Clippy only. Keep linting the wasm intrinsics against the MSRV without running any code.
    lint(
        "wire_simd",
        RUST,
        &target,
        "-Ctarget-feature=+simd128 --cfg mir2rs_wasm_simd128_lshr_ok",
        false,
    );
}

/// Generated lint attributes never allow a Clippy group, never override consumer lint levels with
/// `#![warn(...)]`, and never name a bare rustc lint unknown to Rust 1.88 (such as
/// `mismatched_lifetime_syntaxes`, stabilized in 1.89).
#[test]
fn generated_lint_attributes_are_narrow_and_rust_1_88_compatible() {
    let package = consumer_package("views", RUST);
    let src = package.path().join("src");
    for file in ["lib.rs", "api.rs", "mir.rs"] {
        let text = std::fs::read_to_string(src.join(file)).expect("generated file");
        for line in text.lines() {
            let trimmed = line.trim();
            assert!(
                !trimmed.starts_with("#![warn(") && !trimmed.starts_with("#![deny("),
                "{file} overrides consumer lint level: {trimmed}"
            );
            let inner = trimmed
                .strip_prefix("#![allow(")
                .or_else(|| trimmed.strip_prefix("#[allow("));
            let Some(inner) = inner else {
                continue;
            };
            let list = inner
                .strip_suffix(")]")
                .unwrap_or_else(|| panic!("{file}: unexpected allow syntax: {trimmed}"));
            for raw in list.split(',') {
                let lint = raw.trim();
                assert!(
                    !CLIPPY_GROUPS.contains(&lint),
                    "{file} allows Clippy group `{lint}`, which conflicts with `-F clippy::disallowed_methods`"
                );
                if lint.starts_with("clippy::") || lint.starts_with("rustdoc::") {
                    continue;
                }
                assert!(
                    RUST_1_88_LINTS.contains(&lint),
                    "{file} allows bare lint `{lint}`, which is not in the Rust 1.88 allowlist"
                );
            }
        }
    }
    for file in ["rt.rs", "simd.rs"] {
        let text = std::fs::read_to_string(src.join(file)).expect("runtime file");
        assert!(
            !text.contains("clippy::all") && !text.contains("mismatched_lifetime_syntaxes"),
            "{file} must not allow clippy::all or mismatched_lifetime_syntaxes"
        );
    }
}

/// A downstream crate's `clippy.toml` `disallowed-methods` policy stays enforced alongside generated
/// code, and a negative control confirms `-F clippy::disallowed_methods` actually catches violations.
#[test]
fn consumer_disallowed_methods_policy_is_preserved() {
    let package = consumer_package("slab", RUST);
    let target_dir = package.path().join("target");
    let disallowed = if cfg!(target_os = "linux") {
        "disallowed-methods = [\"std::env::var\", \"std::sync::Mutex::lock\"]\n"
    } else {
        "disallowed-methods = [\"std::env::var\"]\n"
    };
    std::fs::write(package.path().join("clippy.toml"), disallowed).expect("clippy.toml");

    let run_clippy = || {
        Command::new("cargo")
            .args([
                "clippy",
                "--offline",
                "--lib",
                "--",
                "-D",
                "warnings",
                "-F",
                "clippy::disallowed_methods",
            ])
            .current_dir(package.path())
            .env("CARGO_TARGET_DIR", &target_dir)
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .output()
            .expect("it starts")
    };

    let clean = run_clippy();
    let clean_errors = String::from_utf8_lossy(&clean.stderr);
    assert!(
        clean.status.success(),
        "clean consumer failed: {clean_errors}"
    );

    // Negative control: calling the disallowed method in consumer code must still fail.
    let lib = package.path().join("src/lib.rs");
    let original = std::fs::read_to_string(&lib).expect("lib.rs");
    std::fs::write(
        &lib,
        format!("{original}\npub fn bad_policy_call() {{ let _ = std::env::var(\"HOME\"); }}\n"),
    )
    .expect("updated lib.rs");
    let rejected = run_clippy();
    let rejected_errors = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        !rejected.status.success() && rejected_errors.contains("disallowed_methods"),
        "expected disallowed_methods error, got: {rejected_errors}"
    );
}
