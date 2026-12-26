//! Exercise the CLI's public HTTPS reads and toolchain verification against an independent local HTTP server.
#![cfg(unix)]

#[test]
fn public_reads_and_toolchain() {
    let status = std::process::Command::new("python3")
        .args(["tests/artifacts.py", env!("CARGO_BIN_EXE_snek")])
        .env_remove("CARGO_MANIFEST_DIR")
        .status()
        .unwrap();
    assert!(status.success());
}
