//! Exercise the CLI, including curl's SigV4 signing, against an independent local HTTP server.
#![cfg(unix)]

#[test]
fn public_reads_and_backfill() {
    let status = std::process::Command::new("python3")
        .args(["tests/artifacts.py", env!("CARGO_BIN_EXE_snek")])
        .env_remove("CARGO_MANIFEST_DIR")
        .status()
        .unwrap();
    assert!(status.success());
}
