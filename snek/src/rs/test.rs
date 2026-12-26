use crate::mir::{Kind, Mirs};
use std::fs;
use std::path::Path;

#[path = "../../build/translator.rs"]
mod translator;

/// `build.rs` has no `snek`, so both sides know where the MIR is.
#[test]
fn a_build_reads_what_snek_keeps() {
    let mirs = Mirs::new(&crate::caches().unwrap().join("snek"), Kind::Mir);
    let digest = snek::Digest::of(b"");
    let theirs = mir2rs::store().unwrap().join(format!("{digest}.rpkg.zst"));
    assert_eq!(mirs.path(digest), theirs);
}

/// An edit to the translator makes no proof stale, since nothing that proves has any of it.
#[test]
fn only_this_module_uses_the_translator() {
    let folder = crate::repo::Repo::find().unwrap().root.join("snek/src");
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|it| it.unwrap().path())
        .collect();
    files.retain(|it| it.extension().is_some_and(|it| it == "rs"));
    let uses = |it: &std::path::PathBuf| std::fs::read_to_string(it).unwrap().contains("mir2rs::");
    files.retain(uses);
    let names: Vec<_> = files
        .iter()
        .filter_map(|it| it.file_name()?.to_str())
        .collect();
    assert_eq!(names, ["rs.rs"]);
}

fn digest(root: &Path) -> String {
    translator::digest(root).unwrap().0
}

/// What an edit of the rest of `snek` leaves as it is, or each would write every crate's Rust again.
#[test]
fn the_digest_is_of_the_translator_alone() {
    let own: snek::Digest = super::TRANSLATOR.parse().unwrap();
    let root = crate::repo::Repo::find().unwrap().root;
    assert_eq!(own.to_string(), digest(&root), "build.rs ran too early");

    let folder = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| {
        let path = folder.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    translator::digest(folder.path()).expect_err("there is no translator");
    for name in ["mir2rs", "rattle-ir"] {
        write(&format!("{name}/Cargo.toml"), "");
        write(&format!("{name}/src/lib.rs"), "mod deep;");
        write(&format!("{name}/src/deep/mod.rs"), "");
    }
    let mut before = digest(folder.path());
    assert_eq!(before.len(), 64);
    for path in [
        "snek/src/main.rs",
        "snek/Cargo.toml",
        "mir2rs/tests/all.rs",
        "rattle-lower/src/lib.rs",
    ] {
        write(path, "new");
        assert_eq!(digest(folder.path()), before, "{path}");
    }
    write("mir2rs-rt/src/lib.rs", "new");
    write("mir2rs-rt/Cargo.toml", "new");
    for path in [
        "mir2rs/Cargo.toml",
        "mir2rs/src/new.rs",
        "rattle-ir/src/deep/mod.rs",
        "mir2rs-rt/src/lib.rs",
    ] {
        write(path, "newer");
        let after = digest(folder.path());
        assert_ne!(after, before, "{path}");
        before = after;
    }
}
