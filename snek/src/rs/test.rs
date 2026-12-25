use crate::mir::{Kind, Mirs};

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
