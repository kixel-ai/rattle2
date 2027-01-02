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

fn stale(repo: &Repo) -> Vec<String> {
    let found = stale_programs(repo, &repo.manifest().unwrap()).unwrap();
    for (name, folder) in &found {
        assert_eq!(repo.manifest().unwrap().kept_in(folder), Some(&**name));
    }
    found.into_iter().map(|it| it.1).collect()
}

/// What Git leaves of a file that both sides of a merge changed.
fn conflict(ours: &str, theirs: &str) -> String {
    format!("<<<<<<< HEAD\n{ours}=======\n{theirs}>>>>>>> origin/main\n")
}

#[test]
fn only_the_stale_programs_are_found_without_a_name() {
    let (_folder, repo) = checkout();
    assert!(stale(&repo).is_empty());
    fs::write(repo.root.join("rattle/low/src/lib.rt"), "// new").unwrap();
    // `low`, `middle` and `plain` keep no MIR, and `alone` uses none of them.
    assert_eq!(stale(&repo), ["rattle/inner/deep", "rattle/top"]);
    prove(&repo, "top");
    assert_eq!(stale(&repo), ["rattle/inner/deep"]);
    prove(&repo, "inner/deep");
    assert!(stale(&repo).is_empty());
    // A new program has none yet.
    fs::remove_dir_all(repo.root.join("rattle/alone/mir")).unwrap();
    assert_eq!(stale(&repo), ["rattle/alone"]);
}

#[test]
fn a_missing_or_conflicted_file_makes_its_program_stale() {
    let (_folder, repo) = checkout();
    let mir = repo.root.join("rattle/top/mir");
    let hashes = fs::read_to_string(mir.join(mir::HASH_FILE)).unwrap();
    let other = hashes.replacen(
        &Digest::of(b"mir").to_string(),
        &Digest::of(b"other").to_string(),
        1,
    );
    assert_ne!(hashes, other);
    for file in [repo::SOURCES_FILE, mir::HASH_FILE] {
        let path = mir.join(file);
        let was = fs::read_to_string(&path).unwrap();
        let theirs = if file == mir::HASH_FILE { &other } else { "" };
        for now in [
            conflict(&was, theirs),
            conflict(theirs, &was),
            // Someone took out all but one marker.
            format!("{was}>>>>>>> origin/main\n"),
            format!("<<<<<<< HEAD\n{was}"),
            String::new(),
        ] {
            fs::write(&path, &now).unwrap();
            assert_eq!(stale(&repo), ["rattle/top"], "{file}: {now}");
        }
        fs::remove_file(&path).unwrap();
        assert_eq!(stale(&repo), ["rattle/top"], "no {file}");
        fs::write(&path, was).unwrap();
        assert!(stale(&repo).is_empty(), "{file}");
    }
    // The hash of the package alone may be that of another proof, which only the package could show. All else shows here.
    for file in [crate::cases::FILE, "calls.txt"] {
        fs::write(mir.join(file), conflict("f 00 1\n", "f 00 2\n")).unwrap();
        assert_eq!(stale(&repo), ["rattle/top"], "{file}");
        fs::remove_file(mir.join(file)).unwrap();
    }
    assert!(stale(&repo).is_empty());
    let lines = lines::path(&repo, "rattle/top");
    fs::write(&lines, conflict("a\n", "b\n")).unwrap();
    assert_eq!(stale(&repo), ["rattle/top"]);
}

/// All hashes agree after `--bootstrap-cases`, but no other run would take that program.
#[test]
fn a_program_without_all_its_cases_is_stale() {
    let (_folder, repo) = checkout();
    let text = "[rs]\nexports = [\"alone::f\"]\ninterpreted = [\"alone::f\"]";
    fs::write(repo.root.join("rattle/alone/snek.toml"), text).unwrap();
    let cases = repo.root.join("rattle/alone/mir").join(crate::cases::FILE);
    for (text, is_stale) in [
        ("", true),
        ("f 00 1\n", true),
        ("f 00 1 miri\n", false),
        ("f 00 1\nf 01 1 miri\n", false),
    ] {
        fs::write(&cases, text).unwrap();
        // It hashes what is there, as a bootstrap does.
        let manifest = repo.manifest().unwrap();
        let own = repo
            .sources()
            .unwrap()
            .of(&manifest, "rattle/alone")
            .unwrap();
        fs::write(cases.with_file_name(repo::SOURCES_FILE), &own).unwrap();
        let beside = [
            (crate::cases::FILE, text.as_bytes()),
            (repo::SOURCES_FILE, own.as_bytes()),
        ];
        let beside = beside.map(|(name, it)| (name.to_owned(), Digest::of(it)));
        let hashes = mir::hash_file(Digest::of(b"mir"), &beside.into());
        fs::write(cases.with_file_name(mir::HASH_FILE), hashes).unwrap();
        mir::committed(&repo.root.join("rattle/alone")).unwrap();
        let expected: &[&str] = if is_stale { &["rattle/alone"] } else { &[] };
        assert_eq!(stale(&repo), expected, "{text}");
    }
}

/// Without the MIR that it is written from, nobody can tell, and that is an error, not an answer.
#[test]
fn what_snek_ffi_writes_is_stale_with_what_it_is_written_from_or_unknown() {
    let (_folder, repo) = checkout();
    let own = repo.root.join("rattle/top_c");
    fs::create_dir_all(&own).unwrap();
    let text = "generated = { from = \"top\", lang = \"c\" }\ndeps = [\"alone\"]\n[c.exports]\n'top_c::f' = 'f'\n";
    fs::write(own.join("snek.toml"), text).unwrap();
    let manifest = repo.manifest().unwrap();
    let error = stale_programs(&repo, &manifest).unwrap_err().to_string();
    assert!(
        error.contains("the MIR of top_c is stale") && error.contains("`snek fetch top`"),
        "{error}"
    );
    // That another program is stale makes it no better.
    fs::write(repo.root.join("rattle/alone/src/lib.rt"), "// new").unwrap();
    assert!(stale_programs(&repo, &manifest).is_err());
    // Its own MIR is about to change, so this one's is too. Nothing has to write it first.
    fs::write(repo.root.join("rattle/top/src/lib.rt"), "// new").unwrap();
    assert_eq!(stale(&repo), ["rattle/alone", "rattle/top", "rattle/top_c"]);
    assert!(repo.written("rattle/top_c").is_none());
}

/// As `.gitattributes` has it here, Git takes the whole file of one side, without a marker.
#[test]
fn cases_that_git_has_in_conflict_make_their_program_stale() {
    let (_folder, repo) = checkout();
    let git = |words: &[&str]| {
        let named = [
            "user.name=a",
            "user.email=a@example.com",
            "commit.gpgSign=false",
        ];
        let named = named.iter().flat_map(|it| ["-c", it]);
        let mut git = Command::new("git");
        git.args(named).args(["-c", "core.hooksPath=/dev/null"]);
        let done = git.args(words).current_dir(&repo.root).output().unwrap();
        done.status.success()
    };
    let cases = repo.root.join("rattle/top/mir").join(crate::cases::FILE);
    // All that a proof with these cases would write.
    let write = |text: &str| {
        fs::write(&cases, text).unwrap();
        let sources = fs::read(cases.with_file_name(repo::SOURCES_FILE)).unwrap();
        let beside = [
            (crate::cases::FILE, text.as_bytes()),
            (repo::SOURCES_FILE, &sources),
        ];
        let beside = beside.map(|(name, it)| (name.to_owned(), Digest::of(it)));
        let hashes = mir::hash_file(Digest::of(b"mir"), &beside.into());
        fs::write(cases.with_file_name(mir::HASH_FILE), hashes).unwrap();
    };
    fs::write(repo.root.join(".gitattributes"), "rattle/** -text -merge\n").unwrap();
    write("f 00 1\n");
    assert!(git(&["add", "."]) && git(&["commit", "-qm", "base"]));
    assert!(git(&["checkout", "-qb", "theirs"]));
    write("f 00 1\nf 02 1\n");
    assert!(git(&["commit", "-qam", "theirs"]) && git(&["checkout", "-q", "-"]));
    write("f 00 1\nf 01 1\n");
    assert!(git(&["commit", "-qam", "ours"]));
    assert!(stale(&repo).is_empty());

    assert!(!git(&["merge", "-q", "theirs"]), "no conflict");
    assert_eq!(fs::read_to_string(&cases).unwrap(), "f 00 1\nf 01 1\n");
    let manifest = repo.manifest().unwrap();
    assert!(mir::committed(&repo.folder("rattle/top")).is_ok());
    assert_eq!(stale(&repo), ["rattle/top"]);
    assert_eq!(affected(&repo, &["low"]), ["rattle/low", "rattle/top"]);
    let conflicted = |folders: &[&str]| repo.conflicted_cases(folders.iter().copied()).unwrap();
    let kept: Vec<_> = manifest.kept().map(|it| it.1).collect();
    assert_eq!(Vec::from_iter(conflicted(&kept)), ["rattle/top"]);
    assert!(conflicted(&["rattle/alone"]).is_empty() && conflicted(&[]).is_empty());

    write("f 00 1\nf 01 1\nf 02 1\n");
    assert_eq!(stale(&repo), ["rattle/top"]);
    // Whoever chose says so to Git. The rest can stay in conflict, as what it says is right.
    assert!(git(&["add", "rattle/top/mir/cases.txt"]));
    assert!(stale(&repo).is_empty());
}
