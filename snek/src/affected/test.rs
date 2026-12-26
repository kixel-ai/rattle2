use super::*;
use snek::Digest;
use std::process::Command;
use tempfile::TempDir;

/// A checkout where `low` is below `middle`, which `top` and `inner/deep` use. `alone` uses none of them, and `plain` isn't translated.
fn checkout() -> (TempDir, Repo) {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap();
    let zeros = "0".repeat(64);
    let snek = format!(
        "targets = [\"host\"]\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\ncompiler = \"{zeros}\"\n\
         [rattle.stdlib]\nrelease = \"r\"\nsha256 = \"{zeros}\"\n[upstream]\n",
        "0".repeat(40)
    );
    fs::create_dir(root.join("rattle")).unwrap();
    fs::write(root.join("snek.toml"), snek).unwrap();
    for (name, manifest) in [
        ("low", ""),
        ("middle", "deps = [\"low\"]"),
        ("top", "deps = [\"middle\"]\n[rs]\nexports = [\"top::f\"]"),
        (
            "inner/deep",
            "deps = [\"middle\"]\n[rs]\nexports = [\"deep::f\"]",
        ),
        ("alone", "[rs]\nexports = [\"alone::f\"]"),
        ("plain", "deps = [\"low\"]"),
    ] {
        let folder = root.join("rattle").join(name);
        fs::create_dir_all(folder.join("src")).unwrap();
        fs::write(folder.join("snek.toml"), manifest).unwrap();
        fs::write(folder.join("src/lib.rt"), "").unwrap();
    }
    let git = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root)
        .status();
    assert!(git.unwrap().success());
    let repo = Repo::at(root).unwrap();
    for name in ["top", "inner/deep", "alone"] {
        prove(&repo, name);
    }
    (folder, repo)
}

/// Writes what a proof of these sources would, without one.
fn prove(repo: &Repo, folder: &str) {
    let manifest = repo.manifest().unwrap();
    let sources = repo.sources().unwrap().of(&manifest, folder).unwrap();
    let place = repo.root.join("rattle").join(folder).join("mir");
    fs::create_dir_all(&place).unwrap();
    fs::write(place.join(repo::SOURCES_FILE), &sources).unwrap();
    let beside = [(
        repo::SOURCES_FILE.to_owned(),
        Digest::of(sources.as_bytes()),
    )];
    let hashes = mir::hash_file(Digest::of(b"mir"), &beside.into());
    fs::write(place.join(mir::HASH_FILE), hashes).unwrap();
}

fn affected(repo: &Repo, words: &[&str]) -> Vec<String> {
    let words: Vec<_> = words.iter().map(|it| (*it).to_owned()).collect();
    folders(repo, &repo.manifest().unwrap(), &words).unwrap()
}

#[test]
fn an_edit_brings_each_stale_program_above_it() {
    let (_folder, repo) = checkout();
    assert_eq!(affected(&repo, &["low"]), ["low"]);

    fs::write(repo.root.join("rattle/low/src/lib.rt"), "// new").unwrap();
    // `alone` is stale too, and uses nothing that was named.
    fs::write(repo.root.join("rattle/alone/src/lib.rt"), "// new").unwrap();
    assert_eq!(affected(&repo, &["low"]), ["low", "inner/deep", "top"]);
    assert_eq!(
        affected(&repo, &["middle"]),
        ["middle", "inner/deep", "top"]
    );
    // One that is named comes once, and nothing uses it.
    assert_eq!(
        affected(&repo, &["top", "deep", "top"]),
        ["top", "inner/deep"]
    );

    prove(&repo, "top");
    assert_eq!(affected(&repo, &["low"]), ["low", "inner/deep"]);
    prove(&repo, "inner/deep");
    assert_eq!(affected(&repo, &["low"]), ["low"]);
}

#[test]
fn files_of_two_proofs_are_stale() {
    let (_folder, repo) = checkout();
    fs::write(repo.root.join("rattle/top/mir/calls.txt"), "").unwrap();
    assert_eq!(affected(&repo, &["low"]), ["low", "top"]);
    fs::remove_dir_all(repo.root.join("rattle/top/mir")).unwrap();
    assert_eq!(affected(&repo, &["low"]), ["low", "top"]);
}

#[test]
fn a_crate_has_a_name_or_a_path() {
    let (_folder, repo) = checkout();
    let path = repo.root.join("rattle/inner/deep");
    let path = path.to_str().unwrap();
    assert_eq!(affected(&repo, &["inner/deep", path]), ["inner/deep"]);
    let manifest = repo.manifest().unwrap();
    for unknown in ["no_such", "/tmp"] {
        assert!(folders(&repo, &manifest, &[unknown.to_owned()]).is_err());
    }
}
