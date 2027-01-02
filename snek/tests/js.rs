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

#[cfg(feature = "ffi")]
#[test]
fn web_pack_refuses_uncached_external_crate() {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn copy(from: &Path, to: &Path) {
        if from.is_dir() {
            fs::create_dir_all(to).unwrap();
            for entry in fs::read_dir(from).unwrap() {
                let name = entry.unwrap().file_name();
                copy(&from.join(&name), &to.join(&name));
            }
        } else {
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(from, to).unwrap();
        }
    }

    let ours = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let work = tempfile::tempdir().unwrap();
    let root = work.path().join("checkout");
    fs::create_dir_all(root.join("rattle/corpus")).unwrap();
    fs::copy(ours.join("snek.toml"), root.join("snek.toml")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = []\n[workspace.package]\nlicense = \"MIT\"\nrepository = \"https://github.com/kixel-ai/snek\"\n",
    )
    .unwrap();
    copy(&ours.join("rattle/record"), &root.join("rattle/record"));
    copy(&ours.join("rattle/slab"), &root.join("rattle/slab"));
    copy(
        &ours.join("generated/slab/Cargo.toml"),
        &root.join("generated/slab/Cargo.toml"),
    );

    // Commit the temporary checkout so `snek ffi pack` passes its clean-checkout check.
    let run_git = |args: &[&str]| {
        let mut cmd = Command::new("git");
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
            cmd.env_remove(name);
        }
        let out = cmd
            .current_dir(&root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .args([
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    run_git(&["init", "-q"]);
    run_git(&["add", "-A"]);
    run_git(&["commit", "-qm", "init"]);

    // Seed only the MIR object into an empty cache (no external git/ checkouts).
    let cache = work.path().join("cache");
    let hash = fs::read_to_string(root.join("rattle/slab/mir/rpkg.sha256")).unwrap();
    let mir = format!("snek/mir/{}.rpkg.zst", &hash[..64]);
    let host_cache = std::env::var_os("XDG_CACHE_HOME")
        .filter(|it| !it.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::home_dir().unwrap().join(".cache"));
    fs::create_dir_all(cache.join("snek/mir")).unwrap();
    fs::copy(host_cache.join(&mir), cache.join(&mir)).unwrap();

    for (label, args) in [
        (
            "snek js --offline",
            vec![
                "js".into(),
                "slab".into(),
                "--offline".into(),
                "--out".into(),
                work.path().join("out-js").into_os_string(),
            ],
        ),
        (
            "snek ffi pack --lang web",
            vec![
                "ffi".into(),
                "pack".into(),
                "slab".into(),
                "--lang".into(),
                "web".into(),
                "--out".into(),
                work.path().join("out-pack").into_os_string(),
            ],
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_snek"))
            .args(&args)
            .current_dir(&root)
            .env_remove("CARGO_MANIFEST_DIR")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env("XDG_CACHE_HOME", &cache)
            .env("SNEK_NO_DOWNLOAD", "1")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            !output.status.success(),
            "{label} must fail closed when external git cache is empty:\n{combined}"
        );
        assert!(
            combined.contains("slab_store"),
            "{label} must name missing crate:\n{combined}"
        );
        assert!(
            combined.contains("run `snek fetch --sources`"),
            "{label} must direct user to `snek fetch --sources`:\n{combined}"
        );
        assert!(
            !cache.join("snek/git").exists(),
            "{label} must not download external repos into cache"
        );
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
