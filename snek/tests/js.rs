//! Check the actual CLI, including the output a build script sees on refusal.
#![cfg(feature = "llvm")]

use serde_json::Value;
use std::process::Command;

#[test]
fn interpreter_exports_are_opt_in() {
    for include in [false, true] {
        let folder = tempfile::tempdir().unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_snek"));
        cmd.args(["js", "slab"]);
        if include {
            cmd.arg("--include-tests");
        }
        let output = cmd
            .arg("--out")
            .arg(folder.path())
            .current_dir("..")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        // The section is the last one, so its JSON goes to the end.
        let wasm = std::fs::read(folder.path().join("index.wasm")).unwrap();
        let name = b"snek.index";
        let at = wasm.windows(name.len()).rposition(|it| it == name);
        let index: Value = serde_json::from_slice(&wasm[at.unwrap() + name.len()..]).unwrap();
        assert!(!folder.path().join("index.json").exists());
        let exported = |path: &str| {
            index["functions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["export"] == path)
        };
        assert!(exported("slab::store::impl-StreamSlab::append"));
        assert_eq!(exported("slab::cases::cache_cases"), include);
    }
}

#[test]
fn size_flag_shrinks_web_output_and_refuses_non_web_pack() {
    let speed = tempfile::tempdir().unwrap();
    let size = tempfile::tempdir().unwrap();
    for (out, flag) in [(speed.path(), false), (size.path(), true)] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_snek"));
        cmd.args(["js", "slab"]);
        if flag {
            cmd.arg("--size");
        }
        let output = cmd
            .arg("--out")
            .arg(out)
            .current_dir("..")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let speed_wasm = std::fs::read(speed.path().join("index.wasm")).unwrap();
    let size_wasm = std::fs::read(size.path().join("index.wasm")).unwrap();
    assert!(
        size_wasm.len() < speed_wasm.len(),
        "expected --size wasm ({}) < default ({})",
        size_wasm.len(),
        speed_wasm.len()
    );

    #[cfg(feature = "ffi")]
    for (args, expected) in [
        (
            &["ffi", "pack", "slab", "--lang", "c", "--size"][..],
            "--size is only supported for --lang web, not c",
        ),
        (
            &["ffi", "pack", "slab", "--lang", "c,web", "--size"][..],
            "--size is only supported for --lang web, not c",
        ),
        (
            &["ffi", "pack", "slab", "--size"][..],
            "--size is only supported for --lang web, not python",
        ),
        (
            &["ffi", "slab", "--lang", "c", "--size"][..],
            "only `snek ffi pack` takes",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_snek"))
            .args(args)
            .current_dir("..")
            .output()
            .unwrap();
        assert!(!output.status.success(), "{args:?} unexpectedly succeeded");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
    }
}
