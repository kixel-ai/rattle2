//! The command that tidies the cache, which works on a host without Rattle too.

use std::fs;
use std::process::{Command, Output};
use tempfile::TempDir;

#[test]
fn prune_deletes_and_says_so() {
    let cache = TempDir::new().unwrap();
    let prune = |words: &[&str], gigabytes: &str| -> Output {
        Command::new(env!("CARGO_BIN_EXE_snek"))
            .args(["cache", "prune"])
            .args(words)
            .env("XDG_CACHE_HOME", cache.path())
            .env("SNEK_CACHE_GB", gigabytes)
            .env_remove("SNEK_SEED_CACHE")
            .output()
            .unwrap()
    };
    assert!(prune(&[], "20").status.success(), "there is no cache yet");

    for folder in ["objects", "steps", "roots", "runs"] {
        fs::create_dir_all(cache.path().join("snek").join(folder)).unwrap();
    }
    let object = cache
        .path()
        .join(format!("snek/objects/{}.zst", "0".repeat(64)));
    fs::write(&object, "no entry names this").unwrap();
    // One that isn't a number stops it, and nothing is deleted by a guess.
    assert_eq!(prune(&[], "all").status.code(), Some(2));
    let said = String::from_utf8(prune(&["--dry-run"], "20").stdout).unwrap();
    assert_eq!(
        said,
        "would delete 0 steps and 1 files with 1 MB, and 0 MB are left\n"
    );
    assert!(object.exists());
    let said = prune(&["--json"], "20").stdout;
    let said: serde_json::Value = serde_json::from_slice(&said).unwrap();
    let expected =
        serde_json::json!({"entries": 0, "objects": 1, "copies": 0, "freed": 19, "left": 0});
    assert_eq!(said, expected);
    assert!(!object.exists());
}

#[test]
fn prune_keeps_the_checkout_pin_without_a_live_proof() {
    let cache = TempDir::new().unwrap();
    let checkout = TempDir::new().unwrap();
    let current = "a".repeat(40);
    fs::write(checkout.path().join("snek.toml"), format!(
        "repository = 'owner/project'\nmir-url = 'https://example.invalid'\nupstream = {{}}\n[rattle]\ncommit = '{current}'\nhosts = {{}}\n[tools.hosts]\n{}",
        ["aarch64-darwin", "aarch64-linux", "x86_64-linux", "x86_64-windows"]
            .map(|it| format!("{it} = {{ sha256 = '{}' }}\n", "c".repeat(64)))
            .concat()
    )).unwrap();
    let rattle = cache.path().join("snek/rattle");
    let [keep, gone] = [current, "b".repeat(40)].map(|it| rattle.join(it));
    let tools = cache.path().join("snek/tools");
    let [pinned, stale] = ["c", "d"].map(|it| tools.join(it.repeat(64)));
    for path in [&keep, &gone, &pinned, &stale] {
        fs::create_dir_all(path).unwrap();
        fs::File::create(path.with_extension("used"))
            .unwrap()
            .set_modified(std::time::SystemTime::UNIX_EPOCH)
            .unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args(["cache", "prune", "--cache-days", "1"])
        .env("XDG_CACHE_HOME", cache.path())
        .env("CARGO_MANIFEST_DIR", checkout.path())
        .env_remove("SNEK_SEED_CACHE")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(keep.is_dir() && !gone.exists());
    assert!(pinned.is_dir() && !stale.exists());
    assert!(!stale.with_extension("used").exists());
}
