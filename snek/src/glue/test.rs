use super::*;
use crate::mir::Kind;
use crate::repo::SOURCES_FILE;
use snek::Digest;
use tempfile::TempDir;

/// A checkout where `f_c` is of the crate `f`, and `l_py` and `l_pyraw` of a library of `f` and `g`, of which `g` isn't translated.
fn checkout() -> (TempDir, Repo) {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap();
    let snek = format!(
        "repository = \"a/b\"\n[rattle]\ncommit = \"{}\"\nhosts = {{}}\n[upstream]\n",
        "0".repeat(40)
    );
    for (path, text) in [
        ("snek.toml", snek.as_str()),
        ("rattle/f/snek.toml", "[rs]\nexports = [\"f::f\"]"),
        ("rattle/g/snek.toml", ""),
        (
            "rattle/f_c/snek.toml",
            "generated = { from = \"f\", lang = \"c\" }\ndeps = [\"f\"]\n[c.exports]\n'f::f' = 'f'",
        ),
        (
            "rattle/l_py/snek.toml",
            "generated = { from = \"some/l\", lang = \"python\" }\ndeps = [\"l_pyraw\"]\n[c.exports]\n'f::f' = 'f'",
        ),
        (
            "rattle/l_pyraw/snek.toml",
            "generated = { from = \"some/l\", lang = \"python\" }",
        ),
        (
            "some/l/library.toml",
            "name = \"l\"\n[[crates]]\ncrate = \"f\"\nmodule = \"m\"\n[[crates]]\ncrate = \"g\"",
        ),
    ] {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    (folder, Repo::at(root).unwrap())
}

#[test]
fn each_names_what_it_is_written_from() {
    let (_folder, repo) = checkout();
    let manifest = repo.manifest().unwrap();
    let all = among(&manifest, manifest.crates());
    assert_eq!(
        all.iter().collect::<Vec<_>>(),
        ["rattle/f_c", "rattle/l_py", "rattle/l_pyraw"]
            .iter()
            .collect::<Vec<_>>()
    );
    for folder in all {
        let it = manifest.generated(folder).unwrap();
        assert_eq!(
            given(&repo, &manifest, it).unwrap(),
            ["rattle/f"],
            "{folder}"
        );
    }
    let read = read(&repo, &manifest);
    assert_eq!(
        read.into_iter().collect::<Vec<_>>(),
        ["some/l/library.toml"]
    );
}

#[test]
fn nothing_is_written_without_the_mir_that_it_is_written_from() {
    let (_folder, repo) = checkout();
    let manifest = repo.manifest().unwrap();
    let all = among(&manifest, manifest.crates());
    let mirs = Mirs::new(&repo.root.join("cache"), Kind::Mir);
    let can = || can_write(&repo, &manifest, &all, &mirs).unwrap();
    assert!(!can());
    // Git has its hash, and then this host has it too.
    let mir = repo.folder("f/mir");
    fs::create_dir_all(&mir).unwrap();
    fs::write(mir.join(SOURCES_FILE), b"").unwrap();
    let beside = [(SOURCES_FILE.to_owned(), Digest::of(b""))].into();
    let hashes = mir::hash_file(Digest::of(b"mir"), &beside);
    fs::write(mir.join(mir::HASH_FILE), hashes).unwrap();
    assert!(!can());
    mirs.add(b"mir").unwrap();
    assert!(can());

    // That is no package. All of a library fail together, and none is there.
    let failed = try_write(&repo, &manifest, &all);
    assert_eq!(failed.len(), 3);
    assert_eq!(failed["rattle/l_py"], failed["rattle/l_pyraw"]);
    assert!(
        failed["rattle/l_py"].contains("rattle/l_py and rattle/l_pyraw"),
        "{failed:?}"
    );
    assert!(all.iter().all(|it| repo.written(it).is_none()));
    let error = write_all(&repo, &manifest, &all).unwrap_err().to_string();
    assert_eq!(error.matches("can't write").count(), 2, "{error}");
    write_all(&repo, &manifest, &BTreeSet::new()).unwrap();
}
