use super::*;
use snek::explain::Was;
#[cfg(unix)]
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
        ("src/generated/snek.toml", "no part"),
        ("src/generated/manifest.sha256", "no part"),
    ] {
        let path = root.join("rattle/a").join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let store = Store::open(&root.join("cache"), std::time::SystemTime::now()).unwrap();
    (folder, Repo::at(root).unwrap(), store)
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

#[cfg(unix)]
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

#[cfg(unix)]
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

#[cfg(unix)]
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
crates = ["rattle/*"]
upstream = {}
[rattle]
commit = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
[rattle.hosts.x86_64-linux]
compiler = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
stdlib = "ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa"
[rattle.hosts.aarch64-linux]
compiler = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
stdlib = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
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
        ("rattle/p/stand-ins.axioms", ""),
        ("rattle/p/mir/cases.txt", "00"),
        // The package of its Rust.
        ("rattle/p/Cargo.toml", ""),
        ("rattle/p/build.rs", ""),
        ("rattle/p/src/generated/lib.rs", ""),
        ("rattle/p/src/generated/snek.toml", ""),
        ("rattle/p/src/generated/manifest.sha256", ""),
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
    // Nothing of `p` runs in the interpreter.
    let programs = bundle::ours("mirtext").into_iter();
    let mut expected: Vec<_> = programs.map(|it| it.0).collect();
    expected.extend([
        "rattle/a/proofs/lib/f.antt",
        "rattle/a/src/lib.rt",
        "rattle/p/src/main.rt",
        "rattle/p/stand-ins.axioms",
    ]);
    expected.sort_unstable();
    expected.insert(0, "snek.toml");
    expected.insert(1, "SNEK_PRINT_DIGEST");
    assert_eq!(names(&before), expected);
    // The programs are those of `snek`, whatever the repository has in their place.
    assert!(!before.contains("rattle/print.sh"));

    let (rest, hosts) = ROOT.split_once("[rattle.hosts.x86_64-linux]").unwrap();
    let (intel, arm) = hosts.split_once("[rattle.hosts.aarch64-linux]").unwrap();
    let reordered =
        format!("{rest}[rattle.hosts.aarch64-linux]{arm}[rattle.hosts.x86_64-linux]{intel}");
    let (compiler, stdlib) = ("c".repeat(64), "d".repeat(64));
    let darwin = format!(
        "{ROOT}[rattle.hosts.aarch64-darwin]\ncompiler = \"{compiler}\"\nstdlib = \"{stdlib}\"\n"
    );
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
        (
            "rattle/p/snek.toml",
            "deps = [\"a\"]\n[rs]\nexports = [\"p::f\"]\nstand-ins = { a = \"ours::a\" }",
            false,
        ),
        ("rattle/p/stand-ins.axioms", "axiom a::f", false),
        ("rattle/a/snek.toml", "model-only = true", false),
        ("rattle/a/snek.toml", "model-only = false", true),
        ("rattle/other/src/lib.rt", "fn g() {}", true),
        ("rattle/p/inner/src/lib.rt", "fn g() {}", true),
        ("snek.toml", &ROOT.replace("3237c149", "4237c149"), false),
        // Another bundle of any host, whichever this one is, or one more or fewer. The keys of its steps have it.
        ("snek.toml", &ROOT.replace("f33002fb", "e33002fb"), true),
        ("snek.toml", &ROOT.replace("ed0eff63", "dd0eff63"), true),
        (
            "snek.toml",
            &ROOT.replace(&"a".repeat(64), &"c".repeat(64)),
            true,
        ),
        (
            "snek.toml",
            &ROOT.replace(&"b".repeat(64), &"c".repeat(64)),
            true,
        ),
        (
            "snek.toml",
            ROOT.split_once("[rattle.hosts.aarch64").unwrap().0,
            true,
        ),
        ("snek.toml", &darwin, true),
        ("snek.toml", &reordered, true),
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
fn mixed_packages_stage_and_hash_only_rattle_inputs() {
    let (_folder, repo) = program();
    let read = |name| {
        repo.read(&repo.folder(name), Reader::Look(&repo.seen()))
            .unwrap()
    };
    let before = sources_of_p(&repo);
    for name in ["a", "p"] {
        let staged = read(name);
        for bytes in [b"fixture".as_slice(), b"extern \"C\" {}"] {
            for path in [
                "LICENSE-MIT",
                "LICENSE-APACHE",
                "fuzz/Cargo.toml",
                "tests/data/sample.h265",
                "src/fuzz/captures/capture.bin",
                "src/safe/test/comb.txt",
                "src/Lib.antt",
                "specs/lib.rt",
                "lemmas/notes.txt",
                "proofs/test.rt",
                "README.md",
                "imports.axioms",
                "foo.c",
            ] {
                write(&repo.folder(name).join(path), bytes).unwrap();
            }
            assert_eq!(read(name), staged);
            assert_eq!(sources_of_p(&repo), before);
        }
    }
    for name in ["a", "p"] {
        for path in [
            "src/lib.rt",
            "specs/Lib.antt",
            "lemmas/sub/L.antt",
            "proofs/Lib.antt",
        ] {
            let file = repo.folder(name).join(path);
            write(&file, b"first").unwrap();
            let first = sources_of_p(&repo);
            write(&file, b"second").unwrap();
            assert_ne!(sources_of_p(&repo), first, "{name}/{path}");
            assert_eq!(read(name).files[path], Digest::of(b"second"));
        }
    }
}

#[test]
fn only_declared_answers_outside_mir_are_inputs_to_the_program() {
    let (_folder, repo) = program();
    let root = ROOT.replace(
        "upstream = {}",
        &format!(
            "[upstream.test]\nurl = 'https://example.com/test'\npins.main = '{}'",
            "a".repeat(40)
        ),
    );
    fs::write(repo.root.join("snek.toml"), root).unwrap();
    let folder = repo.folder("p");
    let manifest = fs::read_to_string(folder.join("snek.toml")).unwrap();
    let staged = || repo.read(&folder, Reader::Look(&repo.seen())).unwrap();
    let before = staged();
    for answers in ["mir/cases.txt", "data/answers.txt"] {
        let config = format!(
            "{manifest}\n[oracle]\nharness = 'parity/p'\ncheckout = 'test.main'\nanswers = '{answers}'"
        );
        fs::write(folder.join("snek.toml"), config).unwrap();
        for path in ["data/answers.txt", "mir/cases.txt", "stand-ins.axioms"] {
            let file = folder.join(path);
            write(&file, b"first").unwrap();
            let first = sources_of_p(&repo);
            write(&file, b"second").unwrap();
            let hashed =
                path == "stand-ins.axioms" || (path == answers && path == "data/answers.txt");
            assert_eq!(sources_of_p(&repo) != first, hashed, "{answers}, {path}");
            assert_eq!(staged(), before);
        }
    }
}

#[test]
fn for_tests_proofs_are_not_sources() {
    let (_folder, repo) = program();
    let before = sources_of_p(&repo);
    for path in [
        "rattle/a/proofs/ForTests.antt",
        "rattle/a/proofs/ForTests/Sub.antt",
        "rattle/a/specs/ForTests.antt",
        "rattle/a/lemmas/ForTests/L.antt",
        "rattle/p/proofs/ForTests.antt",
        "rattle/p/specs/sub/ForTests.antt",
        "rattle/p/lemmas/ForTests/L.antt",
        "rattle/mirtext/specs/ForTests.antt",
    ] {
        write(&repo.root.join(path), b"test-only").unwrap();
    }
    assert_eq!(sources_of_p(&repo), before);

    // A module can have that name.
    for path in [
        "rattle/a/proofs/ForTestsExtra.antt",
        "rattle/p/src/ForTests/Helper.rt",
    ] {
        write(&repo.root.join(path), b"production").unwrap();
        assert!(
            sources_of_p(&repo).contains(&format!("  {path}\n")),
            "{path}"
        );
    }
}

#[test]
fn a_crate_without_a_manifest_is_noticed() {
    let (_folder, repo) = program();
    fs::create_dir_all(repo.root.join("rattle/new/proofs")).unwrap();
    let refused = repo.manifest().unwrap_err().to_string();
    assert_eq!(refused, "rattle/new has proofs and no snek.toml");
    let skips = format!("skipped = [\"rattle/new\"]\n{ROOT}");
    fs::write(repo.root.join("snek.toml"), skips).unwrap();
    repo.manifest().unwrap();
    fs::write(repo.root.join("snek.toml"), ROOT).unwrap();
    fs::write(repo.root.join("rattle/new/snek.toml"), "dep = []").unwrap();
    let refused = repo.manifest().unwrap_err().to_string();
    assert!(
        refused.contains(&repo.root.join("rattle/new/snek.toml").display().to_string())
            && refused.contains("unknown field `dep`"),
        "{refused}"
    );
}

#[test]
fn generated_ffi_glue_cannot_be_committed() {
    let (_folder, repo) = program();
    let manifest = repo.folder("a").join("snek.toml");
    output(
        Command::new("git")
            .args(["add", "rattle/a/src/main.rt"])
            .current_dir(&repo.root),
    )
    .unwrap();
    fs::write(&manifest, "# Written by `snek ffi`. Do not edit.\n").unwrap();
    let refused = repo.manifest().unwrap_err().to_string();
    assert!(
        refused.contains("written by `snek ffi`") && refused.contains("generated"),
        "{refused}"
    );

    fs::remove_dir_all(repo.folder("a").join("src")).unwrap();
    fs::remove_dir_all(repo.folder("a").join("proofs")).unwrap();
    fs::write(
        &manifest,
        "# Written by `snek ffi`. Do not edit.\ngenerated = { from = \"a\", lang = \"c\" }\n",
    )
    .unwrap();
    fs::write(repo.folder("a").join("glue.rt"), "").unwrap();
    output(
        Command::new("git")
            .args(["add", "rattle/a/glue.rt"])
            .current_dir(&repo.root),
    )
    .unwrap();
    let refused = repo.manifest().unwrap_err().to_string();
    assert!(
        refused.contains("generated glue") && refused.contains("glue.rt"),
        "{refused}"
    );
}

fn commit(repo: &Repo) {
    let git = |words: &[&str]| output(Command::new("git").args(words).current_dir(&repo.root));
    git(&["add", "-A"]).unwrap();
    let author = ["-c", "user.name=a", "-c", "user.email=a@example.com"];
    let plain = [
        "-c",
        "commit.gpgSign=false",
        "-c",
        "core.hooksPath=/dev/null",
    ];
    git(&[&author[..], &plain, &["commit", "-q", "-m", "old"]].concat()).unwrap();
}

#[test]
fn only_a_base_commit_can_use_an_empty_list_for_external_targets() {
    let (_folder, repo) = program();
    let file = repo.folder("p").join("snek.toml");
    fs::write(&file, "[rs]\nexports = ['p::f']\ntargets = []").unwrap();
    commit(&repo);
    let refused = repo.manifest().unwrap_err().to_string();
    assert!(refused.contains("needs nonempty [rs] targets"), "{refused}");

    let tree = Tree::of(&repo, Tree::commit(&repo, "HEAD").unwrap()).unwrap();
    let base = tree.repo().unwrap();
    let there = base.manifest().unwrap();
    assert!(matches!(
        there.rs("p").unwrap().targets,
        Some(manifest::Targets::External)
    ));
    // The base's own build scripts still read the old syntax.
    assert_eq!(
        fs::read(base.folder("p").join("snek.toml")).unwrap(),
        fs::read(file).unwrap()
    );
}

/// An older commit has the same folders, and nobody can add the key to it.
#[test]
fn a_commit_from_before_the_key_skips_what_is_skipped_now() {
    let (_folder, repo) = program();
    write(&repo.root.join("rattle/old/proofs/Lib.antt"), b"").unwrap();
    commit(&repo);
    let skips = format!("skipped = [\"rattle/old\"]\n{ROOT}");
    fs::write(repo.root.join("snek.toml"), skips).unwrap();
    let tree = Tree::of(&repo, Tree::commit(&repo, "HEAD").unwrap()).unwrap();
    let there = tree.repo().unwrap().manifest().unwrap();
    assert!(there.crates().eq(repo.manifest().unwrap().crates()));
    // The commit has none of what a later one skips.
    fs::create_dir_all(repo.root.join("rattle/later")).unwrap();
    let skips = format!("skipped = [\"rattle/later\", \"rattle/old\"]\n{ROOT}");
    fs::write(repo.root.join("snek.toml"), skips).unwrap();
    let tree = Tree::of(&repo, Tree::commit(&repo, "HEAD").unwrap()).unwrap();
    assert!(tree.repo().unwrap().manifest().is_ok());
}

/// The older `mir2rs` that builds an older commit reads the key of then.
#[test]
fn an_older_commit_keeps_its_own_file() {
    let now = "repository = \"o/r\"\ncrates = [\"cores/*\"]\n";
    let old = now.replace("crates = [\"cores/*\"]", "crates_dir = \"cores\"");
    let (_folder, repo) = another(now, &[("cores/p/snek.toml", "")]);
    let file = repo.root.join("snek.toml");
    let git = |words: &[&str]| output(Command::new("git").args(words).current_dir(&repo.root));
    fs::write(&file, &old).unwrap();
    git(&["add", "-A"]).unwrap();
    let files = git(&["write-tree"]).unwrap().trim().to_owned();
    fs::write(&file, now).unwrap();
    let tree = Tree::of(&repo, files).unwrap();
    let there = tree.repo().unwrap();
    assert_eq!(there.manifest().unwrap().path("p"), "cores/p");
    let kept = fs::read_to_string(there.root.join("snek.toml")).unwrap();
    assert_eq!(kept, old);
}

/// So `--base` still compares with the commits from when only x86-64 Linux proved.
#[test]
fn an_older_commit_has_the_pins_of_x86_64_linux() {
    let old = r#"
targets = ["host"]
repository = "o/r"
mir_url = "https://store.test"
crates_dir = "cores"
upstream = {}
[rattle]
commit = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
compiler = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
[rattle.stdlib]
release = "stdlib-3237c149"
sha256 = "ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa"
"#;
    let now: toml::Table = toml::from_str(ROOT).unwrap();
    let mut root = toml::from_str(old).unwrap();
    adapt(&mut root, now.clone()).unwrap();
    let there: Root = toml::from_str(&root.to_string()).unwrap();
    assert_eq!(there.mir_url.as_deref(), Some("https://store.test"));
    assert_eq!(there.crates, ["cores/*"]);
    let shell =
        |root: &Root| Repo::pins_for(root, Path::new("/c"), "x86_64", "linux").map(|it| it.shell);
    let ours = toml::from_str(ROOT).unwrap();
    assert_eq!(shell(&there).unwrap(), shell(&ours).unwrap());
    assert!(Repo::pins_for(&there, Path::new("/c"), "aarch64", "linux").is_err());
    // One of now stays as it is.
    let mut same = now.clone();
    adapt(&mut same, now.clone()).unwrap();
    assert_eq!(same, now);
}

#[test]
fn a_crate_can_be_named_as_a_part() {
    let folder = tempfile::tempdir().unwrap();
    let repo = Repo::at(folder.path().to_owned()).unwrap();
    for (file, text) in [
        ("rattle/group/lemmas/snek.toml", ""),
        ("rattle/group/lemmas/specs/Lib.antt", ""),
        ("rattle/group/lemmas/lemmas/Lib.antt", ""),
    ] {
        write(&repo.folder(file), text.as_bytes()).unwrap();
    }
    write(&repo.root.join("snek.toml"), ROOT.as_bytes()).unwrap();
    let manifest = repo.manifest().unwrap();
    let names: Vec<_> = manifest.crates().collect();
    assert_eq!(names, ["rattle/group/lemmas"]);
}

#[test]
fn sources_include_the_complete_local_record_closure() {
    let (_folder, repo) = program();
    fs::write(
        repo.root.join("rattle/a/snek.toml"),
        "deps = [\"record\"]\n",
    )
    .unwrap();
    let text = sources_of_p(&repo);
    assert!(
        text.lines()
            .any(|line| line.ends_with("  rattle/record/src/lib.rt"))
    );
}

#[cfg(unix)]
#[test]
fn the_shell_gets_the_pins() {
    let root: Root = toml::from_str(ROOT).unwrap();
    let caches = Path::new("/home/it's/$HOME");
    let pins = Repo::pins_for(&root, caches, "x86_64", "linux").unwrap();
    let script = format!("{}echo \"$RATTLE_CACHE\"; echo \"$STDLIB\"", pins.shell);
    let said = output(Command::new("bash").args(["-euc", &script])).unwrap();
    let cache = format!("/home/it's/$HOME/snek/rattle/{}", root.rattle.commit);
    assert_eq!(pins.checkout, Path::new(&cache).join("src"));
    assert_eq!(said, format!("{cache}\n{}\n", pins.stdlib.display()));
}

#[test]
fn each_host_gets_its_own_pins() {
    let root: Root = toml::from_str(ROOT).unwrap();
    let pins = |root: &Root, arch: &str, os: &str| {
        let pins = Repo::pins_for(root, Path::new("/cache"), arch, os);
        pins.map(|it| (it.compiler.to_string(), it.stdlib_hash))
    };
    let arm = pins(&root, "aarch64", "linux").unwrap();
    assert_eq!(arm, ("a".repeat(64), "b".repeat(64)));
    let intel = pins(&root, "x86_64", "linux").unwrap();
    assert!(intel.0.starts_with("f33002fb") && intel.1.starts_with("ed0eff63"));

    let mut only_intel = root.clone();
    only_intel.rattle.hosts.remove(&Host::Arm64Linux);
    let error = pins(&only_intel, "aarch64", "linux")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("no pinned Rattle for aarch64-linux") && error.contains("has x86_64-linux"),
        "{error}"
    );
    let mut without = root.clone();
    without.rattle.hosts.clear();
    let error = pins(&without, "x86_64", "linux").unwrap_err().to_string();
    assert!(error.ends_with("which has none"), "{error}");
    // What only reads the libraries takes those.
    let (arch, os) = ("x86_64", "windows");
    assert_eq!(pins(&root, arch, os).unwrap(), intel);
}

/// What each `[oracle]` names is here.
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
            let path = repo.root.join(name).join(answers);
            assert!(path.exists(), "{} is missing", path.display());
        }
    }
    assert!(found > 0, "no crate has a harness");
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
    fs::remove_file(repo.folder("p").join("stand-ins.axioms")).unwrap();
    let manifest = repo.manifest().unwrap();
    let git =
        |words: &[&str]| output(Command::new("git").args(words).current_dir(&repo.root)).unwrap();
    // The first is read for what the library names, and both for their hashes.
    for path in ["rattle/a/src/gone.rt", "rattle/p/stand-ins.axioms"] {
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
    #[cfg(unix)]
    {
        symlink("/etc/passwd", repo.root.join("native/link")).unwrap();
        let refused = read(&["native"]).unwrap_err().to_string();
        assert!(
            refused.ends_with("native/link is no file or folder"),
            "{refused}"
        );
        fs::remove_file(repo.root.join("native/link")).unwrap();
    }
    for path in ["rattle/p/image.sh", "rattle/p/p.axioms"] {
        fs::remove_file(repo.root.join(path)).unwrap();
    }
    let (left, missing) = read(&["native"]).unwrap();
    assert_eq!(missing, ["rattle/p/image.sh", "rattle/p/p.axioms"]);
    assert_eq!((left.sources.len(), left.axioms.1), (1, None));
}

#[test]
fn another_library_makes_the_mir_of_every_program_stale() {
    let (_folder, repo) = program();
    let before = sources_of_p(&repo);
    let manifest = repo.manifest().unwrap();
    let mut sources = repo.sources().unwrap();
    assert_eq!(sources.stdlib, stdlib_digest().unwrap());
    sources.stdlib = Digest::of(b"one with another crate");
    let after = sources.of(&manifest, "p").unwrap();
    let rest = |text: &str| text.split_once('\n').unwrap().1.to_owned();
    assert_ne!(after, before);
    assert_eq!(rest(&after), rest(&before));
}

#[test]
fn only_what_the_interpreter_runs_has_its_sources() {
    let (_folder, repo) = program();
    let interpreter: Vec<_> = bundle::ours(bundle::INTERPRETING)
        .into_iter()
        .map(|(path, _)| format!("  {path}\n"))
        .chain(["  SNEK_INTERPRET_DIGEST\n".to_owned()])
        .collect();
    assert!(interpreter.len() > 1);
    for (table, is_run) in [
        ("[rs]\nexports = [\"p::f\"]", false),
        ("[js]\nexports = { \"p::f\" = \"f\" }", false),
        ("[rs]\nexports = [\"p::f\"]\ninterpreted = [\"p::f\"]", true),
        ("[rs]\nexports = [\"p::f\"]\nshown = [\"p::f\"]", true),
        // The interpreter gives `calls.txt` too.
        ("[rs]\nexports = [\"p::f\"]\ncalls = \"p::calls\"", true),
        (
            "[js]\nexports = { \"p::f\" = \"f\" }\ncalls = \"p::calls\"",
            true,
        ),
    ] {
        let text = format!("deps = [\"a\"]\n{table}");
        fs::write(repo.root.join("rattle/p/snek.toml"), text).unwrap();
        let sources = sources_of_p(&repo);
        for line in &interpreter {
            assert_eq!(sources.contains(line), is_run, "{table}: {line}");
        }
        assert!(sources.contains("  SNEK_PRINT_DIGEST\n"), "{table}");
        assert!(
            sources.contains("  rattle/mirtext/src/main.rt\n"),
            "{table}"
        );

        // So an edit of the interpreter shows in those alone.
        let manifest = repo.manifest().unwrap();
        let mut edited = repo.sources().unwrap();
        let edit = Cow::Borrowed(&b"// An edit."[..]);
        let file = "rattle/interpret/src/main.rt".to_owned();
        assert!(edited.brought.insert(file, edit).is_some());
        assert_eq!(edited.of(&manifest, "p").unwrap() != sources, is_run);
    }
}

/// A repository with only this at its root and these files, that Git knows of.
fn another(root: &str, files: &[(&str, &str)]) -> (TempDir, Repo) {
    let folder = TempDir::new().unwrap();
    let whole = fs::canonicalize(folder.path()).unwrap();
    for (path, text) in [("snek.toml", root)].iter().chain(files) {
        write(&whole.join(path), text.as_bytes()).unwrap();
    }
    output(Command::new("git").args(["init", "-q"]).current_dir(&whole)).unwrap();
    (folder, Repo::at(whole).unwrap())
}

#[test]
fn multi_root_discovery_keeps_hyphenated_checkout_paths() {
    let root = ROOT.replace(
        "crates = [\"rattle/*\"]",
        "crates = [\"rattle/*\", \"foo*\"]",
    );
    let files = [
        ("rattle/inner/snek.toml", ""),
        ("rattle/inner/src/lib.rt", "fn inner() {}"),
        ("foo-bar/snek.toml", ""),
        ("foo-bar/src/lib.rt", "fn hyphenated() {}"),
    ];
    let (_folder, repo) = another(&root, &files);
    let manifest = repo.manifest().unwrap();
    assert_eq!(manifest.folder("foo_bar").unwrap(), "foo-bar");
    assert_eq!(manifest.path("foo-bar"), "foo-bar");
    assert!(repo.is_ours("foo-bar"));
    assert!(
        repo.sources()
            .unwrap()
            .of(&manifest, "foo-bar")
            .unwrap()
            .contains("foo-bar/src/lib.rt")
    );
}

#[test]
fn multi_root_refuses_normalized_name_collisions() {
    let root = ROOT.replace(
        "crates = [\"rattle/*\"]",
        "crates = [\"rattle/*\", \"foo*\"]",
    );
    let files = [
        ("rattle/inner/snek.toml", ""),
        ("foo-bar/snek.toml", ""),
        ("foo_bar/snek.toml", ""),
    ];
    let (_folder, repo) = another(&root, &files);
    let error = repo.manifest().unwrap_err().to_string();
    assert!(
        error.contains("foo-bar") && error.contains("foo_bar"),
        "{error}"
    );
}

#[test]
fn top_level_interpret_is_kept_as_a_crate_source() {
    let files = [
        ("interpret/snek.toml", ""),
        ("interpret/src/lib.rt", "fn f() {}"),
    ];
    let (_folder, repo) = another("repository = \"o/r\"\ncrates = [\"*\"]", &files);
    let manifest = repo.manifest().unwrap();
    let sources = repo.sources().unwrap().of(&manifest, "interpret").unwrap();
    assert!(sources.contains("interpret/src/lib.rt"), "{sources}");
}

const USES_RECORD: &str = "deps = [\"record\"]\n[rs]\nexports = [\"p::f\"]";

#[test]
fn another_repository_gets_the_pins_and_the_crates_of_snek() {
    let files = [
        ("rattle/p/snek.toml", USES_RECORD),
        ("rattle/p/src/main.rt", "fn main() {}"),
    ];
    let (_folder, repo) = another("repository = \"o/r\"", &files);
    let manifest = repo.manifest().unwrap();
    let (root, ours) = (manifest.root(), Repo::find().unwrap().manifest().unwrap());
    let ours = ours.root();
    assert_eq!(root.rattle.commit, ours.rattle.commit);
    let hosts = |it: &Root| format!("{:?}", it.rattle.hosts);
    assert_eq!(hosts(root), hosts(ours));
    assert_eq!(root.repository.as_deref(), Some("o/r"));
    assert_eq!(manifest.chain("p").unwrap(), ["rattle/record", "rattle/p"]);

    let store = repo.root.join("cache");
    let store = Store::open(&store, std::time::SystemTime::now()).unwrap();
    let record = repo
        .read(&repo.folder("record"), Reader::Run(&store))
        .unwrap();
    assert_eq!(record.folder, "rattle/record");
    let names: Vec<_> = record.files.keys().map(String::as_str).collect();
    assert_eq!(names, ["proofs/Lib.antt", "src/calls.rt", "src/lib.rt"]);
    // `status` looks at what is only in `snek` too.
    let seen = repo.seen();
    let looked = repo.read(&repo.folder("record"), Reader::Look(&seen));
    assert_eq!(looked.unwrap(), record);
    let before = sources_of_p(&repo);
    let lib = record.files["src/lib.rt"];
    assert!(before.contains(&format!("{lib}  rattle/record/src/lib.rt\n")));

    // A folder of that name which is no crate changes nothing.
    write(&repo.root.join("rattle/record/README.md"), b"").unwrap();
    write(&repo.root.join("rattle/record/src/more.rt"), b"// no").unwrap();
    let same = repo
        .read(&repo.folder("record"), Reader::Run(&store))
        .unwrap();
    assert_eq!(same.files, record.files);
    assert_eq!(sources_of_p(&repo), before);
    fs::remove_file(repo.root.join("rattle/record/src/more.rt")).unwrap();
    // It may have other crates below it, whose files are theirs.
    for q in ["record/q", "record/src/q"] {
        write(&repo.folder(q).join("snek.toml"), b"").unwrap();
        write(&repo.folder(q).join("src/lib.rt"), b"").unwrap();
        let manifest = repo.manifest().unwrap();
        let sources = repo.sources().unwrap().of(&manifest, q).unwrap();
        assert!(sources.contains(&format!("  rattle/{q}/src/lib.rt\n")));
        fs::remove_dir_all(repo.folder(q)).unwrap();
    }
    // Its own goes first, whole.
    write(&repo.root.join("rattle/record/snek.toml"), b"").unwrap();
    write(&repo.root.join("rattle/record/src/lib.rt"), b"// own").unwrap();
    let own = repo
        .read(&repo.folder("record"), Reader::Run(&store))
        .unwrap();
    assert_eq!(own.files.len(), 1);
    let after = sources_of_p(&repo);
    let line = format!("{}  rattle/record/src/lib.rt\n", Digest::of(b"// own"));
    assert!(after.contains(&line) && !after.contains("rattle/record/src/calls.rt"));
}

#[test]
fn the_crates_can_be_in_another_folder() {
    let files = [
        ("proofs/rt/p/snek.toml", USES_RECORD),
        ("proofs/rt/p/src/main.rt", "fn main() {}"),
        ("rattle/print.sh", "of something else"),
    ];
    let root = "repository = \"o/r\"\ncrates = [\"proofs/rt/*\"]";
    let (_folder, repo) = another(root, &files);
    let manifest = repo.manifest().unwrap();
    assert_eq!(manifest.path("p"), "proofs/rt/p");
    assert_eq!(
        (repo.path("p"), repo.inside("proofs/rt/p")),
        ("proofs/rt/p".to_owned(), Some("proofs/rt/p"))
    );
    assert!(repo.is_ours("proofs/rt/p") && !repo.is_ours("proofs/rtx/p"));
    let sources = sources_of_p(&repo);
    for path in ["proofs/rt/p/src/main.rt", "rattle/record/src/lib.rt"] {
        assert_eq!(sources.matches(&format!("  {path}\n")).count(), 1, "{path}");
    }
    let other = Digest::of(b"of something else").to_string();
    assert!(!sources.contains(&other));
    for bad in ["..", "/a", "a//b", "a b", ""] {
        let text = format!("repository = \"o/r\"\ncrates = [{bad:?}]");
        fs::write(repo.root.join("snek.toml"), text).unwrap();
        let refused = Repo::at(repo.root.clone()).and_then(|repo| repo.manifest());
        assert!(refused.is_err(), "{bad}");
    }
}

#[test]
fn a_crates_own_manifest_is_no_root() {
    let (_folder, repo) = another("repository = \"o/r\"", &[("rattle/p/snek.toml", "")]);
    assert_eq!(Repo::above(&repo.folder("p")).unwrap().root, repo.root);
    for root in ["targets = ['host']", "[upstream]", "crates = ['rattle/*']"] {
        fs::write(repo.root.join("snek.toml"), root).unwrap();
        assert_eq!(Repo::above(&repo.folder("p")).unwrap().root, repo.root);
    }
    fs::remove_file(repo.root.join("snek.toml")).unwrap();
    let refused = Repo::above(&repo.folder("p")).err().unwrap().to_string();
    assert!(refused.contains("with repository settings"), "{refused}");
}

#[test]
fn only_the_program_hashes_its_program_deps() {
    let (_folder, repo) = program();
    let dual = repo.folder("a").join("snek.toml");
    let own = || {
        repo.sources()
            .unwrap()
            .of(&repo.manifest().unwrap(), "a")
            .unwrap()
    };
    let before = own();
    let downstream = sources_of_p(&repo);
    fs::write(&dual, "program-deps = ['record']").unwrap();
    let after = own();
    assert_ne!(before.lines().next(), after.lines().next());
    assert!(after.contains("  rattle/record/src/lib.rt\n"));
    assert!(!downstream.contains("  rattle/record/"));
    assert_eq!(sources_of_p(&repo), downstream);
    fs::remove_file(repo.folder("a").join("src/main.rt")).unwrap();
    let error = repo.manifest().unwrap_err().to_string();
    assert!(
        error.contains("program-deps") && error.contains("src/main.rt"),
        "{error}"
    );
}

#[test]
fn helper_source_hash_covers_sources_and_helper_scripts() {
    let folder = TempDir::new().unwrap();
    let root = folder.path();
    for (path, bytes) in [
        ("rattle/interpret/src/main.rt", b"main".as_slice()),
        ("rattle/interpret.sh", b"script".as_slice()),
        ("rattle/steps.py", b"steps".as_slice()),
    ] {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    let before = helper_source_hash_at(root, "interpret").unwrap();
    fs::write(root.join("rattle/interpret.sh"), b"changed").unwrap();
    let after = helper_source_hash_at(root, "interpret").unwrap();
    assert_ne!(before, after);
}

#[test]
fn every_attested_helper_has_a_source_hash() {
    let folder = TempDir::new().unwrap();
    let root = folder.path();
    for (path, bytes) in [
        ("rattle/steps.py", b"steps".as_slice()),
        ("rattle/interpret.sh", b"interpret".as_slice()),
        ("rattle/lines/make.py", b"lines".as_slice()),
        ("rattle/corpus/join/src/main.rt", b"join".as_slice()),
        ("rattle/hosted/make.py", b"make".as_slice()),
        ("rattle/hosted/src/main.rt", b"main".as_slice()),
        ("rattle/hosted/src/shims.rt", b"shims".as_slice()),
        ("rattle/mirtext/src/json.rt", b"json".as_slice()),
        ("rattle/mirtext/src/names.rt", b"names".as_slice()),
        ("rattle/mirtext/src/print.rt", b"print".as_slice()),
        (
            "rattle/interpret/src/main.rt",
            b"interpret source".as_slice(),
        ),
        ("rattle/lines/src/main.rt", b"lines source".as_slice()),
    ] {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    let hashes: Vec<_> = ["join", "hosted_mir", "mirtext", "interpret", "lines"]
        .into_iter()
        .map(|name| helper_source_hash_at(root, name).unwrap())
        .collect();
    assert!(hashes.iter().all(|it| *it != Digest::of(b"")));
    assert_eq!(hashes.len(), 5);
}

#[test]
fn bundled_helper_hashes_match_the_checkout() {
    let root = Repo::find().unwrap().root;
    for name in ["join", "hosted_mir", "mirtext", "interpret", "lines"] {
        assert_eq!(
            helper_source_hash(name).unwrap(),
            helper_source_hash_at(&root, name).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn compiler_and_helpers_require_the_host_executable_format() {
    let mut mac = [0u8; 32];
    mac[..4].copy_from_slice(&0xfeed_facfu32.to_le_bytes());
    mac[4..8].copy_from_slice(&0x0100_000cu32.to_le_bytes());
    mac[12..16].copy_from_slice(&2u32.to_le_bytes());
    assert!(matches_executable(&mac, "macos", "aarch64"));
    assert!(!matches_executable(&mac, "linux", "aarch64"));
    assert!(!matches_executable(&mac[..16], "macos", "aarch64"));
    mac[12] = 6; // MH_DYLIB
    assert!(!matches_executable(&mac, "macos", "aarch64"));
    mac[12] = 2;
    mac[4] = 7; // CPU_TYPE_X86_64
    assert!(!matches_executable(&mac, "macos", "aarch64"));

    let mut elf = [0u8; 64];
    elf[..6].copy_from_slice(b"\x7fELF\x02\x01");
    elf[18] = 183;
    assert!(matches_executable(&elf, "linux", "aarch64"));
    assert!(!matches_executable(&elf, "macos", "aarch64"));
    elf[18] = 62;
    assert!(!matches_executable(&elf, "linux", "aarch64"));
    assert!(matches_executable(&elf, "linux", "x86_64"));
}

/// What Git doesn't have is read as if it did, under the same names.
#[test]
fn what_snek_ffi_writes_is_as_good_as_a_file() {
    let (_folder, repo) = program();
    let whole = sources_of_p(&repo);
    let own = repo.root.join("rattle/p");
    let mut files = Written::new();
    for part in PARTS {
        if own.join(part).exists() {
            walk(&own, part, &mut |path, whole| {
                files.insert(path.to_owned(), fs::read_to_string(whole)?);
                Ok(())
            })
            .unwrap();
            fs::remove_dir_all(own.join(part)).unwrap();
        }
    }
    let seen = repo.seen();
    let manifest = fs::read_to_string(own.join("snek.toml")).unwrap();
    let marked = format!("generated = {{ from = \"low\", lang = \"c\" }}\n{manifest}");
    fs::write(own.join("snek.toml"), &marked).unwrap();
    // Nobody wrote it yet.
    let refused = repo.read(&own, Reader::Look(&seen)).unwrap_err();
    assert!(
        refused.to_string().contains("nothing did in this run"),
        "{refused}"
    );

    // An older run left another file, and one with other text.
    let place = repo.glue("p");
    fs::create_dir_all(place.join("src/deep")).unwrap();
    fs::write(place.join("src/deep/old.rt"), "old").unwrap();
    fs::write(place.join("src/main.rt"), "old").unwrap();
    // Nothing beside it is of this crate.
    let beside = repo.glue("other").join("src");
    fs::create_dir_all(&beside).unwrap();
    fs::write(beside.join("lib.rt"), "").unwrap();
    repo.set_written("p", files.clone()).unwrap();
    assert!(!place.join("src/deep/old.rt").exists());
    assert!(beside.join("lib.rt").exists());
    for (path, text) in &files {
        assert_eq!(fs::read_to_string(place.join(path)).unwrap(), *text);
    }
    assert_eq!(sources_of_p(&repo), whole);
    let found = repo.read(&own, Reader::Look(&seen)).unwrap();
    assert_eq!(found.folder, "rattle/p");
    assert_eq!(found.files.keys().collect::<Vec<_>>(), ["src/main.rt"]);

    // An edit of what is there is no source of anything, but what `snek ffi` writes is.
    fs::write(place.join("src/main.rt"), "edited").unwrap();
    assert_eq!(sources_of_p(&repo), whole);
    let mut edited = files;
    edited.insert("src/main.rt".to_owned(), "edited".to_owned());
    repo.set_written("p", edited).unwrap();
    assert_ne!(sources_of_p(&repo), whole);

    // Git has all of it or nothing.
    fs::create_dir_all(own.join("src")).unwrap();
    let refused = repo.manifest().unwrap_err().to_string();
    assert!(refused.starts_with("delete rattle/p/src"), "{refused}");
}

/// Runs in one checkout may write the same crate at once, such as `snek fetch` and `snek prove` of `just ci`.
#[test]
fn two_runs_write_the_same_glue() {
    let (_folder, repo) = program();
    let files = |text: &str| -> Written {
        let paths = (0..40).map(|it| format!("src/{it}.rt"));
        paths.map(|it| (it, text.to_owned())).collect()
    };
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                // Another text each time, so that each round writes all of them.
                for round in 0..20 {
                    repo.set_written("p", files(&round.to_string())).unwrap();
                }
            });
        }
    });
    let mut found = 0;
    for file in fs::read_dir(repo.glue("p").join("src")).unwrap() {
        assert_eq!(fs::read_to_string(file.unwrap().path()).unwrap(), "19");
        found += 1;
    }
    assert_eq!(found, 40);
}

/// One with only crates of Cargo to release needs no `repository`, and still has the pins if it gets a crate of Rattle.
#[test]
fn a_repository_may_only_have_releases() {
    let files = [
        ("Cargo.toml", "[package]"),
        ("rattle/p/snek.toml", USES_RECORD),
        ("rattle/p/src/main.rt", "fn main() {}"),
    ];
    let (_folder, repo) = another("[release]\npolicy = { default = \"fix\" }", &files);
    assert_eq!(Repo::above(&repo.folder("p")).unwrap().root, repo.root);
    let manifest = repo.manifest().unwrap();
    let (root, ours) = (manifest.root(), Repo::find().unwrap().manifest().unwrap());
    let ours = ours.root();
    assert_eq!(root.repository, None);
    assert_eq!(root.rattle.commit, ours.rattle.commit);
    let hosts = |it: &Root| format!("{:?}", it.rattle.hosts);
    assert_eq!(hosts(root), hosts(ours));
    assert_eq!(manifest.chain("p").unwrap(), ["rattle/record", "rattle/p"]);

    // Neither a crate's file nor what is no table can have one.
    let crates = repo.folder("p").join("snek.toml");
    write(&crates, b"[release]\n").unwrap();
    let refused = Repo::above(&repo.folder("p")).err().unwrap().to_string();
    assert!(
        refused.contains("which only the repository's root"),
        "{refused}"
    );
    assert!(repo.manifest().is_err());
    // A repository in another's folder is its own.
    fs::create_dir(repo.folder("p").join(".git")).unwrap();
    let inner = Repo::above(&repo.folder("p").join("src")).unwrap();
    assert_eq!(inner.root, repo.folder("p"));
}

#[test]
fn a_skipped_folder_must_be_there() {
    for skipped in ["gone", "../rattle", "", "a/./b"] {
        let root = format!("repository = \"o/r\"\nskipped = [\"{skipped}\"]");
        let (_folder, repo) = another(&root, &[("rattle/p/snek.toml", "")]);
        let error = repo.manifest().expect_err(skipped).to_string();
        assert!(error.contains("skipped directory"), "{error}");
    }
}

#[test]
fn inherited_tools_never_come_from_the_repositorys_own_url() {
    let [ours, theirs] = ["a", "b"].map(|it| it.repeat(64));
    let host = ToolHost::Arm64Linux;
    let bundled = |more: &str| -> snek_manifest::Root {
        let hosts = format!("[tools.hosts.aarch64-linux]\nsha256 = \"{ours}\"");
        toml::from_str(&format!(
            "mir-url = \"https://snek.test/mir\"\n{more}\n{hosts}"
        ))
        .unwrap()
    };
    let pin = |own: &str, bundled: &snek_manifest::Root| {
        let root: Root = toml::from_str(&format!(
            "mir-url = \"https://example.invalid\"\n{ROOT}\n{own}"
        ))
        .unwrap();
        Repo::tool_pin_for(Some(&root), bundled, host)
            .map(|it| (it.sha256.to_string(), it.url))
            .map_err(|it| it.to_string())
    };
    let is = |hash: &str, url: &str| Ok((hash.to_owned(), url.to_owned()));
    let plain = bundled("");
    let declared = format!("[tools.hosts.aarch64-linux]\nsha256 = \"{theirs}\"");
    // It has only the repository's MIR.
    assert_eq!(pin("", &plain), is(&ours, "https://snek.test/mir"));
    // Those that it pins itself are its own to serve.
    assert_eq!(
        pin(&declared, &plain),
        is(&theirs, "https://example.invalid")
    );
    // Either can be elsewhere.
    let mirror = "[tools]\nurl = \"https://mirror.test\"\n";
    assert_eq!(pin(mirror, &plain), is(&ours, "https://mirror.test"));
    let both = format!("{mirror}{declared}");
    assert_eq!(pin(&both, &plain), is(&theirs, "https://mirror.test"));
    let elsewhere = bundled("[tools]\nurl = \"https://tools.test\"");
    assert_eq!(pin("", &elsewhere), is(&ours, "https://tools.test"));
    // One host's can be elsewhere again. A mirror of ours has them all.
    let apart = format!("{both}\nurl = \"https://apart.test\"");
    assert_eq!(pin(&apart, &plain), is(&theirs, "https://apart.test"));
    let mut one = bundled("[tools]\nurl = \"https://tools.test\"");
    let hosts = one.tools.as_mut().unwrap().hosts.as_mut().unwrap();
    hosts.get_mut(&host).unwrap().url = Some("https://one.test".to_owned());
    assert_eq!(pin("", &one), is(&ours, "https://one.test"));
    assert_eq!(pin(mirror, &one), is(&ours, "https://mirror.test"));
    // Without a repository, they are those of `snek` too.
    let none = Repo::tool_pin_for(None, &plain, host).unwrap();
    assert_eq!(none.url, "https://snek.test/mir");
    let archive = format!("https://snek.test/mir/tools-{ours}.tar.zst");
    assert_eq!(none.archive(), archive);

    // One that pins others gets none of ours for a host that it leaves out.
    let other = declared.replace("aarch64-linux", "x86_64-linux");
    let refused = pin(&other, &plain).unwrap_err();
    assert!(
        refused.contains("this repository pins no bundle for aarch64-linux"),
        "{refused}"
    );
    let without = toml::from_str("mir-url = \"https://snek.test/mir\"").unwrap();
    let refused = pin("", &without).unwrap_err();
    assert!(refused.contains("this snek pins no bundle"), "{refused}");
}

#[test]
fn the_tools_need_a_plain_url() {
    let (_folder, repo) = program();
    let file = repo.root.join("snek.toml");
    fs::write(&file, format!("{ROOT}[tools]\nurl = \"https://a.test/b\"")).unwrap();
    repo.settings().unwrap();
    for url in ["http://a.test", "https://user:word@a.test", "file:///a"] {
        fs::write(&file, format!("{ROOT}[tools]\nurl = \"{url}\"")).unwrap();
        let refused = format!("{:#}", repo.settings().unwrap_err());
        assert!(refused.contains("url of [tools]"), "{refused}");
        let host = format!(
            "[tools.hosts.x86_64-linux]\nsha256 = \"{}\"",
            "a".repeat(64)
        );
        fs::write(&file, format!("{ROOT}{host}\nurl = \"{url}\"")).unwrap();
        let refused = format!("{:#}", repo.settings().unwrap_err());
        assert!(refused.contains("url of [tools]"), "{refused}");
    }
}

/// The bundle of a pin is where that pin is from. A repository's own store needn't have the one of `snek`.
#[test]
fn an_inherited_pin_has_the_store_of_snek() {
    let ours = bundle::root().unwrap();
    let own = "repository = \"o/r\"\nmir-url = \"https://own.test\"\n";
    let with = |more: &str| {
        let text = format!("{own}{more}");
        let (_folder, repo) = another(&text, &[("rattle/p/snek.toml", "")]);
        repo.settings()
    };
    let store = |root: &Root| {
        assert_eq!(root.mir_url.as_deref(), Some("https://own.test"));
        let pins = Repo::pins_for(root, Path::new("/c"), "x86_64", "linux").unwrap();
        pins.stdlib_url.unwrap()
    };
    let inherited = with("").unwrap();
    assert_eq!(inherited.rattle.commit, ours.rattle.commit);
    assert_eq!(Some(store(&inherited)), ours.mir_url);

    let table = &ROOT[ROOT.find("[rattle]").unwrap()..];
    let declared = with(table).unwrap();
    assert_eq!(store(&declared), "https://own.test");
    let url = |it: &str| table.replacen("[rattle]", &format!("[rattle]\nurl = \"{it}\""), 1);
    let named = with(&url("https://bundles.test")).unwrap();
    assert_eq!(store(&named), "https://bundles.test");
    let refused = with(&url("http://bundles.test")).unwrap_err().to_string();
    assert!(refused.contains("rattle.url"), "{refused}");
}

/// Only where there is no snek.toml at all do the pins of `snek` stand in for a repository's.
#[test]
fn no_repository_is_not_a_broken_one() {
    let folder = TempDir::new().unwrap();
    let inside = folder.path().join("a/b");
    fs::create_dir_all(&inside).unwrap();
    assert!(Repo::any_above(&inside).unwrap().is_none());
    let ours = bundle::root().unwrap();
    let pins = Repo::pins_for(&ours, Path::new("/c"), "x86_64", "linux").unwrap();
    assert_eq!(pins.stdlib_url, ours.mir_url);

    let file = folder.path().join("snek.toml");
    for setting in [
        "mir-url = \"https://own.test\"",
        "[upstream]",
        "targets = ['host']",
    ] {
        fs::write(&file, setting).unwrap();
        assert!(Repo::any_above(&inside).unwrap().is_some(), "{setting}");
    }
    for broken in ["", "repository = ", "typo = 1"] {
        fs::write(&file, broken).unwrap();
        assert!(Repo::any_above(&inside).is_err(), "{broken}");
    }
    fs::write(&file, "repository = \"o/r\"").unwrap();
    assert!(Repo::any_above(&inside).unwrap().is_some());
}

/// A hook has variables that name its own repository, which say nothing of what is tracked in this one.
#[test]
fn the_files_are_those_of_this_repository_whatever_git_is_told() {
    const ROLE: &str = "SNEK_TEST_REPO";
    if let Some(root) = std::env::var_os(ROLE) {
        let repo = Repo::at(root.into()).unwrap();
        let listed = repo.listed("rattle/a").unwrap();
        assert_eq!(listed, ["rattle/a/src/lib.rt".to_owned()].into());
        return;
    }
    let (folder, other) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let root = fs::canonicalize(folder.path()).unwrap();
    for root in [root.as_path(), other.path()] {
        let made = crate::toolchain::git()
            .args(["init", "-q", "--template="])
            .current_dir(root)
            .status();
        assert!(made.unwrap().success());
    }
    fs::create_dir_all(root.join("rattle/a/src")).unwrap();
    fs::write(root.join("rattle/a/src/lib.rt"), "").unwrap();
    fs::write(root.join("rattle/a/src/made"), "").unwrap();
    fs::write(root.join(".gitignore"), "made\n").unwrap();
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "repo::test::the_files_are_those_of_this_repository_whatever_git_is_told",
        ])
        .env(ROLE, &root)
        .env("GIT_DIR", other.path().join(".git"))
        .env("GIT_WORK_TREE", other.path())
        .env("GIT_INDEX_FILE", other.path().join("index"))
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );
}

#[test]
fn checkout_and_git_tree_discover_the_same_crates() {
    let files = [
        ("other/a-b/snek.toml", ""),
        ("other/a-b/src/hidden/snek.toml", ""),
        ("other/a-b/target/built/snek.toml", ""),
        ("other/a-b/.tmp/copied/snek.toml", ""),
        ("other/a-b/child/snek.toml", ""),
        ("other/a-b/skipped/also/snek.toml", ""),
        ("group/foo/snek.toml", ""),
        ("group/foofoo/snek.toml", ""),
        ("group/fooxfoo/snek.toml", ""),
    ];
    let (_dir, repo) = another(
        r#"repository = "o/r"
crates = ["other/a-b", "group/foo*foo", "other/a-b/child"]
skipped = ["other/a-b/skipped"]"#,
        &files,
    );
    let manifest = repo.manifest().unwrap();
    let paths = files.map(|(path, _)| path.to_owned());
    let tree =
        snek_manifest::discover_tree(paths.iter(), &repo.crates, &manifest.root().skipped).unwrap();
    assert_eq!(tree.len(), 4);
    assert_eq!(manifest.crates().count(), tree.len());
    for (name, path) in [
        ("a_b", "other/a-b"),
        ("child", "other/a-b/child"),
        ("foofoo", "group/foofoo"),
        ("fooxfoo", "group/fooxfoo"),
    ] {
        assert_eq!(tree[name], path);
        assert_eq!(manifest.folder(name).unwrap(), path);
        assert_eq!(repo.folder(path), repo.root.join(path));
        assert_eq!(repo.path(&format!("{path}/new")), format!("{path}/new"));
    }
}
