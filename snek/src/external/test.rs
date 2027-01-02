use super::*;
use crate::affected::is_stale;
use crate::chains::{Crates, Folders};
use crate::repo::{Repo, SOURCES_FILE, write};
use crate::store::Store;
use std::collections::BTreeSet;
use std::process::Command;
use std::time::SystemTime;
use tempfile::TempDir;

/// Repositories on this host in place of those that a manifest names, and a checkout of ours.
struct World {
    folder: TempDir,
}

const CODECS: &str = "https://example.com/codecs.git";
const BASE: &str = "https://example.com/base.git";

impl World {
    fn new() -> Self {
        let it = World {
            // Match the physical paths that child processes see through macOS's /tmp symlink.
            #[cfg(unix)]
            folder: TempDir::new_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap(),
            // Git for Windows rejects verbatim paths as command arguments.
            #[cfg(not(unix))]
            folder: TempDir::new().unwrap(),
        };
        for name in ["codecs", "base"] {
            let work = it.path(name);
            fs::create_dir(&work).unwrap();
            run(&work, &["init", "-q", "-b", "main"]);
            let bare = it.path(&format!("{name}.git"));
            run(
                &work,
                &["init", "-q", "--bare", "-b", "main", bare.to_str().unwrap()],
            );
        }
        it
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// Commits these files to one of them too, and gives the commit.
    fn commit(&self, name: &str, files: &[(&str, &str)]) -> String {
        let work = self.path(name);
        for (path, text) in files {
            write(&work.join(path), text.as_bytes()).unwrap();
        }
        run(&work, &["add", "-Af"]);
        run(&work, &["commit", "-q", "--allow-empty", "-m", "more"]);
        let bare = self.path(&format!("{name}.git"));
        run(&work, &["push", "-q", bare.to_str().unwrap(), "main"]);
        run(&work, &["rev-parse", "HEAD"]).trim().to_owned()
    }

    /// A program `p` of ours that uses `rbsp`, with this in the root's file.
    fn ours(&self, external: &str) -> Repo {
        self.ours_named(external, "rbsp")
    }

    fn ours_named(&self, external: &str, dependency: &str) -> Repo {
        let root = self.path("ours");
        fs::create_dir_all(&root).unwrap();
        run(&root, &["init", "-q"]);
        let text = format!(
            "targets = []\nrepository = \"a/b\"\nupstream = {{}}\n[rattle]\ncommit = \"{}\"\nhosts = {{}}\n{external}",
            "0".repeat(40)
        );
        for (path, text) in [
            ("snek.toml", &*text),
            (
                "rattle/p/snek.toml",
                &format!("deps = [\"{dependency}\"]\n[rs]\nexports = [\"p::f\"]"),
            ),
            ("rattle/p/src/main.rt", "fn main() {}"),
        ] {
            write(&root.join(path), text.as_bytes()).unwrap();
        }
        Repo::at(fs::canonicalize(root).unwrap()).unwrap()
    }

    fn config(&self) -> Vec<String> {
        let of = |url: &str, name: &str| {
            let bare = self.path(name);
            format!("url.{}.insteadOf={url}", bare.display())
        };
        vec![of(CODECS, "codecs.git"), of(BASE, "base.git")]
    }

    fn resolve(&self, repo: &Repo) -> Result<(Manifest, Externals)> {
        resolve(repo.manifest()?, &self.path("cache"), &self.config())
    }

    fn refused(&self, repo: &Repo) -> String {
        match self.resolve(repo) {
            Ok(_) => panic!("it was taken"),
            Err(error) => format!("{error:#}"),
        }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        // Nobody can write there.
        let cache = self.path("cache");
        if cache.exists() {
            set_modes(&cache, true).unwrap();
        }
    }
}

fn run(folder: &Path, words: &[&str]) -> String {
    let mut git: Command = git(folder);
    for who in ["AUTHOR", "COMMITTER"] {
        git.env(format!("GIT_{who}_NAME"), "a");
        git.env(format!("GIT_{who}_EMAIL"), "a@example.com");
    }
    git.args([
        "-c",
        "commit.gpgSign=false",
        "-c",
        "core.hooksPath=/dev/null",
    ]);
    output(git.args(words)).unwrap()
}

fn external(name: &str, git: &str, rev: &str) -> String {
    format!("[external.{name}]\ngit = \"{git}\"\nrev = \"{rev}\"\npath = \"rattle/{name}\"\n")
}

/// `rbsp` uses `bits` beside it, which uses `base` of another repository. It gives the two commits.
fn chain(world: &World) -> (String, String) {
    let base = world.commit(
        "base",
        &[
            // One that says where its crates are, and more that this `snek` doesn't know.
            ("snek.toml", "crates-dir = \"crates\"\nnew = 1"),
            ("crates/base/snek.toml", "deps = [\"low\"]\n[new]"),
            ("crates/base/src/lib.rt", "// base"),
            ("crates/low/snek.toml", ""),
            ("crates/low/src/lib.rt", "// low"),
        ],
    );
    let mut root = external("base", BASE, &base);
    root = root.replace("rattle/base", "crates/base");
    let codecs = world.commit(
        "codecs",
        &[
            ("snek.toml", &root),
            // Git would write other bytes than the commit has.
            (".gitattributes", "*.rt text eol=crlf ident"),
            ("rattle/rbsp/snek.toml", "deps = [\"bits\"]"),
            ("rattle/rbsp/README.md", "no part"),
            ("rattle/rbsp/src/lib.rt", "// $Id$\n"),
            ("rattle/rbsp/src/lib.rs", "// of the package of its Rust"),
            ("rattle/rbsp/src/fuzz/captures/frame.bin", "fixture"),
            ("rattle/rbsp/proofs/extra.rt", "wrong folder"),
            ("rattle/rbsp/proofs/Lib.antt", "module rbsp"),
            ("rattle/rbsp/proofs/ForTests.antt", "test-only"),
            ("rattle/bits/snek.toml", "deps = [\"base\"]"),
            ("rattle/bits/src/lib.rt", "// bits"),
        ],
    );
    (codecs, base)
}

#[test]
fn a_crate_brings_what_it_uses_in_its_own_repository_and_in_others() {
    let world = World::new();
    let (codecs, base) = chain(&world);
    // The branch goes on, and the commit stays.
    world.commit("codecs", &[("rattle/rbsp/src/lib.rt", "// newer")]);
    let repo = world.ours(&external("rbsp", CODECS, &codecs));
    let (manifest, externals) = world.resolve(&repo).unwrap();
    let all = [
        "external/low",
        "external/base",
        "external/bits",
        "external/rbsp",
        "rattle/p",
    ];
    assert_eq!(manifest.chain("p").unwrap(), all);
    assert_eq!(manifest.crates().collect::<Vec<_>>(), ["rattle/p"]);
    assert_eq!(
        manifest.declared("p").unwrap(),
        ["external/rbsp", "rattle/p"]
    );

    let store = Store::open(&world.path("store"), SystemTime::now()).unwrap();
    let place = externals.place("external/rbsp").unwrap();
    assert_eq!(externals.at(place), Some("external/rbsp"));
    let rbsp = externals
        .read("external/rbsp", Reader::Run(&store))
        .unwrap();
    assert_eq!((&*rbsp.folder, rbsp.name()), ("external/rbsp", "rbsp"));
    let files: Vec<_> = rbsp.files.iter().map(|it| (it.0.as_str(), *it.1)).collect();
    let expected = [
        ("proofs/ForTests.antt", Digest::of(b"test-only")),
        ("proofs/Lib.antt", Digest::of(b"module rbsp")),
        ("src/lib.rt", Digest::of(b"// $Id$\n")),
    ];
    assert_eq!(files, expected);

    // A command finds it below ours, and a look reads the same as a run.
    let crates = Crates {
        repo: &repo,
        manifest: &manifest,
        externals: &externals,
    };
    let asked = [repo.root.join("rattle/p").to_str().unwrap().to_owned()];
    let chains = crates.chains(&asked, Folders::Each).unwrap();
    assert_eq!(chains, [crates.chain("p").unwrap()]);
    assert_eq!(crates.ours(place), Some("external/rbsp"));
    let seen = repo.seen();
    let [run, look] = [Reader::Run(&store), Reader::Look(&seen)].map(|reader| {
        let mut known = crates.read_all(&chains, reader).unwrap();
        assert_eq!(known.len(), all.len());
        crates.read(&chains[0], &mut known, reader).unwrap()
    });
    assert_eq!(run, look);
    let folders: Vec<_> = run.iter().map(|it| it.folder.as_str()).collect();
    assert_eq!(folders[..4], all[..4]);
    assert_eq!(run[3].files, rbsp.files);

    let sources = repo.sources().unwrap().of(&manifest, "p").unwrap();
    let names = sources.lines().filter(|it| is_outside(it));
    let names: BTreeSet<_> = names.map(|it| it.split_once("  ").unwrap().1).collect();
    let mut expected = BTreeSet::new();
    for path in [
        "rattle/bits/snek.toml",
        "rattle/bits/src/lib.rt",
        "rattle/rbsp/proofs/Lib.antt",
        "rattle/rbsp/snek.toml",
        "rattle/rbsp/src/lib.rt",
        "snek.toml",
    ] {
        expected.insert(format!("{codecs}:{path}"));
    }
    for path in [
        "crates/base/snek.toml",
        "crates/base/src/lib.rt",
        "crates/low/snek.toml",
        "crates/low/src/lib.rt",
        "snek.toml",
    ] {
        expected.insert(format!("{base}:{path}"));
    }
    assert_eq!(names, expected.iter().map(String::as_str).collect());

    // Without the repositories, all that was fetched is still there.
    for name in ["codecs.git", "base.git"] {
        fs::remove_dir_all(world.path(name)).unwrap();
    }
    world.resolve(&repo).unwrap();
}

#[test]
fn prune_spares_an_open_external_and_drops_it_after_release() {
    let world = World::new();
    let (codecs, _) = chain(&world);
    let repo = world.ours(&external("rbsp", CODECS, &codecs));
    let (_, externals) = world.resolve(&repo).unwrap();
    let cache = world.path("cache");
    let tree = cache.join("git").join(codecs);
    let prune = || {
        crate::store::collect(
            &cache,
            crate::store::Limits {
                age: std::time::Duration::ZERO,
                size: 0,
            },
            SystemTime::now() + std::time::Duration::from_secs(1),
            false,
        )
        .unwrap()
    };
    prune();
    assert!(tree.is_dir());
    // What never fetches pins it too.
    let roots = ["rattle/p".to_owned()];
    let (_, cached) = resolve_cached(repo.manifest().unwrap(), &cache, &roots).unwrap();
    drop(externals);
    prune();
    assert!(tree.is_dir());
    drop(cached);
    prune();
    assert!(!tree.exists());
}

#[test]
fn a_hyphenated_external_crate_is_normalized() {
    let world = World::new();
    let codecs = world.commit(
        "codecs",
        &[
            ("snek.toml", "crates = [\"rattle/*\"]\n"),
            ("rattle/foo-bar/snek.toml", ""),
            ("rattle/foo-bar/src/lib.rt", "// foo-bar"),
        ],
    );
    let pin = format!(
        "[external.foo_bar]\ngit = \"{CODECS}\"\nrev = \"{codecs}\"\npath = \"rattle/foo-bar\"\n"
    );
    let repo = world.ours_named(&pin, "foo_bar");
    let (manifest, _) = world.resolve(&repo).unwrap();
    assert_eq!(manifest.chain("p").unwrap()[0], "external/foo_bar");
}

#[test]
fn an_edited_or_missing_file_in_the_cache_is_refused() {
    let world = World::new();
    let (codecs, _) = chain(&world);
    let repo = world.ours(&external("rbsp", CODECS, &codecs));
    let (_, externals) = world.resolve(&repo).unwrap();
    let tree = world.path("cache/git").join(&codecs);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for path in ["", ".git", "rattle/rbsp/src/lib.rt"] {
            let mode = fs::metadata(tree.join(path)).unwrap().permissions().mode();
            assert_eq!(mode & 0o222, 0, "{path} can be written to");
        }
    }
    set_modes(&tree, true).unwrap();
    let store = Store::open(&world.path("store"), SystemTime::now()).unwrap();
    for path in [
        "rattle/rbsp/src/lib.rt",
        "rattle/rbsp/proofs/Lib.antt",
        "rattle/bits/snek.toml",
        "snek.toml",
    ] {
        let path = tree.join(path);
        let old = fs::read(&path).unwrap();
        fs::write(&path, "# other").unwrap();
        let refused = world.refused(&repo);
        assert!(refused.contains("isn't what that commit has"), "{refused}");
        assert!(refused.contains("chmod -R u+w"), "{refused}");
        // Opening the cached tree completes a possibly interrupted root freeze.
        set_mode(&tree, 0o755).unwrap();
        fs::remove_file(&path).unwrap();
        let refused = world.refused(&repo);
        assert!(refused.contains("was changed since"), "{refused}");
        set_mode(&tree, 0o755).unwrap();
        fs::write(&path, old).unwrap();
    }
    // Also between when a run looked at it first and when it reads the crate.
    fs::write(tree.join("rattle/rbsp/src/lib.rt"), "// other").unwrap();
    assert!(
        externals
            .read("external/rbsp", Reader::Run(&store))
            .is_err()
    );
}

#[test]
fn what_is_not_there_is_refused() {
    let world = World::new();
    let (codecs, _) = chain(&world);
    let gone = "0123456789012345678901234567890123456789";
    let refused = |text: &str| world.refused(&world.ours(text));
    let said = refused(&external("rbsp", CODECS, gone));
    assert!(said.contains(&format!("can't get {gone}")), "{said}");
    // Nothing half made has the commit's name.
    assert!(!world.path("cache/git").join(gone).exists());
    let said = refused(&external("rbsp", CODECS, &codecs).replace("rattle/", "crates/"));
    assert!(said.contains("has no crates/rbsp/snek.toml"), "{said}");

    let uses = world.commit("codecs", &[("rattle/bits/snek.toml", "deps = [\"no\"]")]);
    let said = refused(&external("rbsp", CODECS, &uses));
    assert!(said.contains("it uses `no`"), "{said}");
    // The other repository's pins are commits too.
    let floats = external("base", BASE, "main").replace("rattle/base", "crates/base");
    let files = [
        ("snek.toml", &*floats),
        ("rattle/bits/snek.toml", "deps = [\"base\"]"),
    ];
    let floats = world.commit("codecs", &files);
    let said = refused(&external("rbsp", CODECS, &floats));
    assert!(said.contains("[external.base] has a `rev`"), "{said}");
}

#[test]
fn an_unused_root_pin_is_not_fetched() {
    let world = World::new();
    let rev = "0123456789012345678901234567890123456789";
    let repo = world.ours(&external("unused", CODECS, rev));
    write(
        &repo.root.join("rattle/p/snek.toml"),
        b"[rs]\nexports = [\"p::f\"]",
    )
    .unwrap();
    let (_, externals) = world.resolve(&repo).unwrap();
    assert!(externals.place("external/unused").is_none());
    assert!(!world.path("cache/git").join(rev).exists());
}

#[test]
fn crates_of_one_name_and_cycles_are_refused() {
    let world = World::new();
    let (codecs, base) = chain(&world);
    let low = |rev: &str| external("low", BASE, rev).replace("rattle/low", "crates/low");
    let rbsp = external("rbsp", CODECS, &codecs);
    // The same crate by two ways is one, and another commit's isn't.
    world
        .resolve(&world.ours(&(rbsp.clone() + &low(&base))))
        .unwrap();
    let newer = world.commit("base", &[]);
    let said = world.refused(&world.ours(&(rbsp.clone() + &low(&newer))));
    assert!(
        said.contains(&newer) && said.contains("are both `low`"),
        "{said}"
    );
    // One of ours has the name of one that only the other repository names.
    let repo = world.ours(&rbsp);
    write(&repo.root.join("rattle/bits/snek.toml"), b"").unwrap();
    let said = world.refused(&repo);
    assert!(said.starts_with("rattle/bits and "), "{said}");
    fs::remove_dir_all(repo.root.join("rattle/bits")).unwrap();
    // Nor can the one that `snek` brings be beside that of another repository, which says what to pin instead.
    let files = [
        ("rattle/bits/snek.toml", "deps = [\"record\"]"),
        ("rattle/record/snek.toml", ""),
    ];
    let records = world.commit("codecs", &files);
    let rbsp = external("rbsp", CODECS, &records);
    let repo = world.ours(&rbsp);
    let uses = "deps = [\"rbsp\", \"record\"]\n[rs]\nexports = [\"p::f\"]";
    write(&repo.root.join("rattle/p/snek.toml"), uses.as_bytes()).unwrap();
    let said = world.refused(&repo);
    let (_, pin) = said.split_once("at the root:\n").expect("a pin");
    let pinned = world.ours(&(rbsp + pin));
    write(&pinned.root.join("rattle/p/snek.toml"), uses.as_bytes()).unwrap();
    world.resolve(&pinned).unwrap();

    let cycle = world.commit("codecs", &[("rattle/bits/snek.toml", "deps = [\"rbsp\"]")]);
    let said = world.refused(&world.ours(&external("rbsp", CODECS, &cycle)));
    assert!(said.starts_with("these crates use each other"), "{said}");
    // One that is beside it and elsewhere.
    let files = [
        ("rattle/bits/snek.toml", "deps = [\"base\"]"),
        ("rattle/base/snek.toml", ""),
    ];
    let both = world.commit("codecs", &files);
    let said = world.refused(&world.ours(&external("rbsp", CODECS, &both)));
    assert!(said.contains("`base` is both"), "{said}");
}

/// So that no repository has to copy `record`, or to pin ours for it.
#[test]
fn a_crate_elsewhere_can_use_what_snek_brings() {
    let world = World::new();
    let files = [
        ("snek.toml", ""),
        // A host that gets nothing of that repository can't know that it is `model-only`.
        (
            "rattle/rbsp/snek.toml",
            "deps = [\"record\"]\nmodel-only = true",
        ),
        ("rattle/rbsp/src/lib.rt", "// rbsp"),
    ];
    let codecs = world.commit("codecs", &files);
    let repo = world.ours(&external("rbsp", CODECS, &codecs));
    let sources = |manifest: &Manifest| repo.sources().unwrap().of(manifest, "p").unwrap();
    let stale =
        |manifest: &Manifest| is_stale(&repo, manifest, &mut repo.sources().unwrap(), "p").unwrap();
    let file = repo.folder("p/mir").join(SOURCES_FILE);
    let check = |line: &str| {
        let (whole, _) = world.resolve(&repo).unwrap();
        assert_eq!(
            whole.chain("p").unwrap(),
            ["rattle/record", "external/rbsp", "rattle/p"]
        );
        let text = sources(&whole);
        assert!(text.contains(line), "{text}");
        write(&file, text.as_bytes()).unwrap();
        // Also on a host that gets nothing of that repository.
        assert!(!stale(&whole) && !stale(&repo.manifest().unwrap()));
        // Of another `record`, or of a part of it.
        let at = text.find("  rattle/record/").unwrap();
        let other = format!("{}0{}", &text[..at - 1], &text[at..]);
        let other = if other == text {
            format!("{}1{}", &text[..at - 1], &text[at..])
        } else {
            other
        };
        let start = text[..at].rfind('\n').unwrap() + 1;
        let end = at + text[at..].find('\n').unwrap() + 1;
        let part = format!("{}{}", &text[..start], &text[end..]);
        for old in [other, part] {
            write(&file, old.as_bytes()).unwrap();
            assert!(stale(&whole) && stale(&repo.manifest().unwrap()));
        }
    };
    check("  rattle/record/src/calls.rt\n");

    // Ours goes first, for both.
    write(&repo.folder("record/snek.toml"), b"").unwrap();
    write(&repo.folder("record/src/lib.rt"), b"// ours").unwrap();
    write(&repo.folder("record/src/more.rt"), b"").unwrap();
    check(&format!(
        "{}  rattle/record/src/lib.rt\n",
        Digest::of(b"// ours")
    ));
}

/// Hosts that prove nothing look only at the commits, and get no repository.
#[test]
fn mir_of_other_commits_is_stale_without_a_fetch() {
    let world = World::new();
    let (codecs, _) = chain(&world);
    let repo = world.ours(&external("rbsp", CODECS, &codecs));
    let (whole, _) = world.resolve(&repo).unwrap();
    let place = repo.root.join("rattle/p/mir").join(SOURCES_FILE);
    let sources = repo.sources().unwrap().of(&whole, "p").unwrap();
    write(&place, sources.as_bytes()).unwrap();
    let stale =
        |manifest: &Manifest| is_stale(&repo, manifest, &mut repo.sources().unwrap(), "p").unwrap();
    let here = || repo.manifest().unwrap();
    assert!(!stale(&whole) && !stale(&here()));

    // A line that isn't there, of what `p` uses itself, of what that uses, and of `p`.
    for (name, is_seen) in [
        (format!("{codecs}:rattle/rbsp/snek.toml"), true),
        (format!("{codecs}:rattle/bits/src/lib.rt"), false),
        ("rattle/p/src/main.rt".to_owned(), true),
    ] {
        let lines = sources.split_inclusive('\n');
        let less: String = lines
            .filter(|it| it.trim_end().split("  ").nth(1) != Some(&name))
            .collect();
        assert_ne!(less, sources);
        write(&place, less.as_bytes()).unwrap();
        assert!(stale(&whole), "{name}");
        // `rpkg.sha256` has the hash of this file, by which `snek fetch` sees any edit of it.
        assert_eq!(stale(&here()), is_seen, "{name}");
    }
    write(&place, sources.as_bytes()).unwrap();

    // Another commit, though it has the same files.
    let newer = world.commit("codecs", &[]);
    world.ours(&external("rbsp", CODECS, &newer));
    assert!(stale(&here()) && stale(&world.resolve(&repo).unwrap().0));
    // And none.
    world.ours("");
    write(
        &repo.root.join("rattle/p/snek.toml"),
        b"[rs]\nexports = [\"p::f\"]",
    )
    .unwrap();
    assert!(stale(&here()));
}

#[test]
fn what_a_killed_fetch_left_is_replaced() {
    let world = World::new();
    let (codecs, _) = chain(&world);
    let part = world.path("cache/git").join(format!("{codecs}.part"));
    write(&part.join("rattle/old"), b"").unwrap();
    set_modes(&part, false).unwrap();
    world
        .resolve(&world.ours(&external("rbsp", CODECS, &codecs)))
        .unwrap();
    assert!(!part.exists());
}

#[test]
fn a_blob_has_the_name_that_git_gives_it() {
    assert_eq!(blob_of(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
}

#[test]
fn what_never_fetches_still_checks_the_cache() {
    let world = World::new();
    let rev = world.commit(
        "codecs",
        &[
            ("snek.toml", ""),
            ("rattle/rbsp/snek.toml", ""),
            ("rattle/rbsp/src/lib.rt", "// rbsp"),
        ],
    );
    let repo = world.ours(&external("rbsp", CODECS, &rev));
    let cache = world.path("cache");
    let cached = || {
        let roots = ["rattle/p".to_owned()];
        resolve_cached(repo.manifest().unwrap(), &cache, &roots).map(|it| it.1)
    };
    let refused = || cached().err().map(|it| format!("{it:#}")).unwrap();
    assert!(refused().contains("run `snek fetch --sources`"));
    assert!(!cache.exists());

    world.resolve(&repo).unwrap();
    let files = cached().unwrap().files("external/rbsp").unwrap();
    assert!(files.contains_key("src/lib.rt"));

    let folder = cache.join("git").join(&rev);
    set_modes(&folder, true).unwrap();
    fs::write(folder.join("rattle/rbsp/src/lib.rt"), "changed").unwrap();
    assert!(refused().contains("isn't what that commit has"));
}

#[test]
fn resolve_for_fetches_only_requested_roots() {
    let world = World::new();
    let codecs_rev = world.commit(
        "codecs",
        &[
            ("snek.toml", ""),
            ("rattle/rbsp/snek.toml", ""),
            ("rattle/rbsp/src/lib.rt", "// rbsp"),
        ],
    );
    let base_rev = world.commit(
        "base",
        &[
            ("snek.toml", ""),
            ("rattle/other/snek.toml", ""),
            ("rattle/other/src/lib.rt", "// other"),
        ],
    );
    let pins = format!(
        "{}\n{}",
        external("rbsp", CODECS, &codecs_rev),
        external("other", BASE, &base_rev)
    );
    let repo = world.ours(&pins);
    write(
        &repo.root.join("rattle/q/snek.toml"),
        b"deps = [\"other\"]\n[rs]\nexports = [\"q::g\"]",
    )
    .unwrap();
    write(&repo.root.join("rattle/q/src/main.rt"), b"fn main() {}").unwrap();

    let cache = world.path("cache");
    resolve_for(
        repo.manifest().unwrap(),
        &cache,
        &["rattle/p".to_owned()],
        &world.config(),
    )
    .unwrap();
    assert!(cache.join("git").join(&codecs_rev).exists());
    assert!(!cache.join("git").join(&base_rev).exists());
}

/// Nobody can rename the key in a commit from before it had this name.
#[test]
fn a_commit_can_have_the_old_name_of_the_crates_folder() {
    let world = World::new();
    let at = |root: &str| {
        let codecs = world.commit(
            "codecs",
            &[
                ("snek.toml", root),
                ("crates/rbsp/snek.toml", "deps = [\"bits\"]"),
                ("crates/rbsp/src/lib.rt", "// rbsp"),
                ("crates/bits/snek.toml", ""),
                ("crates/bits/src/lib.rt", "// bits"),
            ],
        );
        let pin = external("rbsp", CODECS, &codecs);
        world.ours(&pin.replace("rattle/rbsp", "crates/rbsp"))
    };
    let (manifest, _) = world.resolve(&at("crates_dir = \"crates\"")).unwrap();
    assert!(manifest.declared("external/bits").is_some());
    for root in [
        "crates = ['crates/rbsp', 'crates/bits*bits']",
        "crates-dir = 'crates'\nskipped = ['bits']",
    ] {
        let error = world.refused(&at(root));
        assert!(error.contains("it uses `bits`"), "{error}");
    }
    let error = world.refused(&at("crates_dir = \"crates\"\ncrates-dir = \"crates\""));
    assert!(
        error.contains("both `crates-dir` and `crates_dir`"),
        "{error}"
    );
}
