use super::*;
use snek::explain::Was;
use std::os::unix::fs::symlink;
use tempfile::TempDir;

fn checkout() -> (TempDir, Repo, Store) {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap();
    for (path, text) in [
        ("src/lib.rt", "fn f() {}"),
        ("proofs/lib/f.antt", "module f"),
        ("README.md", "no part"),
        ("src/generated/lib.rs", "no part"),
    ] {
        let path = root.join("rattle/a").join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let store = Store::open(&root.join("cache"), std::time::SystemTime::now()).unwrap();
    (folder, Repo { root }, store)
}

#[test]
fn a_crate_is_its_four_folders() {
    let (_folder, repo, store) = checkout();
    let found = repo
        .read(&repo.root.join("rattle/a"), Reader::Run(&store))
        .unwrap();
    assert_eq!(found.folder, "rattle/a");
    let files: Vec<_> = found
        .files
        .iter()
        .map(|it| (it.0.as_str(), *it.1))
        .collect();
    assert_eq!(
        files,
        [
            ("proofs/lib/f.antt", Digest::of(b"module f")),
            ("src/lib.rt", Digest::of(b"fn f() {}"))
        ]
    );
    assert!(!found.is_foreign);
    let foreign = repo.root.join("rattle/a/src/foreign.rt");
    fs::write(foreign, "unsafe extern \"C\" {}").unwrap();
    let found = repo
        .read(&repo.root.join("rattle/a"), Reader::Run(&store))
        .unwrap();
    assert!(found.is_foreign);
    assert!(found.of_program.is_empty());
    fs::write(repo.root.join("rattle/a/src/main.rt"), "mod foreign;").unwrap();
    let found = repo
        .read(&repo.root.join("rattle/a"), Reader::Run(&store))
        .unwrap();
    let of_program: Vec<_> = found.of_program.iter().collect();
    assert_eq!(of_program, ["src/foreign.rt", "src/main.rt"]);
}

#[test]
fn a_look_reads_what_a_run_does_and_sees_each_edit() {
    let (_folder, repo, store) = checkout();
    let folder = repo.root.join("rattle/a");
    fs::write(folder.join("src/main.rt"), "extern \"C\" {}").unwrap();
    let look = || {
        let seen = repo.seen();
        let found = repo.read(&folder, Reader::Look(&seen)).unwrap();
        seen.save(|_| true).unwrap();
        found
    };
    let run = || repo.read(&folder, Reader::Run(&store)).unwrap();
    let proof = folder.join("proofs/lib/f.antt");
    crate::seen::test::settle(&proof);
    assert_eq!(look(), run());
    let noted = Digest::of(proof.as_os_str().as_encoded_bytes());
    let stamp = || Stamp::of(&fs::metadata(&proof).unwrap());
    assert!(repo.seen().get(noted, stamp()).is_some());
    assert_eq!(look(), run());
    // The same size, and the same time as before for whoever asks.
    for (path, text) in [
        (&proof, "module g"),
        (&folder.join("src/lib.rt"), "fn g() {}"),
    ] {
        let was = fs::metadata(path).unwrap();
        fs::write(path, text).unwrap();
        let file = File::options().write(true).open(path).unwrap();
        file.set_modified(was.modified().unwrap()).unwrap();
        assert_eq!(was.len(), text.len() as u64);
        let found = look();
        assert!(
            found
                .files
                .values()
                .any(|it| *it == Digest::of(text.as_bytes()))
        );
        assert_eq!(found, run());
    }
}

#[test]
fn a_link_is_refused() {
    for link in ["src/key.rt", "specs"] {
        let (_folder, repo, store) = checkout();
        let folder = repo.root.join("rattle/a");
        symlink("/etc/hostname", folder.join(link)).unwrap();
        let refused = repo.read(&folder, Reader::Run(&store)).unwrap_err();
        assert!(
            format!("{refused:#}").contains(&format!("{link} is no file or folder")),
            "{refused:#}"
        );
    }
}

#[test]
fn a_record_with_more_in_it_is_refused() {
    let (_folder, repo, _store) = checkout();
    let read = || repo.record("rattle/a", Target::Mir);
    assert!(read().unwrap().is_none());
    let record = Record {
        was: Was::Proven,
        only: Vec::new(),
        steps: Vec::new(),
    };
    repo.set_record("rattle/a", Target::Mir, &record).unwrap();
    assert_eq!(read().unwrap(), Some(record.clone()));
    assert!(repo.record("rattle/a", Target::Trial).unwrap().is_none());
    let path = repo.record_path("rattle/a", Target::Mir);
    for text in [
        "",
        "{}",
        "{\"was\":\"proven\",\"only\":null,\"steps\":[],\"now\":\"proven\"}",
    ] {
        fs::write(&path, text).unwrap();
        assert!(format!("{:#}", read().unwrap_err()).contains("delete it"));
    }
    // What older checkouts still have.
    for (only, expected) in [
        ("null", &[][..]),
        ("\"f\"", &["f"]),
        ("[\"f\",\"g\"]", &["f", "g"]),
    ] {
        let text = format!("{{\"was\":\"trial\",\"only\":{only},\"steps\":[]}}");
        fs::write(&path, text).unwrap();
        assert_eq!(read().unwrap().unwrap().only, expected);
    }
    // A copy with a planted bug leaves none.
    repo.set_record(".tmp/a", Target::Mir, &record).unwrap();
    assert!(repo.record(".tmp/a", Target::Mir).unwrap().is_none());
}

#[test]
fn a_file_replaces_a_link_and_follows_none() {
    let (_folder, repo, _store) = checkout();
    let (target, link) = (repo.root.join("target"), repo.root.join("link"));
    fs::write(&target, "ours").unwrap();
    symlink(&target, &link).unwrap();
    write(&link, b"new").unwrap();
    assert_eq!(
        (fs::read(&target).unwrap(), fs::read(&link).unwrap()),
        (b"ours".to_vec(), b"new".to_vec())
    );
    place(&link, |_| bail!("no")).unwrap_err();
    assert_eq!(fs::read(&link).unwrap(), b"new");
}

const ROOT: &str = r#"
targets = ["host"]
repository = "o/r"
upstream = {}
[rattle]
commit = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
compiler = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
stdlib = { release = "stdlib", sha256 = "ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa" }
"#;

/// A program and what it uses, in a repository of Git's.
fn program() -> (TempDir, Repo) {
    let (folder, repo, _store) = checkout();
    for (path, text) in [
        ("snek.toml", ROOT),
        ("rattle/a/snek.toml", ""),
        // What only its own program has, which `p` isn't made of.
        ("rattle/a/src/main.rt", "mod cases;"),
        ("rattle/a/src/cases.rt", ""),
        ("rattle/a/cases.py", ""),
        ("rattle/a/moq.txt", ""),
        ("rattle/p/inner/snek.toml", "deps = [\"a\"]"),
        ("rattle/p/inner/src/lib.rt", ""),
        (
            "rattle/p/snek.toml",
            "deps = [\"a\"]\n[rs]\nexports = [\"p::f\"]",
        ),
        ("rattle/p/src/main.rt", "fn main() {}"),
        ("rattle/p/mir/cases.txt", "00"),
        // The package of its Rust.
        ("rattle/p/Cargo.toml", ""),
        ("rattle/p/build.rs", ""),
        ("rattle/p/src/generated/lib.rs", ""),
        // What `cargo package` leaves, whose name no crate can have.
        ("rattle/a/target/package/a-0.1.0/snek.toml", ""),
        ("rattle/other/snek.toml", ""),
        ("rattle/other/src/lib.rt", ""),
        ("rattle/cases.py", ""),
        ("rattle/print.sh", ""),
        ("rattle/steps.py", ""),
        ("rattle/mirtext/src/main.rt", ""),
        ("rattle/README.md", ""),
    ] {
        let path = repo.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    output(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo.root),
    )
    .unwrap();
    (folder, repo)
}

fn sources_of_p(repo: &Repo) -> String {
    let manifest = repo.manifest().unwrap();
    repo.sources().unwrap().of(&manifest, "p").unwrap()
}

#[test]
fn the_sources_are_all_that_the_mir_comes_from() {
    let (_folder, repo) = program();
    let names = |text: &str| -> Vec<String> {
        let names = text.lines().map(|it| it.split_once("  ").unwrap().1);
        names.map(str::to_owned).collect()
    };
    let before = sources_of_p(&repo);
    let common = [
        "rattle/mirtext/src/main.rt",
        "rattle/p/src/main.rt",
        "rattle/print.sh",
        "rattle/steps.py",
    ];
    let mut expected = vec![
        "snek.toml",
        "rattle/a/proofs/lib/f.antt",
        "rattle/a/src/lib.rt",
        "rattle/cases.py",
    ];
    expected.extend(common);
    assert_eq!(names(&before), expected);

    fs::write(repo.root.join("rattle/p/cases.py"), "").unwrap();
    let own = names(&sources_of_p(&repo));
    assert!(
        own.contains(&"rattle/p/cases.py".to_owned())
            && !own.contains(&"rattle/cases.py".to_owned())
    );
    fs::remove_file(repo.root.join("rattle/p/cases.py")).unwrap();

    // What the MIR and the answers depend on, and what they don't.
    for (file, text, is_same) in [
        ("rattle/a/proofs/lib/f.antt", "module g", false),
        (
            "rattle/p/snek.toml",
            "deps = [\"a\"]\n[rs]\nexports = [\"p::g\"]",
            false,
        ),
        (
            "rattle/p/snek.toml",
            "deps = [\"a\", \"other\"]\n[rs]\nexports = [\"p::f\"]",
            false,
        ),
        (
            "rattle/p/snek.toml",
            "deps = [\"a\"]\n[rs]\nexports = [\"p::f\"]\ntargets = [\"host\", \"asan\"]",
            true,
        ),
        ("rattle/other/src/lib.rt", "fn g() {}", true),
        ("rattle/p/inner/src/lib.rt", "fn g() {}", true),
        ("snek.toml", &ROOT.replace("3237c149", "4237c149"), false),
        ("snek.toml", &ROOT.replace("o/r", "o/s"), true),
    ] {
        let path = repo.root.join(file);
        let old = fs::read(&path).unwrap();
        fs::write(&path, text).unwrap();
        assert_eq!(sources_of_p(&repo) == before, is_same, "{file}: {text}");
        fs::write(&path, old).unwrap();
    }
}

#[test]
fn a_crate_without_a_manifest_is_noticed() {
    let (_folder, repo) = program();
    fs::create_dir_all(repo.root.join("rattle/new/proofs")).unwrap();
    let refused = repo.manifest().unwrap_err().to_string();
    assert_eq!(refused, "rattle/new has proofs and no snek.toml");
    fs::write(repo.root.join("rattle/new/snek.toml"), "dep = []").unwrap();
    let refused = repo.manifest().unwrap_err().to_string();
    assert!(
        refused.contains("rattle/new/snek.toml") && refused.contains("unknown field `dep`"),
        "{refused}"
    );
}

#[test]
fn a_crate_can_be_named_as_a_part() {
    let folder = tempfile::tempdir().unwrap();
    for (file, text) in [
        ("group/lemmas/snek.toml", ""),
        ("group/lemmas/specs/Lib.antt", ""),
        ("group/lemmas/lemmas/Lib.antt", ""),
    ] {
        write(&folder.path().join(file), text.as_bytes()).unwrap();
    }
    let mut found = Vec::new();
    find(folder.path(), "", &mut found).unwrap();
    let names: Vec<_> = found.iter().map(|it| it.0.as_str()).collect();
    assert_eq!(names, ["group/lemmas"]);
}

#[test]
fn the_shell_gets_the_pins() {
    let root: Root = toml::from_str(ROOT).unwrap();
    let pins = Repo::pins(&root, Path::new("/home/it's/$HOME")).unwrap();
    let script = format!("{}echo \"$RATTLE_CACHE\"; echo \"$STDLIB\"", pins.shell);
    let said = output(Command::new("bash").args(["-euc", &script])).unwrap();
    let cache = format!("/home/it's/$HOME/rattle2/{}", root.rattle.commit);
    assert_eq!(pins.checkout, Path::new(&cache).join("src"));
    assert_eq!(said, format!("{cache}\n{}\n", pins.stdlib.display()));
}

/// What each `[oracle]` names is here, and `parity/kongest` gets the pinned commit with Cargo.
#[test]
fn every_oracle_has_its_harness_and_answers() {
    let repo = Repo::find().unwrap();
    let manifest = repo.manifest().unwrap();
    let mut found = 0;
    for name in manifest.crates() {
        let Some(oracle) = manifest.oracle(name) else {
            continue;
        };
        if let Some(harness) = &oracle.harness {
            let folder = repo.root.join(harness);
            assert!(
                folder.join("Cargo.toml").exists() || folder.join("run.sh").exists(),
                "rattle/{name}/snek.toml has the harness {harness}, which has nothing to run"
            );
            found += 1;
        }
        if let Some(answers) = &oracle.answers {
            let path = repo.root.join("rattle").join(name).join(answers);
            assert!(path.exists(), "{} is missing", path.display());
        }
    }
    assert!(found > 0, "no crate has a harness");
    let kongest = fs::read_to_string(repo.root.join("parity/kongest/Cargo.toml")).unwrap();
    let commit = manifest.root().pin("moq.kongest").unwrap();
    assert!(
        kongest.contains(&format!("rev = \"{commit}\"")),
        "parity/kongest/Cargo.toml has another commit than `kongest` in the root's snek.toml"
    );
}

/// What a crate below can use decides how it is proved, also if the program had both already.
#[test]
fn a_new_use_below_a_program_makes_its_mir_stale() {
    let (_folder, repo) = program();
    let write = |file: &str, text: &str| fs::write(repo.root.join(file), text).unwrap();
    write(
        "rattle/p/snek.toml",
        "deps = [\"other\", \"a\"]\n[rs]\nexports = [\"p::f\"]",
    );
    let before = sources_of_p(&repo);
    write("rattle/a/snek.toml", "deps = [\"other\"]");
    assert_ne!(sources_of_p(&repo), before);
}

#[test]
fn a_source_that_is_gone_is_never_skipped() {
    let (_folder, repo) = program();
    let manifest = repo.manifest().unwrap();
    let git =
        |words: &[&str]| output(Command::new("git").args(words).current_dir(&repo.root)).unwrap();
    // The first is read for what the library names, and both for their hashes.
    for path in ["rattle/a/src/gone.rt", "rattle/p/gone.txt"] {
        let path = &repo.root.join(path);
        let before = sources_of_p(&repo);
        fs::write(path, "").unwrap();
        git(&["add", "rattle"]);
        // Gone while `snek` runs, so what it says would be of no one state.
        let mut sources = repo.sources().unwrap();
        fs::remove_file(path).unwrap();
        let error = sources.of(&manifest, "p").unwrap_err().to_string();
        assert!(error.starts_with("can't read rattle/"), "{error}");
        // Gone before, though Git still knows it.
        assert_eq!(sources_of_p(&repo), before);
    }
}

#[test]
fn the_sources_of_foreign_code_are_all_that_git_would_have() {
    let (folder, repo) = program();
    let store = Store::open(&folder.path().join("foreign"), std::time::SystemTime::now()).unwrap();
    for (path, text) in [
        ("rattle/p/image.sh", "script"),
        ("rattle/p/p.axioms", "axiom"),
        ("native/a.c", "a"),
        ("native/target/b.o", "b"),
        (".gitignore", "target"),
    ] {
        let path = repo.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let read = |sources: &[&str]| {
        let declared = manifest::Foreign {
            image: "rattle/p/image.sh".to_owned(),
            sources: sources.iter().map(|it| (*it).to_owned()).collect(),
            axioms: "p.axioms".to_owned(),
            stack: 1,
        };
        repo.foreign("p", &declared, &store, Reader::Run(&store))
    };
    let names = |it: &(Foreign, Vec<String>)| it.0.sources.keys().cloned().collect::<Vec<_>>();
    let before = read(&["native"]).unwrap();
    // The script is one of them, and what a build left isn't.
    assert_eq!(names(&before), ["native/a.c", "rattle/p/image.sh"]);
    for (path, text) in [
        ("native/a.c", "another"),
        ("native/new.c", "new"),
        ("rattle/p/image.sh", "another"),
        ("rattle/p/p.axioms", "another"),
    ] {
        let path = repo.root.join(path);
        let old = fs::read(&path).ok();
        fs::write(&path, text).unwrap();
        assert_ne!(read(&["native"]).unwrap(), before, "{}", path.display());
        match old {
            Some(old) => fs::write(&path, old).unwrap(),
            None => fs::remove_file(&path).unwrap(),
        }
    }
    assert_eq!(read(&["native"]).unwrap(), before);

    assert!(before.1.is_empty());

    // What isn't there is named, and the rest is the same.
    assert_eq!(
        read(&["native", "nativ"]).unwrap(),
        (before.0.clone(), vec!["nativ".to_owned()])
    );
    // One that Git still knows can be gone.
    let git =
        |words: &[&str]| output(Command::new("git").args(words).current_dir(&repo.root)).unwrap();
    fs::write(repo.root.join("native/b.c"), "b").unwrap();
    git(&["add", "native"]);
    fs::remove_file(repo.root.join("native/b.c")).unwrap();
    assert_eq!(read(&["native"]).unwrap(), before);
    symlink("/etc/passwd", repo.root.join("native/link")).unwrap();
    let refused = read(&["native"]).unwrap_err().to_string();
    assert!(
        refused.ends_with("native/link is no file or folder"),
        "{refused}"
    );
    fs::remove_file(repo.root.join("native/link")).unwrap();
    for path in ["rattle/p/image.sh", "rattle/p/p.axioms"] {
        fs::remove_file(repo.root.join(path)).unwrap();
    }
    let (left, missing) = read(&["native"]).unwrap();
    assert_eq!(missing, ["rattle/p/image.sh", "rattle/p/p.axioms"]);
    assert_eq!((left.sources.len(), left.axioms.1), (1, None));
}
