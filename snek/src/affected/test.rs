use super::*;
use snek::Digest;
use std::process::Command;
use tempfile::TempDir;

/// A checkout where `low` is below `middle`, which `top` and `inner/deep` use. `alone` uses none of them, and `plain` isn't translated.
fn checkout() -> (TempDir, Repo) {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap();
    let snek = format!(
        "targets = [\"host\"]\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\nhosts = {{}}\n[upstream]\n",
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
    assert_eq!(affected(&repo, &["low"]), ["rattle/low"]);

    fs::write(repo.root.join("rattle/low/src/lib.rt"), "// new").unwrap();
    // `alone` is stale too, and uses nothing that was named.
    fs::write(repo.root.join("rattle/alone/src/lib.rt"), "// new").unwrap();
    assert_eq!(
        affected(&repo, &["low"]),
        ["rattle/low", "rattle/inner/deep", "rattle/top"]
    );
    assert_eq!(
        affected(&repo, &["middle"]),
        ["rattle/middle", "rattle/inner/deep", "rattle/top"]
    );
    // One that is named comes once, and nothing uses it.
    assert_eq!(
        affected(&repo, &["top", "deep", "top"]),
        ["rattle/top", "rattle/inner/deep"]
    );

    prove(&repo, "top");
    assert_eq!(
        affected(&repo, &["low"]),
        ["rattle/low", "rattle/inner/deep"]
    );
    prove(&repo, "inner/deep");
    assert_eq!(affected(&repo, &["low"]), ["rattle/low"]);
}

#[test]
fn files_of_two_proofs_are_stale() {
    let (_folder, repo) = checkout();
    fs::write(repo.root.join("rattle/top/mir/calls.txt"), "").unwrap();
    assert_eq!(affected(&repo, &["low"]), ["rattle/low", "rattle/top"]);
    fs::remove_dir_all(repo.root.join("rattle/top/mir")).unwrap();
    assert_eq!(affected(&repo, &["low"]), ["rattle/low", "rattle/top"]);
}

#[test]
fn a_crate_has_a_name_or_a_path() {
    let (_folder, repo) = checkout();
    let path = repo.root.join("rattle/inner/deep");
    let path = path.to_str().unwrap();
    assert_eq!(
        affected(&repo, &["inner/deep", path]),
        ["rattle/inner/deep"]
    );
    let manifest = repo.manifest().unwrap();
    for unknown in ["no_such", "/tmp"] {
        assert!(folders(&repo, &manifest, &[unknown.to_owned()]).is_err());
    }
}

/// Its MIR may be the same, but nothing can tell before the MIR that it is written from is there.
#[test]
fn what_snek_ffi_writes_comes_after_what_it_is_written_from() {
    let (_folder, repo) = checkout();
    let own = repo.root.join("rattle/top_c");
    fs::create_dir_all(&own).unwrap();
    let manifest = "generated = { from = \"lib\", lang = \"c\" }\ndeps = [\"alone\"]\n[c.exports]\n'top_c::f' = 'f'\n";
    fs::write(own.join("snek.toml"), manifest).unwrap();
    // `plain` has no MIR of its own, and `top` is no dependency.
    fs::create_dir_all(repo.root.join("lib")).unwrap();
    let library = "name = \"lib\"\n[[crates]]\ncrate = \"top\"\n[[crates]]\ncrate = \"plain\"\n";
    fs::write(repo.root.join("lib/library.toml"), library).unwrap();
    assert_eq!(affected(&repo, &["top"]), ["rattle/top", "rattle/top_c"]);
    assert_eq!(
        affected(&repo, &["alone"]),
        ["rattle/alone", "rattle/top_c"]
    );
    assert_eq!(affected(&repo, &["middle"]), ["rattle/middle"]);
    assert_eq!(affected(&repo, &["top_c"]), ["rattle/top_c"]);
}

#[test]
fn a_new_bundle_leaves_the_mir_and_a_new_commit_does_not() {
    let (_folder, repo) = checkout();
    let file = repo.root.join("snek.toml");
    let root = fs::read_to_string(&file).unwrap();
    let is_stale = |folder: &str| {
        let manifest = repo.manifest().unwrap();
        super::is_stale(&repo, &manifest, &mut repo.sources().unwrap(), folder).unwrap()
    };
    let hash = "a".repeat(64);
    let host = format!("{{ compiler = \"{hash}\", stdlib = \"{hash}\" }}");
    for host in
        ["x86_64-linux", "aarch64-linux", "aarch64-darwin"].map(|it| format!("{{ {it} = {host} }}"))
    {
        fs::write(
            &file,
            root.replace("hosts = {}", &format!("hosts = {host}")),
        )
        .unwrap();
        for folder in ["top", "inner/deep", "alone"] {
            assert!(!is_stale(folder), "{folder}: {host}");
        }
    }
    fs::write(&file, root.replace(&"0".repeat(40), &"1".repeat(40))).unwrap();
    for folder in ["top", "inner/deep", "alone"] {
        assert!(is_stale(folder), "{folder}");
    }
}
