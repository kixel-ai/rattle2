use super::{check_new_sources, find, local_chain};
use std::collections::BTreeSet;
use std::path::Path;

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repository with crates that share a name with a package that isn't theirs, and one whose file nobody may read.
fn repository() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let rs = "[rs]\nexports = []\n";
    for (path, text) in [
        ("snek.toml", "crates = [\"rattle/*\"]\n"),
        ("rattle/plain/snek.toml", rs),
        ("rattle/outer/snek.toml", ""),
        (
            "rattle/outer/inner/snek.toml",
            "[rs]\npackage = \"outer\"\nexports = []\n",
        ),
        ("rattle/unrelated/snek.toml", "not TOML"),
    ] {
        write(root.path(), path, text);
    }
    root
}

fn found(package: &str, metadata: &str) -> Result<String, String> {
    let root = repository();
    let cargo = format!("[package]\nname = \"{package}\"\n{metadata}");
    write(
        root.path(),
        &format!("generated/{package}/Cargo.toml"),
        &cargo,
    );
    let folder = find(&root.path().join("generated").join(package), package)?;
    let folder = folder.strip_prefix(root.path()).unwrap();
    Ok(folder.to_str().unwrap().to_owned())
}

#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn a_package_has_the_crate_of_its_name_or_the_one_it_names() {
    assert_eq!(found("plain", "").unwrap(), "rattle/plain");
    let inner = "[package.metadata]\nrattle = \"outer/inner\"\n";
    assert_eq!(found("outer", inner).unwrap(), "rattle/outer/inner");
}

/// As in another repository, whose crates have both files in one folder.
#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn a_package_may_be_beside_its_crate() {
    let root = repository();
    let folder = root.path().join("rattle/plain");
    write(&folder, "Cargo.toml", "[package]\nname = \"plain\"\n");
    assert_eq!(find(&folder, "plain").unwrap(), folder);
}

#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn a_hyphenated_package_may_be_beside_its_crate() {
    let root = repository();
    let folder = root.path().join("rattle/foo-bar");
    write(&folder, "snek.toml", "[rs]\nexports = []\n");
    write(&folder, "Cargo.toml", "[package]\nname = \"foo-bar\"\n");
    assert_eq!(find(&folder, "foo-bar").unwrap(), folder);
}

#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn a_crate_of_another_package_is_refused() {
    for (package, metadata, why) in [
        ("outer", "", "has no [rs]"),
        ("absent", "", "no crate named `absent`"),
        (
            "other",
            "[package.metadata]\nrattle = \"plain\"\n",
            "is for another package",
        ),
    ] {
        let error = found(package, metadata).unwrap_err();
        assert!(error.contains(why), "{error}");
        assert!(error.contains("package.metadata.rattle"), "{error}");
    }
}

/// The freshness check looks below the configured crate root and refuses the old key.
#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn a_chain_is_below_the_folder_that_the_root_names() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    write(root, "snek.toml", "crates = [\"proofs/rt/*\"]\n");
    write(root, "proofs/rt/leaf/snek.toml", "");
    write(root, "proofs/rt/top/snek.toml", "deps = [\"leaf\"]\n");
    let top = root.join("proofs/rt/top");
    let chain = local_chain(&top, root).unwrap();
    assert_eq!(chain, [root.join("proofs/rt/leaf"), top.clone()]);

    write(root, "snek.toml", "crates_dir = \"proofs/rt\"\n");
    let error = local_chain(&top, root).unwrap_err();
    assert!(error.contains("unknown field `crates_dir`"), "{error}");
}

#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn cycles_are_errors_but_a_shared_dependency_is_visited_once() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    write(root, "snek.toml", "crates = [\"rattle/*\"]\n");
    write(root, "rattle/top/snek.toml", "deps = [\"mid\", \"leaf\"]\n");
    write(root, "rattle/mid/snek.toml", "deps = [\"leaf\"]\n");
    let top = root.join("rattle/top");
    write(root, "rattle/leaf/snek.toml", "");
    assert_eq!(
        local_chain(&top, root).unwrap(),
        [
            root.join("rattle/leaf"),
            root.join("rattle/mid"),
            top.clone()
        ]
    );
    write(root, "rattle/leaf/snek.toml", "deps = [\"mid\"]\n");
    let error = local_chain(&top, root).unwrap_err();
    assert!(error.contains("dependency cycle through `mid`"), "{error}");
}

#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn an_unlisted_source_must_match_its_folder() {
    let root = tempfile::tempdir().unwrap();
    for part in ["src", "specs", "lemmas", "proofs"] {
        let dir = root.path().join(part);
        let check = || check_new_sources(&dir, part, &[], &BTreeSet::new());
        let (source, other) = if part == "src" {
            ("lib.rt", "Lib.antt")
        } else {
            ("Lib.antt", "lib.rt")
        };
        for text in ["first", "second"] {
            for path in [
                other,
                "fuzz/captures/capture.bin",
                "safe/test/comb.txt",
                "generated/lib.rs",
            ] {
                write(&dir, path, text);
            }
            check().unwrap();
        }
        write(&dir, &format!("nested/{source}"), "");
        let error = check().unwrap_err();
        assert!(
            error.contains(source) && error.contains("unlisted source"),
            "{error}"
        );
    }
}

/// The ledger lacks what only `snek prove --tests` reads, and any other source that it lacks is stale.
#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn only_unlisted_test_proofs_are_fresh() {
    let root = tempfile::tempdir().unwrap();
    // Only the path in the crate's folder counts.
    let proofs = root.path().join("ForTests/proofs");
    let check = || check_new_sources(&proofs, "proofs", &[], &BTreeSet::new());
    write(&proofs, "ForTests.antt", "");
    write(&proofs, "ForTests/Helper.antt", "");
    write(&proofs, "Impls/ForTests.antt", "");
    check().unwrap();
    write(&proofs, "ForTestsExtra.antt", "");
    let error = check().unwrap_err();
    assert!(error.contains("ForTestsExtra.antt"), "{error}");
}

fn overlapping_roots() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        "snek.toml",
        "crates = ['rattle/foo*foo', 'other/foo']",
    );
    write(root.path(), "rattle/foo/snek.toml", "model-only = true");
    write(root.path(), "rattle/foofoo/snek.toml", "model-only = true");
    write(root.path(), "other/foo/snek.toml", "[rs]\nexports = []");
    root
}

#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn cargo_ignores_overlapping_glob_ends() {
    let root = overlapping_roots();
    let package = root.path().join("generated/foo");
    write(&package, "Cargo.toml", "[package]\nname = 'foo'");
    assert_eq!(
        find(&package, "foo").unwrap(),
        root.path().join("other/foo")
    );
}

#[test]
#[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
fn library_and_models_ignore_overlapping_glob_ends() {
    use rattle_lower::library::config;
    let root = overlapping_roots();
    let path = root.path();
    assert_eq!(config::named(path, "foo").unwrap(), path.join("other/foo"));
    assert_eq!(config::model_only_in(path).unwrap(), ["foofoo"]);
}
