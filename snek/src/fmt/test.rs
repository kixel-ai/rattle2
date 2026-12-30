use super::*;
use tempfile::TempDir;

#[test]
fn the_files_of_rustfmt_are_those_of_treefmt() {
    let nix = include_str!("../../../nix/fmt.nix");
    let found: Vec<_> = nix
        .lines()
        .filter_map(|it| it.trim().strip_prefix('"')?.strip_suffix('"'))
        .filter(|it| it.ends_with(".rt"))
        .collect();
    assert_eq!(found, SHARED);
}

#[test]
fn a_module_has_the_name_that_proofs_import() {
    for (path, wanted) in [
        ("specs/Lib.antt", Some("a/specs.antt")),
        ("specs/Lemmas.antt", Some("a/specs/Lemmas.antt")),
        ("lemmas/Keys/Of.antt", Some("a/specs/Lemmas/Keys/Of.antt")),
        ("proofs/Lib.antt", Some("a/crate/proofs.antt")),
        (
            "proofs/Invariants.antt",
            Some("a/crate/proofs/Invariants.antt"),
        ),
        ("tests/Lib.antt", None),
        ("specsy/Lib.antt", None),
    ] {
        assert_eq!(module("a", path).as_deref(), wanted, "{path}");
    }
}

#[test]
fn a_refusal_is_of_the_file_that_it_names() {
    let names = ["./a.rt", "./a.rt.rt", "src/b.antt"].map(str::to_owned);
    let batch: Vec<_> = names.iter().map(|it| (it, it)).collect();
    let said = "error: ./a.rt.rt: line 1: no\nsrc/b.antt: not formatted: bad\n  more\n./a.rt:3:5: Parse: odd\n";
    let found = refusals(said, &batch);
    assert_eq!(found.len(), 3);
    assert_eq!(found["./a.rt"], "3:5: Parse: odd");
    assert_eq!(found["./a.rt.rt"], "line 1: no");
    assert_eq!(found["src/b.antt"], "bad\n  more");
}

#[test]
fn a_file_that_someone_else_changed_stays() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("a.rt");
    fs::write(&path, "theirs").unwrap();
    assert!(replace(&path, b"old", b"new").is_err());
    assert_eq!(fs::read(&path).unwrap(), b"theirs");
    replace(&path, b"theirs", b"new").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"new");
}
