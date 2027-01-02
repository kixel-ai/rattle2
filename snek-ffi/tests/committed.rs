//! That Git has what `snek ffi` would write now: the lock of each library that has one, and what the C and C++ headers of the crate
//! of examples declare, for a review to read. Both need the crates' MIR, which `just fetch` gets.

#[path = "../replay/by_language.rs"]
mod by_language;
#[path = "../replay/refused.rs"]
mod refused;

use snek_ffi::glue;
use snek_ffi::go;
use snek_ffi::lock::{FILE, Language, Lock};
use snek_ffi::native;
use snek_ffi::python;
use snek_ffi::rattle::names::Names;
use snek_ffi::{Caller, Library};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Each folder below this one that has a lock.
fn locked(folder: &Path, found: &mut Vec<PathBuf>) {
    if folder.join(FILE).exists() {
        found.push(folder.to_path_buf());
    }
    for it in fs::read_dir(folder).expect("a folder") {
        let it = it.expect("an entry").path();
        if it.is_dir() && it.file_name().is_none_or(|it| it != "mir") {
            locked(&it, found);
        }
    }
}

#[test]
fn locks() {
    let mut folders = Vec::new();
    locked(Path::new("../rattle"), &mut folders);
    assert!(!folders.is_empty());
    // A library of several crates.
    assert!(Path::new("../ffi").join(FILE).exists());
    folders.push("../ffi".into());
    for folder in folders {
        let lock = Lock::of(&folder, &Language::ALL).unwrap_or_else(|error| panic!("{error}"));
        let committed = fs::read_to_string(folder.join(FILE)).expect("the lock");
        assert!(
            committed == lock.text().expect("a text"),
            "{} isn't of this MIR: run `snek ffi {} --lang c --lock`",
            folder.join(FILE).display(),
            folder.file_name().unwrap_or_default().display()
        );
    }
}

fn boundary(caller: Caller, put_back: Option<&str>) -> Result<Library, String> {
    snek_ffi::read_with(Path::new("../rattle/boundary"), caller, put_back)
}

/// Each shape that no crate of ours needs is refused by its name, with the MIR of a function that has it.
#[test]
fn shapes_that_no_language_gets() {
    for (path, why) in refused::REFUSED {
        let error = boundary(Caller::Python, Some(path)).err();
        let error = error.unwrap_or_else(|| panic!("{path} isn't refused"));
        assert!(error.contains(why), "{path}: {error}");
    }
}

/// The generators refuse what `snek.toml` says that they have no way to write, each by its name.
#[test]
fn shapes_that_one_caller_does_not_get() {
    let mut names = Names::default();
    for it in ["boundary", "clock", "codec", "parcel"] {
        let folder = Path::new("../rattle").join(it);
        names.add(it, &folder).expect("a library");
    }
    let folder = Path::new("../rattle/boundary");
    for caller in [Caller::C, Caller::Python] {
        let all = snek_ffi::refused(folder, caller).expect("a list");
        let write = |put_back| {
            let library = boundary(caller, put_back)?;
            match caller {
                Caller::C => snek_ffi::crossing(&library, &names),
                Caller::Python => python::crossing(&library, &names),
                Caller::Kotlin => snek_ffi::kotlin::crossing(&library, &names),
                Caller::JavaScript => native::crossing(&library, &names),
            }
        };
        assert!(write(None).is_ok(), "{:?}", write(None).err());
        let own = all
            .iter()
            .filter(|it| refused::REFUSED.iter().all(|(path, _)| path != it));
        // A language gets this one, but nobody has a `Loan` then.
        for path in own.filter(|it| *it != "boundary::owned::returned") {
            let error = write(Some(path.as_str())).err();
            let error = error.unwrap_or_else(|| panic!("{path} isn't refused"));
            let why = path.rsplit("::").next().unwrap_or_default();
            assert!(error.contains(why), "{path}: {error}");
        }
    }
}

/// After a fork no thread is left to give a lock back. So each function that CPython calls asks for one before it does anything else.
#[test]
fn python_checks_for_a_fork_first() {
    let library = snek_ffi::read(Path::new("../rattle/waits"), Caller::Python);
    let library = library.unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(library.api.async_functions.len(), 3);
    let mut names = Names::default();
    names
        .add("waits", Path::new("../rattle/waits"))
        .expect("a library");
    let files = python::crossing(&library, &names).expect("the glue");
    let text = |path: &str| {
        let found = files.iter().find(|it| it.0 == format!("waits_py/{path}"));
        found.map(|it| it.1.as_str()).expect(path)
    };
    // They make the classes of an import, and what `tasks` has asks by itself: it has no call to refuse at the end of a process.
    let others = ["module::execute", "tasks::cancel", "tasks::shutdown"];
    let mut count = 0;
    for line in text("snek.toml").lines() {
        let Some(path) = line.strip_prefix("\"waits_py::") else {
            continue;
        };
        let path = path.split('"').next().unwrap_or_default();
        if others.contains(&path) {
            continue;
        }
        let (module, name) = path.split_once("::").expect("a module");
        let source = text(&format!("src/{module}.rt"));
        let first = |start: String| {
            let (_, body) = source.split_once(&start)?.1.split_once("{\n")?;
            body.lines().next().map(str::trim)
        };
        let mut found = first(format!("\npub fn {name}(")).expect(path);
        if found == format!("hashed({name}_of(python, this))") {
            found = first(format!("\nfn {name}_of(")).expect(path);
        }
        let checks = ["check(python)", "tasks::forked()"];
        assert!(
            checks.iter().any(|it| found.contains(it)),
            "{path}: {found}"
        );
        count += 1;
    }
    assert!(count > 40, "only {count}");
}

/// Go refuses what it has no binding for by its name too, and nothing else of all shapes.
#[test]
fn shapes_that_go_refuses() {
    let library = boundary(Caller::C, None).unwrap_or_else(|error| panic!("{error}"));
    let refused: Vec<&str> = (by_language::refused_by("go").iter().copied())
        .filter(|it| it.starts_with("boundary::"))
        .collect();
    let error = go::files_without(&library, &refused).err();
    assert!(error.is_none(), "{error:?}");
    for path in &refused {
        let others: Vec<&str> = refused.iter().copied().filter(|it| it != path).collect();
        let error = go::files_without(&library, &others).err();
        let error = error.unwrap_or_else(|| panic!("{path} isn't refused in Go"));
        assert!(error.contains(path), "{path}: {error}");
    }
}

/// Each shape that JavaScript has no binding for is refused by its function.
#[test]
fn shapes_that_javascript_refuses() {
    let library = boundary(Caller::JavaScript, None).unwrap_or_else(|error| panic!("{error}"));
    let error = native::node(&library).expect_err("a refusal");
    for (function, why) in [
        ("Sample::raise", "it changes a plain value in place"),
        ("Message::new", "it has an array"),
        ("count_if", "it takes a callback"),
        ("reverse", "it changes a list of JavaScript's in place"),
        (
            "after",
            "it borrows a list of other than bytes from JavaScript",
        ),
        ("joined", "it takes a borrow in another value"),
    ] {
        let line = format!("no native binding for boundary::{function}: {why}");
        assert!(error.lines().any(|it| it == line), "{line}\n{error}");
    }
}

fn snek_cache_dir() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .filter(|it| !it.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(std::env::home_dir()?.join(".cache")))
        .expect("neither HOME nor XDG_CACHE_HOME is set")
        .join("snek")
}

/// Reads commit-verified `.rt` sources of a pinned `[external]` crate from `~/.cache/snek/git/<rev>`.
fn verified_external_files(
    folder: &Path,
    rev: &str,
    crate_path: &str,
) -> BTreeMap<String, Vec<u8>> {
    let git = |args: &[&str]| {
        let mut cmd = Command::new("git");
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
            cmd.env_remove(name);
        }
        let out = cmd
            .current_dir(folder)
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_ALLOW_PROTOCOL", "")
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .output()
            .expect("git");
        assert!(
            out.status.success(),
            "git {} in {} failed: {}",
            args.join(" "),
            folder.display(),
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };
    let commit = String::from_utf8(git(&[
        "rev-parse",
        "--verify",
        &format!("{rev}^{{commit}}"),
    ]))
    .expect("utf-8 commit");
    assert_eq!(
        commit.trim(),
        rev,
        "unexpected commit in {}",
        folder.display()
    );
    let tree = git(&["ls-tree", "-r", "-z", rev, "--", crate_path]);
    let mut files = BTreeMap::new();
    for entry in tree.split(|b| *b == 0).filter(|it| !it.is_empty()) {
        let tab = entry.iter().position(|b| *b == b'\t').expect("ls-tree tab");
        let meta = std::str::from_utf8(&entry[..tab]).expect("utf-8 meta");
        let path = std::str::from_utf8(&entry[tab + 1..]).expect("utf-8 path");
        let mut parts = meta.split_whitespace();
        let _mode = parts.next().expect("mode");
        let kind = parts.next().expect("kind");
        let blob = parts.next().expect("blob");
        if kind != "blob" {
            continue;
        }
        let Some(inside) = path
            .strip_prefix(crate_path)
            .and_then(|it| it.strip_prefix('/'))
            .filter(|it| snek_manifest::is_rattle_part(it))
        else {
            continue;
        };
        let whole = folder.join(path);
        let meta = fs::symlink_metadata(&whole).expect("file metadata");
        assert!(meta.is_file(), "{} is no file", whole.display());
        let bytes = fs::read(&whole).expect("read cached file");
        let mut hash_cmd = Command::new("git");
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
            hash_cmd.env_remove(name);
        }
        let mut child = hash_cmd
            .current_dir(folder)
            .args(["-c", "core.hooksPath=/dev/null", "hash-object", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("git hash-object");
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(&bytes)
            .expect("write stdin");
        let hashed = child.wait_with_output().expect("wait hash-object");
        assert!(hashed.status.success(), "git hash-object failed");
        let got = String::from_utf8(hashed.stdout).expect("utf-8 hash");
        assert_eq!(
            got.trim(),
            blob,
            "{path} in {} does not match commit {rev}",
            folder.display()
        );
        files.insert(inside.to_owned(), bytes);
    }
    files
}

/// The crates in rattle/ that have a library for others, with those below them, plus any cached
/// `[external]` crates verified against their pinned commits.
fn all_names() -> Names {
    let mut names = Names::default();
    let mut left = vec![PathBuf::from("../rattle")];
    while let Some(folder) = left.pop() {
        for it in fs::read_dir(folder).expect("a folder") {
            let it = it.expect("an entry").path();
            if it.join("src/lib.rt").exists() {
                let name = it.file_name().and_then(|it| it.to_str());
                names.add(name.expect("a name"), &it).expect("a library");
            } else if it.is_dir() && !it.join("src").exists() {
                left.push(it);
            }
        }
    }
    #[derive(serde::Deserialize)]
    struct RootExternal {
        #[serde(default)]
        external: BTreeMap<String, snek_manifest::External>,
    }
    let root_toml = fs::read_to_string("../snek.toml").expect("root snek.toml");
    let root: RootExternal = toml::from_str(&root_toml).expect("parse root snek.toml");
    let git_cache = snek_cache_dir().join("git");
    for (name, ext) in root.external {
        let folder = git_cache.join(&ext.rev);
        if folder.exists() {
            let files = verified_external_files(&folder, &ext.rev, &ext.path);
            names.add_files(&name, &files).expect("external library");
        } else {
            names.add_outside(&name);
        }
    }
    names
}

/// The functions that Rattle proves for C, CPython, JNI and Node-API are what `snek ffi` writes now, and no body has an `unsafe`: what each of the runtime's types
/// promises then holds, whatever is written here. For Node-API it is two, which say how long what an import gives is there, as an import
/// has no name for that.
///
/// Git has only manifests, axioms and MIR ledgers of generated glue crates.
#[test]
fn glue() {
    let names = all_names();
    let all = [
        ("rattle/boundary", &[Caller::C, Caller::Python][..]),
        (
            "rattle/courier",
            &[
                Caller::C,
                Caller::Python,
                Caller::JavaScript,
                Caller::Kotlin,
            ],
        ),
        ("rattle/kept", &[Caller::C, Caller::JavaScript]),
        ("rattle/lent", &[Caller::C]),
        (
            "rattle/slab",
            &[
                Caller::C,
                Caller::Python,
                Caller::JavaScript,
                Caller::Kotlin,
            ],
        ),
        ("rattle/waits", &[Caller::Python]),
        ("rattle/moq_track", &[Caller::Kotlin]),
        ("snek-ffi/kotlin/gates", &[Caller::Kotlin]),
        ("snek-ffi/javascript/tasks", &[Caller::JavaScript]),
        (
            "rattle/moq_wire",
            &[
                Caller::C,
                Caller::Python,
                Caller::JavaScript,
                Caller::Kotlin,
            ],
        ),
        ("ffi", &[Caller::C, Caller::Python, Caller::Kotlin]),
        ("snek-ffi/replay/sessions", &[Caller::C]),
    ];
    // Each takes seconds.
    let marked = std::thread::scope(|scope| {
        let mut jobs = Vec::new();
        for (given, callers) in all {
            for caller in callers {
                let names = &names;
                let job = scope.spawn(move || glue_of(names, given, *caller));
                jobs.push(job);
            }
        }
        let mut marked = BTreeSet::new();
        for job in jobs {
            let crates = job
                .join()
                .unwrap_or_else(|why| std::panic::resume_unwind(why));
            marked.extend(crates);
        }
        marked
    });
    // A crate with the mark that isn't above would have no such test.
    let mut found = BTreeSet::new();
    for it in fs::read_dir("../rattle").expect("a folder") {
        let it = it.expect("an entry");
        let manifest = fs::read_to_string(it.path().join("snek.toml"));
        if manifest.is_ok_and(|it| glue::is_marked(&it)) {
            found.insert(it.file_name().into_string().expect("a name"));
        }
    }
    assert_eq!(found, marked);
}

/// Compares the crates of one library for one caller with what Git has, and gives their names.
fn glue_of(names: &Names, given: &str, caller: Caller) -> BTreeSet<String> {
    let library = snek_ffi::read(&Path::new("..").join(given), caller)
        .unwrap_or_else(|error| panic!("{error}"));
    let own = glue::crate_of(&library.name, caller);
    let files = glue::crossing(&library, names, caller);
    let mut files = files.unwrap_or_else(|error| panic!("{error}"));
    let given = given.trim_start_matches("rattle/");
    glue::mark(&mut files, given, caller);
    let hint = format!(
        "run `snek ffi {given} --lang {}`, then `just mir --upload {own}`",
        caller.word()
    );
    for (path, text) in &files {
        if !glue::is_source(path) {
            assert!(
                fs::read_to_string(Path::new("../rattle").join(path)).is_ok_and(|it| it == *text),
                "rattle/{path} isn't what is written now: {hint}",
            );
        }
        if !glue::is_source(path) {
            continue;
        }
        // CPython's own functions, or Node-API's, take the place of these, and `mir2llvm` refuses what only they may call.
        if !path.ends_with("/models.rt") {
            forges_nothing(&own, path, text);
        }
    }
    let sources = Path::new("../rattle").join(&own).join("mir/sources.sha256");
    let sources = fs::read_to_string(sources).expect("the hashes of what was proven");
    let differ = glue::unattested(&files, &sources, "rattle");
    assert!(
        differ.is_empty(),
        "the MIR of {own} is of other files than are written now: {hint}\n{differ:?}"
    );
    left_over(&files);
    let crates = files.iter().filter_map(|it| it.0.split('/').next());
    crates.map(str::to_owned).collect()
}

/// Git has no file of these crates that nothing writes any more, or, unless it has them whole, any that Rattle sees.
fn left_over(files: &snek_ffi::Files) {
    let crates: BTreeSet<_> = files
        .iter()
        .filter_map(|it| it.0.split('/').next())
        .collect();
    for own in crates {
        for part in ["src", "specs", "lemmas", "proofs"] {
            let folder = Path::new("../rattle").join(own).join(part);
            let Ok(entries) = fs::read_dir(&folder) else {
                continue;
            };
            for it in entries {
                let path = it.expect("an entry").path();
                let is_written =
                    |(it, _): &(String, String)| path == Path::new("../rattle").join(it);
                assert!(
                    files.iter().any(is_written),
                    "{} is left over",
                    path.display()
                );
            }
        }
    }
}

/// No body of this source has an `unsafe`.
fn forges_nothing(own: &str, path: &str, text: &str) {
    for (number, line) in text.lines().enumerate() {
        let is_said = [
            "pub unsafe fn ",
            "#[unsafe(defines(",
            "unsafe extern \"Rattle\" {",
        ]
        .iter()
        .any(|it| line.starts_with(it));
        let code = line.split("//").next().unwrap_or_default();
        // The declaration of an import has no body.
        let is_said = is_said
            || (line.starts_with("    pub unsafe fn ") && line.ends_with(';'))
            || ["value(env, js)", "store(env, it)"]
                .iter()
                .any(|it| code.trim() == format!("unsafe {{ {own}_raw::{it} }}"));
        assert!(
            is_said || !code.contains("unsafe"),
            "{path}:{} may forge what the types promise",
            number + 1
        );
    }
}

#[test]
fn surface() {
    let library = boundary(Caller::C, None).unwrap_or_else(|error| panic!("{error}"));
    let outlines = [
        ("c", "h", library.outline()),
        ("cpp", "hpp", snek_ffi::cpp::outline(&library)),
    ];
    for (language, extension, outline) in outlines {
        let file = format!("surface/boundary.{extension}");
        let committed = fs::read_to_string(&file).expect("the surface");
        assert!(
            committed == outline.expect("an outline"),
            "snek-ffi/{file} isn't what {language} gets now: run \
             `cargo run -p snek-ffi --example replay -- --outline {language} rattle/boundary >snek-ffi/{file}`"
        );
    }
}

/// The leaf facts of real functions, as `(no_foreign_callback, no_block)`.
#[test]
fn leaves() {
    let library = boundary(Caller::C, None).unwrap_or_else(|error| panic!("{error}"));
    let expected = [
        ("mask", (true, true), "it only computes"),
        ("Journal::push", (true, false), "it allocates"),
        (
            "Vault::deposit",
            (false, false),
            "it takes a lock, so nothing proves that it ends",
        ),
        ("remaining", (false, false), "a stand-in has the clock"),
        ("count_if", (false, false), "it calls back"),
        (
            "halvings",
            (false, false),
            "Rattle doesn't know that it always ends",
        ),
    ];
    for (name, facts, why) in expected {
        let mut all = library.api.all().map(|(_, it)| it);
        let it = all.find(|it| it.path[1..].join("::") == name).expect(name);
        assert_eq!(
            (it.no_foreign_callback, it.no_block),
            facts,
            "{name}: {why}"
        );
    }
}
