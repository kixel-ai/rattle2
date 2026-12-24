//! That the `mir2rs` behind `snek rs` can't make the mistakes of mir2rs/tests/planted.py, whatever the environment says.

use std::process::Command;

/// The files that `mir2rs` writes for `slab`, whose Rust each of the mistakes below changes.
fn written(mistake: Option<&str>) -> Vec<String> {
    let folder = tempfile::tempdir().expect("a folder");
    let program = std::env::var_os("CARGO_BIN_EXE_snek").expect("Cargo names the program");
    let mut command = Command::new(program);
    command
        .args(["rs", "emit", "slab", "--out"])
        .arg(folder.path())
        .env_remove("MIR2RS_PLANTED")
        .envs(mistake.map(|it| ("MIR2RS_PLANTED", it)));
    assert!(command.status().expect("it starts").success());
    let read = |name: &str| std::fs::read_to_string(folder.path().join(name));
    ["api.rs", "lib.rs", "mir.rs", "rt.rs", "simd.rs"]
        .map(|it| read(it).expect("a file"))
        .into()
}

/// It also fails if a feature that is on by default has them.
#[test]
fn we_ship_no_mistake() {
    let right = written(None);
    // Two in what it writes itself, and two in the runtime.
    for mistake in ["saturating", "bounds", "subtraction", "leak"] {
        assert!(written(Some(mistake)) == right, "it can make `{mistake}`");
    }
}
