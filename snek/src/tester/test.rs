use super::passes::{DECIDING, cargo_configs, settings};
use super::*;
use crate::unix::{Signal, kill_process};
use snek::testing::cargo::{Built, Message};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::Read;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// A checkout with the crate `low`, whose Rust `mir2rs` would write, and `app`, which uses it.
fn checkout() -> (TempDir, PathBuf) {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap().join("checkout");
    let package = |name: &str, more: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n{more}")
    };
    let snek = format!(
        "targets = [\"host\"]\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\nhosts = {{}}\n[upstream]\n",
        "0".repeat(40)
    );
    let lock = "version = 4\n[[package]]\nname = \"app\"\nversion = \"0.0.0\"\ndependencies = [\"low\", \"serde\"]\n\
                [[package]]\nname = \"low\"\nversion = \"0.0.0\"\n\
                [[package]]\nname = \"mir2rs\"\nversion = \"0.0.0\"\n\
                [[package]]\nname = \"serde\"\nversion = \"0.0.0\"\n";
    for (path, text) in [
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"app\", \"generated/low\", \"mir2rs\"]\nexclude = [\".tmp\", \"external\"]\nresolver = \"3\"\n[workspace.dependencies]\n",
        ),
        ("Cargo.lock", lock),
        ("snek.toml", &snek),
        (
            "app/Cargo.toml",
            &package(
                "app",
                "[dependencies]\nlow = { path = \"../generated/low\" }\nserde = { path = \"../external/serde\" }\n",
            ),
        ),
        ("app/src/lib.rs", ""),
        ("app/tests/app.rs", ""),
        ("generated/build.rs", ""),
        ("generated/lib.rs", ""),
        ("generated/low/Cargo.toml", &package("low", "")),
        ("generated/low/src/lib.rs", ""),
        ("external/serde/Cargo.toml", &package("serde", "")),
        ("external/serde/src/lib.rs", ""),
        ("mir2rs/Cargo.toml", &package("mir2rs", "")),
        ("mir2rs/build.rs", ""),
        ("mir2rs/src/cache.rs", ""),
        ("mir2rs/src/config.rs", ""),
        ("mir2rs-rt/src/wasm.rs", ""),
        ("mir2rs/src/lib.rs", ""),
        ("rattle-ir/src/proof.rs", ""),
        ("rattle-lower/src/library.rs", ""),
        ("snek-manifest/src/lib.rs", ""),
        ("rattle/low/snek.toml", "[rs]\nexports = ['p::f']\n"),
        ("rattle/low/mir/calls.txt", "1"),
        ("README.md", ""),
    ] {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let git = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root)
        .status();
    assert!(git.unwrap().success());
    (folder, root)
}

/// As if `mir2rs` wrote this for `low`.
fn written(text: &str) -> Written {
    let digests = [("low".to_owned(), Digest::of(text.as_bytes()))].into();
    Written {
        digests,
        ..Written::default()
    }
}

struct Keys {
    processes: std::sync::Arc<Processes>,
    root: PathBuf,
    home: PathBuf,
    rustc: &'static str,
    rust: &'static str,
    target: Target,
}

impl Keys {
    fn passes(&self, checkout: &Checkout) -> Passes {
        let folder = self.home.join("passes");
        Passes::new(
            folder,
            false,
            checkout,
            &self.processes,
            self.rustc,
            Vec::new(),
        )
        .unwrap()
    }

    fn open(&self) -> Checkout {
        Checkout::open(&Repo::at(self.root.clone()).unwrap(), &self.processes, None).unwrap()
    }

    fn of(&self, name: &str) -> Digest {
        let checkout = self.open();
        let passes = self.passes(&checkout);
        let how = passes.of_target(&self.target);
        passes
            .of_crate(&checkout, name, &written(self.rust), &how, &[])
            .unwrap()
    }
}

fn target(name: &str) -> Target {
    let host = Host {
        arch: "x86_64",
        os: "linux",
        triple: "x86_64-unknown-linux-gnu".to_owned(),
        has_aarch32: false,
        has_simd128: true,
    };
    named(&host, name).unwrap()
}

fn processes(more: &[(&str, &Path)]) -> std::sync::Arc<Processes> {
    let mut environment = inherited();
    environment.extend(more.iter().map(|it| (it.0.into(), it.1.into())));
    Processes::new(environment, || {}).unwrap()
}

/// A key that lacks something takes a pass that never was, which no other test would see.
#[test]
fn all_that_a_test_depends_on_is_in_its_key() {
    let (folder, root) = checkout();
    let home = folder.path().join("home");
    let mut keys = Keys {
        processes: processes(&[("CARGO_HOME", &home)]),
        root: root.clone(),
        home: home.clone(),
        rustc: "rustc 1",
        rust: "fn f() {}",
        target: target("debug"),
    };
    let (mut app, low) = (keys.of("app"), keys.of("low"));
    assert_eq!(
        (keys.of("app"), keys.of("low")),
        (app, low),
        "nothing changed"
    );
    assert_ne!(app, low);
    // What neither reads.
    for file in ["README.md", "mir2rs/src/lib.rs", "app/run.sh"] {
        fs::write(root.join(file), "changed").unwrap();
        assert_eq!(keys.of("app"), app, "{file}");
    }
    let mut changed = |keys: &Keys, what: &str| {
        let now = keys.of("app");
        assert_ne!(now, app, "{what}");
        app = now;
    };
    for file in [
        "app/src/lib.rs",
        "app/tests/app.rs",
        "app/src/new.rs",
        "generated/low/src/lib.rs",
        "generated/build.rs",
        "mir2rs/build.rs",
        "mir2rs/src/cache.rs",
        "mir2rs-rt/src/wasm.rs",
        "rattle-lower/src/library.rs",
        "snek-manifest/src/lib.rs",
        "rattle/low/mir/calls.txt",
    ] {
        fs::write(root.join(file), "// changed").unwrap();
        changed(&keys, file);
    }
    fs::rename(root.join("app/src/new.rs"), root.join("app/src/other.rs")).unwrap();
    changed(&keys, "a file's name");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        manifest + "[profile.dev]\nopt-level = 1\n",
    )
    .unwrap();
    changed(&keys, "a profile");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("config.toml"), "[build]\n").unwrap();
    changed(&keys, "Cargo's settings");
    keys.rustc = "rustc 2";
    changed(&keys, "rustc");
    keys.rust = "fn g() {}";
    changed(&keys, "what mir2rs writes");
    for name in ["release", "asan"] {
        keys.target = target(name);
        changed(&keys, name);
    }
    keys.processes = processes(&[("CARGO_HOME", &home), ("RUSTFLAGS", Path::new("-O"))]);
    changed(&keys, "a variable");
    // Replacing a tool in place also invalidates the key.
    let tools = folder.path().join("tools");
    fs::create_dir(&tools).unwrap();
    let tool = tools.join("wasmtime");
    fs::write(&tool, "#!/bin/sh\necho version1\n").unwrap();
    crate::store::set_mode(&tool, 0o755).unwrap();
    let path = std::env::var_os("PATH").unwrap();
    let all = std::env::join_paths([tools].into_iter().chain(std::env::split_paths(&path)));
    keys.processes = processes(&[
        ("CARGO_HOME", &home),
        ("RUSTFLAGS", Path::new("-O")),
        ("PATH", Path::new(&all.unwrap())),
    ]);
    changed(&keys, "a tool");
    fs::write(&tool, "#!/bin/sh\necho version2\n").unwrap();
    changed(&keys, "new version at the same path");
}

/// Otherwise each host, and each run with fewer of them, would interpret all crates again.
#[test]
fn how_many_interpreters_run_is_in_no_key() {
    let (folder, root) = checkout();
    let home = folder.path().join("home");
    let of = |jobs: &str| {
        let count = Path::new(jobs);
        let keys = Keys {
            processes: processes(&[
                ("CARGO_HOME", &home),
                ("SNEK_JOBS", count),
                ("SNEK_MIRI_JOBS", count),
                ("CARGO_BUILD_JOBS", count),
                ("QUEST_WORKERS", count),
                ("NEXTEST_TEST_THREADS", count),
            ]),
            root: root.clone(),
            home: home.clone(),
            rustc: "rustc 1",
            rust: "fn f() {}",
            target: target("miri"),
        };
        keys.of("app")
    };
    assert_eq!(of("1"), of("128"));
    // Its text is in the key of each pass too.
    let config = Repo::find().unwrap().root.join(".config/nextest.toml");
    let config: toml::Table = toml::from_str(&fs::read_to_string(config).unwrap()).unwrap();
    for (name, profile) in config["profile"].as_table().unwrap() {
        assert!(profile.get("test-threads").is_none(), "{name}");
    }
}

/// Makes the [`checkout`] one of another repository, whose crates have their Cargo packages beside their `snek.toml`, and
/// whose root has only the `members` that Cargo needs.
fn external() -> (TempDir, PathBuf) {
    let (folder, root) = checkout();
    for it in [
        "mir2rs",
        "rattle-ir",
        "rattle-lower",
        "snek-manifest",
        "generated",
    ] {
        fs::remove_dir_all(root.join(it)).unwrap();
    }
    let edit = |path: &str, from: &str, to: &str| {
        let text = fs::read_to_string(root.join(path)).unwrap();
        assert!(text.contains(from), "{path}");
        fs::write(root.join(path), text.replace(from, to)).unwrap();
    };
    edit("app/Cargo.toml", "../generated/low", "../rattle/low");
    edit(
        "Cargo.lock",
        "[[package]]\nname = \"mir2rs\"\nversion = \"0.0.0\"\n",
        "",
    );
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"app\", \"rattle/low\"]\nresolver = \"3\"\n",
    )
    .unwrap();
    fs::write(
        root.join("rattle/low/Cargo.toml"),
        "[package]\nname = \"low\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("rattle/low/src")).unwrap();
    fs::write(root.join("rattle/low/src/lib.rs"), "").unwrap();
    fs::write(
        root.join("rattle/low/snek.toml"),
        "[rs]\ntargets = [\"host\", \"wasm32\"]\ntest-32bit = true\nexports = ['p::f']\n",
    )
    .unwrap();
    (folder, root)
}

/// Cargo needs none of the three lists.
#[test]
fn a_workspace_needs_no_exclude_or_dependencies() {
    let (folder, root) = external();
    let keys = Keys {
        processes: processes(&[]),
        root: root.clone(),
        home: folder.path().join("home"),
        rustc: "rustc 1",
        rust: "",
        target: target("wasm32"),
    };
    let (app, low) = (keys.of("app"), keys.of("low"));
    let rewrite = |text: &str| {
        fs::write(root.join("Cargo.toml"), text).unwrap();
        (keys.of("app"), keys.of("low"))
    };
    for lists in [
        "exclude = [\".tmp\"]",
        "[workspace.dependencies]",
        "exclude = [\".tmp\"]\n[workspace.dependencies]",
    ] {
        let members = "[workspace]\nresolver = \"3\"\nmembers = [\"app\", \"rattle/low\"]";
        assert_eq!(
            rewrite(&format!("{members}\n{lists}\n")),
            (app, low),
            "{lists}"
        );
    }
    let changed = rewrite("[workspace]\nresolver = \"2\"\nmembers = [\"app\", \"rattle/low\"]\n");
    assert!(changed.0 != app && changed.1 != low, "the resolver");
    // The key still has what this crate's Rust and its build are made of.
    let before = keys.of("app");
    for file in ["rattle/low/build.rs", "rattle/low/mir/calls.txt"] {
        let before = keys.of("app");
        fs::write(root.join(file), "// changed").unwrap();
        assert_ne!(keys.of("app"), before, "{file}");
    }
    assert_ne!(keys.of("app"), before);
}

/// Another repository's crates are tested where `test-32bit` says so, or refused by name.
#[test]
fn a_layout_that_has_no_test_is_refused_by_name() {
    let (_folder, root) = external();
    let parts = |packages: &[&str]| {
        let checkout =
            Checkout::open(&Repo::at(root.clone()).unwrap(), &processes(&[]), None).unwrap();
        let packages = packages.iter().map(|it| (*it).to_owned()).collect();
        deciding::parts(&checkout, &target("wasm32"), &packages).map_err(|it| format!("{it:#}"))
    };
    // Neither the runtime nor `spike`, which only the repository of `mir2rs` has.
    let of = |name: &str| Part::Crate(name.to_owned());
    let build = |name: &str| Part::Build(name.to_owned());
    assert_eq!(
        parts(&[]).unwrap(),
        [of("low"), build("app"), build("serde")].into()
    );
    assert_eq!(parts(&["low"]).unwrap(), [of("low")].into());

    let refused = |packages: &[&str], why: &str| {
        let error = parts(packages).unwrap_err();
        assert!(error.contains(why), "{why}: {error}");
    };
    // `app` has Rust of its own, and nothing below it is elsewhere, so only it is refused.
    fs::write(root.join("app/snek.toml"), "[rs]\nexports = ['p::f']\n").unwrap();
    let outside = "`app`: app/snek.toml is outside of the root's `crates` patterns";
    refused(&[], outside);
    refused(&["app"], outside);
    assert_eq!(parts(&["low"]).unwrap(), [of("low")].into());
    fs::remove_file(root.join("app/snek.toml")).unwrap();

    // Only 32-bit tests are asked for here, and no crate of the workspace has the name.
    fs::create_dir(root.join("rattle/alone")).unwrap();
    fs::write(
        root.join("rattle/alone/snek.toml"),
        "[rs]\ntargets = [\"host\"]\ntest-32bit = true\nexports = ['p::f']\n",
    )
    .unwrap();
    refused(&[], "`alone`");
    fs::remove_dir_all(root.join("rattle/alone")).unwrap();

    // The package has another name than its folder, as `kodecs-yuv` in kodecs_yuv has.
    for file in ["rattle/low/Cargo.toml", "Cargo.lock"] {
        let text = fs::read_to_string(root.join(file)).unwrap();
        let text = text.replace("name = \"low\"", "name = \"the_low\"");
        fs::write(
            root.join(file),
            text.replace("[\"low\",", "[\"serde\",")
                .replace(", \"serde\"]", ", \"the_low\"]"),
        )
        .unwrap();
    }
    let app = fs::read_to_string(root.join("app/Cargo.toml")).unwrap();
    let app = app.replace("low = { path", "the_low = { path");
    fs::write(root.join("app/Cargo.toml"), app).unwrap();
    refused(
        &[],
        "`the_low`: the `[rs]` of rattle/low/snek.toml is for the package `low`",
    );
    let renamed = "[rs]\npackage = \"the_low\"\ntargets = [\"wasm32\"]\nexports = ['p::f']\n";
    fs::write(root.join("rattle/low/snek.toml"), renamed).unwrap();
    assert!(parts(&["the_low"]).unwrap().contains(&of("the_low")));
}

#[test]
fn a_pass_is_one_until_a_file_changes() {
    let (folder, root) = checkout();
    let keys = Keys {
        processes: processes(&[]),
        root: root.clone(),
        home: folder.path().join("home"),
        rustc: "rustc 1",
        rust: "",
        target: target("debug"),
    };
    let checkout = keys.open();
    let mut passes = keys.passes(&checkout);
    let how = passes.of_target(&keys.target);
    let key = passes
        .of_crate(&checkout, "app", &written(""), &how, &[])
        .unwrap();
    assert!(!passes.has(key) && checkout.is_unchanged());
    passes.record(key, "debug app").unwrap();
    let pass = keys.home.join("passes").join(key.to_string());
    fs::File::open(&pass)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| passes.forget());
        scope.spawn(|| passes.record(key, "debug app").unwrap());
    });
    assert_eq!(fs::read_to_string(pass).unwrap(), "debug app\n");
    assert!(passes.has(key));
    passes = Passes::new(
        folder.path().join("home/passes"),
        true,
        &checkout,
        &keys.processes,
        "rustc 1",
        Vec::new(),
    )
    .unwrap();
    assert!(!passes.has(key), "they are off");
    // The run that read this has the hash of what was there before.
    fs::write(root.join("app/src/lib.rs"), "// changed").unwrap();
    assert!(!checkout.is_unchanged());
}

fn said(built: &mut Built, checkout: &Checkout, name: &str, file: &Path, out: &Path) {
    let id = |name: &str| {
        let folder = checkout.workspace.folder(name).unwrap();
        format!("path+file://{}#0.0.0", checkout.root.join(folder).display())
    };
    let artifact = serde_json::json!({
        "reason": "compiler-artifact", "package_id": id(name), "target": {"name": name, "kind": ["lib"]},
        "profile": {"test": false}, "filenames": [file], "executable": null,
    });
    let script = serde_json::json!({
        "reason": "build-script-executed", "package_id": id("low"), "out_dir": out,
    });
    for it in [artifact, script] {
        let message: Message = serde_json::from_value(it).unwrap();
        built.add(&checkout.workspace, message);
    }
}

/// These are what shows that nothing is missing from a key.
#[test]
fn what_rustc_read_has_to_be_in_the_key() {
    let (_folder, root) = checkout();
    let processes = processes(&[]);
    let checkout = Checkout::open(&Repo::at(root.clone()).unwrap(), &processes, None).unwrap();
    let made = root.join(".tmp/target");
    let out = made.join("out");
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("lib.rs"), "fn f() {}").unwrap();
    let mut written = written("");
    written
        .digests
        .insert("low".to_owned(), checkout::read_written(&out).unwrap().0);
    let read = |files: &str, written: &Written| {
        fs::write(made.join("app-1.d"), format!("libapp-1.rlib: {files}\n")).unwrap();
        let mut built = Built::default();
        built.is_whole = true;
        said(
            &mut built,
            &checkout,
            "app",
            &made.join("libapp-1.rlib"),
            &out,
        );
        let checked = checkout.check_read("app", &built, written);
        checked.map_err(|it| format!("{it:#}"))
    };
    let own = "app/src/../src/lib.rs .tmp/target/out/lib.rs /elsewhere/core.rs";
    read(own, &written).unwrap();
    let error = read(&format!("{own} README.md"), &written).unwrap_err();
    assert!(
        error.contains("README.md") && error.contains("inputs"),
        "{error}"
    );
    let error = read("/elsewhere/core.rs", &written).unwrap_err();
    assert!(error.contains("none of our files"), "{error}");
    // Another `mir2rs` than ours, or a file more or less.
    for (file, text) in [
        ("lib.rs", "fn g() {}"),
        ("lib.rs", "fn f() {}"),
        ("more.rs", ""),
    ] {
        let same = (file, text) == ("lib.rs", "fn f() {}");
        fs::write(out.join(file), text).unwrap();
        let checked = read(own, &written);
        assert_eq!(checked.is_ok(), same, "{checked:?}");
    }
    fs::remove_file(made.join("app-1.d")).unwrap();
    let mut built = Built::default();
    said(
        &mut built,
        &checkout,
        "app",
        &made.join("libapp-1.rlib"),
        &out,
    );
    let error = checkout.check_read("app", &built, &written).unwrap_err();
    assert!(error.to_string().contains("no list"), "{error:#}");
}

/// Whoever adds a file here says whether it can decide what passes.
#[test]
fn the_text_of_what_decides_is_in_each_key() {
    let source = Repo::find().unwrap().root.join("snek/src");
    let mut known: Vec<_> = DECIDING.iter().map(|it| it.0).collect();
    // Target settings and this accounting test are in every target key. CLI, output and lifecycle plumbing are deliberately excluded.
    known.extend([
        "tester.rs",
        "tester/cli.rs",
        "tester/debug_build.rs",
        "tester/process.rs",
        "tester/scratch.rs",
        "unix.rs",
        "tester/test.rs",
        "testing/targets.rs",
        "testing/cargo/test.rs",
        "testing/targets/test.rs",
        "testing/verdict/test.rs",
        "testing/workspace/test.rs",
    ]);
    known.sort_unstable();
    fn files(root: &Path, folder: &str, found: &mut Vec<String>) {
        for entry in fs::read_dir(root.join(folder)).unwrap() {
            let path = entry.unwrap().path();
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                files(root, &name, found);
            } else if path.extension().is_some_and(|it| it == "rs") {
                found.push(name);
            }
        }
    }
    let mut all = vec![
        "../../snek-manifest/src/digest.rs".to_owned(),
        "testing.rs".to_owned(),
        "tester.rs".to_owned(),
        "unix.rs".to_owned(),
    ];
    files(&source, "tester", &mut all);
    files(&source, "testing", &mut all);
    let excluded = [
        "tester.rs",
        "tester/cli.rs",
        "tester/debug_build.rs",
        "tester/process.rs",
        "tester/scratch.rs",
        "unix.rs",
        "tester/test.rs",
        "testing/targets.rs",
        "testing/cargo/test.rs",
        "testing/targets/test.rs",
        "testing/verdict/test.rs",
        "testing/workspace/test.rs",
    ];
    assert!(
        excluded
            .iter()
            .all(|name| !DECIDING.iter().any(|it| it.0 == *name))
    );
    all.sort_unstable();
    assert_eq!(known, all);
    for (name, text) in DECIDING {
        assert_eq!(
            fs::read_to_string(source.join(name)).unwrap(),
            text,
            "{name}"
        );
    }
}

/// `quest.toml` names the tests of `parity` that each of two tasks runs, so a new one could be in neither.
#[test]
fn quest_toml_runs_each_test_of_parity() {
    let root = Repo::find().unwrap().root;
    let text = fs::read_to_string(root.join("quest.toml")).unwrap();
    let text: toml::Table = toml::from_str(&text).unwrap();
    let words = ["plans", "plans-standing"].map(|name| {
        let run = text["tests"][name]["run"].as_str().unwrap();
        let (_, given) = run.split_once("cargo test -p parity ").unwrap();
        given.split_whitespace()
    });
    let mut ran: Vec<_> = words.into_iter().flatten().collect();
    ran.retain(|it| !["--test", "--lib", "--bins"].contains(it));
    ran.sort_unstable();
    let mut binaries = Vec::new();
    for it in fs::read_dir(root.join("parity/tests")).unwrap() {
        let path = it.unwrap().path();
        if path.join("main.rs").exists() || path.extension().is_some_and(|it| it == "rs") {
            binaries.push(path.file_stem().unwrap().to_str().unwrap().to_owned());
        }
    }
    binaries.sort_unstable();
    assert_eq!(ran, binaries);
}

#[test]
fn a_checkout_below_the_home_reads_the_same_settings_as_another() {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap();
    let home = root.join("home/me/.cargo");
    let write = |folder: &Path, text: &str| {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join("config.toml"), text).unwrap();
    };
    let read = |checkout: &str, home: &Path| -> Vec<String> {
        let checkout = root.join(checkout);
        fs::create_dir_all(&checkout).unwrap();
        let found = cargo_configs(home, &checkout).into_iter();
        // The user's own, if the folder for temporary files is below the home.
        let found = found.filter(|it| it.starts_with(&root));
        found.map(|it| fs::read_to_string(it).unwrap()).collect()
    };
    write(&home, "home");
    assert_eq!(read("home/me/work/one", &home), ["home"]);
    assert_eq!(read("scratch/one", &home), ["home"]);
    let link = root.join("link");
    std::os::unix::fs::symlink(&home, &link).unwrap();
    assert_eq!(read("home/me/work/one", &link), ["home"]);
    // One that only one checkout reads makes them differ.
    write(&root.join("scratch/.cargo"), "scratch");
    write(&root.join("scratch/one/.cargo"), "own");
    assert_eq!(read("scratch/one", &home), ["home", "own", "scratch"]);
    // The same text in another place can still mean something else.
    write(&root.join("scratch/.cargo"), "home");
    assert_eq!(read("scratch/two", &home), ["home", "home"]);
}

#[test]
fn only_what_can_change_an_answer_is_a_setting() {
    let environment: Environment = [
        ("RUSTFLAGS", "-L/here/lib"),
        ("RUST_BACKTRACE", "1"),
        ("CARGO_TARGET_DIR", "/t"),
        ("CARGO_TARGET_X_LINKER", "ld"),
        ("ASAN_OPTIONS", "detect_leaks=1"),
        ("SNEK_JOBS", "1"),
        ("SNEK_MIRI_JOBS", "1"),
        ("NEXTEST_TEST_THREADS", "1"),
        ("NEXTEST_PROFILE", "ci"),
        ("QUEST_WORKERS", "128"),
        ("HOME", "/here"),
        ("TMPDIR", "/t"),
    ]
    .map(|it| (it.0.into(), it.1.into()))
    .into();
    let expected = [
        "ASAN_OPTIONS=detect_leaks=1",
        "CARGO_TARGET_X_LINKER=ld",
        "NEXTEST_PROFILE=ci",
        "RUSTFLAGS=-L./lib",
    ];
    assert_eq!(
        settings(&environment, Path::new("/here")),
        expected.map(|it| it.as_bytes().to_vec())
    );
    // Leaks are asked for, whatever else is, as a Mac needs.
    let options = inherited().remove(OsStr::new("ASAN_OPTIONS")).unwrap();
    assert!(options.to_string_lossy().starts_with("detect_leaks=1"));
    assert!(!inherited().contains_key(OsStr::new("CARGO_MANIFEST_DIR")));
    let left = |folders: &str| {
        let left = process::without_cargos(OsStr::new(folders), Some(Path::new("/w/target/debug")));
        left.map(|it| it.into_string().unwrap())
    };
    let cargos = "/w/target/debug:/w/target/debug/deps:/nix/rust/lib/rustlib/x/lib";
    assert_eq!(left(cargos), None);
    assert_eq!(
        left(&format!("{cargos}:/nix/openssl/lib")).unwrap(),
        "/nix/openssl/lib"
    );
}

#[test]
fn a_test_ends_as_it_says() {
    let processes = processes(&[]);
    let run = |script: &str, is_split| {
        let mut command = processes.limited("sh", &BTreeMap::new());
        command.args(["-c", script]);
        processes.run(command, is_split).unwrap()
    };
    let done = run("echo out; echo err >&2; exit 3", false);
    assert_eq!((done.status, done.output.as_str()), (3, "out\nerr\n"));
    let done = run("echo out; echo err >&2", true);
    assert_eq!(
        (done.output.as_str(), done.errors.as_str()),
        ("out\n", "err\n")
    );
    let done = run("kill -ABRT $$", false);
    assert_eq!(done.status, -6);
    assert_eq!(process::of_signal(-6), "\nsignal: 6, SIGABRT\n");
    // `ulimit` gives the limit in seconds.
    assert_eq!(run("ulimit -S -t; ulimit -c", false).output, "200\n0\n");
    // Direct execution via pre_exec, without wrapping the target in `sh`.
    let direct = processes.limited("true", &BTreeMap::new());
    assert!(
        direct.get_program().to_string_lossy().ends_with("true"),
        "expected direct exec without sh wrapper: {:?}",
        direct.get_program()
    );
    // Hard CPU limit is preserved (only the soft limit is lowered to 200).
    let parent_hard = {
        let mut command = processes.command("sh", &BTreeMap::new());
        command.args(["-c", "ulimit -H -t"]);
        processes.run(command, false).unwrap().output
    };
    assert_eq!(run("ulimit -H -t", false).output, parent_hard);
    let limit = process::of_signal(-Signal::XCPU.as_raw());
    assert!(limit.contains("200 seconds of CPU"), "{limit}");
}

#[test]
fn soft_cpu_limit_delivers_sigxcpu_directly() {
    let processes = processes(&[]);
    let mut command =
        super::environment::limited_seconds(&processes.environment, "sh", &BTreeMap::new(), 1);
    // Burn CPU in a tight shell loop until the 1-second soft RLIMIT_CPU fires SIGXCPU.
    command.args(["-c", "while :; do :; done"]);
    let done = processes.run(command, false).unwrap();
    assert_eq!(
        done.status,
        -Signal::XCPU.as_raw(),
        "expected SIGXCPU, got status {} with output: {}",
        done.status,
        done.output
    );
}

#[test]
fn concurrent_pass_lookups_and_records_do_not_serialize() {
    let (folder, root) = checkout();
    let home = folder.path().join("home");
    let keys = Keys {
        processes: processes(&[("CARGO_HOME", &home)]),
        root,
        home: home.clone(),
        rustc: "rustc 1",
        rust: "fn f() {}",
        target: target("debug"),
    };
    let checkout = keys.open();
    let passes = keys.passes(&checkout);
    let existing = Digest::of(b"existing-pass");
    passes.record(existing, "existing").unwrap();
    assert!(passes.has(existing));

    // Holding a shared lock on the passes directory must NOT block `has()` or `record()`.
    let held_shared =
        crate::store::Held::shared(fs::File::open(home.join("passes")).unwrap()).unwrap();
    assert!(passes.has(existing));
    let other = Digest::of(b"concurrent-pass");
    passes.record(other, "other").unwrap();
    assert!(passes.has(other));
    drop(held_shared);

    // Parallel lookups, records, and cleanup stay race-free.
    std::thread::scope(|scope| {
        for thread_id in 0..8usize {
            let passes = &passes;
            scope.spawn(move || {
                for step in 0..16usize {
                    let key = Digest::of(format!("t{thread_id}-s{step}").as_bytes());
                    passes.record(key, "ok").unwrap();
                    assert!(passes.has(key));
                    assert!(passes.has(existing));
                }
            });
        }
        scope.spawn(|| {
            passes.forget();
        });
    });
}

#[test]
fn each_answer_is_at_its_place() {
    let items: Vec<u64> = (0..100).collect();
    let doubled = process::each(&items, 7, |it| Ok(it * 2)).unwrap();
    assert_eq!(doubled, items.iter().map(|it| it * 2).collect::<Vec<_>>());
    let failed = process::each(&items, 7, |it| {
        ensure!(*it != 50, "no {it}");
        Ok(())
    });
    assert_eq!(failed.unwrap_err().to_string(), "no 50");
}

#[test]
fn target_lanes_bound_targets_and_name_panics() {
    for cpus in [1, 2, 3, 4] {
        assert_eq!(target_lanes(cpus, 0), 0);
        assert_eq!(target_lanes(cpus, 1), 1);
        assert_eq!(target_lanes(cpus, 10), 1);
    }
    for (cpus, expected) in [(8, 2), (32, 8), (128, 32)] {
        assert_eq!(target_lanes(cpus, 100), expected);
    }

    let targets = ["ok", "panic", "failed"];
    let results = process::each(&targets, target_lanes(4, targets.len()), |target| {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if *target == "panic" {
                panic!("boom");
            }
            ensure!(*target != "failed", "failed");
            Ok::<_, anyhow::Error>(())
        }))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("it panicked")))
        .with_context(|| (*target).to_owned());
        Ok(result)
    })
    .unwrap();
    let errors: Vec<_> = results
        .into_iter()
        .filter_map(Result::err)
        .map(|it| format!("{it:#}"))
        .collect();
    assert_eq!(errors, ["panic: it panicked", "failed: failed"]);
}

#[test]
fn nextest_starts_interpreters_within_the_budget() {
    let own = fs::read_to_string(Repo::find().unwrap().root.join(miri::CONFIG)).unwrap();
    let of = |own: &str| miri::configuration(own, Path::new("/s"), 7, Some(Path::new("/r \"1\"")));
    let all: toml::Table = toml::from_str(&of(&own).unwrap()).unwrap();
    // What the repository says is as it was.
    let before: toml::Table = toml::from_str(&own).unwrap();
    assert_eq!(
        all["profile"]["default-miri"],
        before["profile"]["default-miri"]
    );
    assert_eq!(all["store"]["dir"].as_str(), Some("/r \"1\""));
    assert_eq!(all["experimental"].as_array().unwrap().len(), 1);
    let [rule] = &all["profile"]["default"]["scripts"].as_array().unwrap()[..] else {
        panic!("{all}");
    };
    assert_eq!(rule["filter"].as_str(), Some("all()"));
    assert_eq!(rule["list-wrapper"], rule["run-wrapper"]);
    let script = &all["scripts"]["wrapper"][rule["list-wrapper"].as_str().unwrap()];
    assert_eq!(script["target-runner"].as_str(), Some("within-wrapper"));
    let command: Vec<_> = script["command"].as_array().unwrap().iter().collect();
    let command: Vec<_> = command.iter().map(|it| it.as_str().unwrap()).collect();
    assert_eq!(command[1..], [crate::heavy::ENTER, "/s", "7"]);
    // Others keep their own scripts, and a second wrapper would hide ours.
    let more = "experimental = [\"setup-scripts\"]\n[scripts.setup.x]\ncommand = \"x\"\n";
    let all: toml::Table = toml::from_str(&of(more).unwrap()).unwrap();
    assert_eq!(all["experimental"].as_array().unwrap().len(), 2);
    assert_eq!(all["scripts"]["setup"]["x"]["command"].as_str(), Some("x"));
    let other = "[[profile.default.scripts]]\nfilter = \"all()\"\nlist-wrapper = \"x\"\n";
    for (name, other) in [
        ("list", other.to_owned()),
        (
            "run",
            other.replace("default", "x").replace("list-", "run-"),
        ),
    ] {
        let error = of(&other).unwrap_err().to_string();
        assert!(error.contains("wrapper script"), "{name}: {error}");
    }
    of("# No list-wrapper here").unwrap();
    assert!(of("experimental = 1").is_err());
    of("").unwrap();
}

#[test]
fn only_what_lists_tests_gets_our_configuration() {
    let after = |words: &str| {
        let words: Vec<_> = words.split(' ').map(OsString::from).collect();
        cli::after_nextest(&words)
    };
    assert_eq!(after("nextest run -p slab"), Some(2));
    assert_eq!(after("-v nextest list"), Some(3));
    for other in [
        "test -p slab",
        "nextest",
        "nextest show-config version",
        "run nextest",
    ] {
        assert_eq!(after(other), None, "{other}");
    }
}

#[test]
fn an_option_leaves_with_its_value() {
    let take = |words: &str| {
        let mut words: Vec<_> = words.split(' ').map(OsString::from).collect();
        let value = cli::take_option(&mut words, "--config-file");
        let words: Vec<_> = words.iter().map(|it| it.to_str().unwrap()).collect();
        (value.ok(), words.join(" "))
    };
    let some = |it: &str| Some(Some(OsString::from(it)));
    assert_eq!(take("run --config-file a b"), (some("a"), "run b".into()));
    assert_eq!(take("run --config-file=a b"), (some("a"), "run b".into()));
    for other in ["run b", "run --config-files=a", "run --tool-config-file x"] {
        assert_eq!(take(other), (Some(None), other.into()));
    }
    assert_eq!(take("run --config-file").0, None, "it has no value");
}

/// Each target of Miri starts as many interpreters as the run may have, so two at once would be twice as many.
#[test]
fn targets_of_miri_run_one_at_a_time() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let host = Host {
        arch: "x86_64",
        os: "linux",
        triple: "x86_64-unknown-linux-gnu".to_owned(),
        has_aarch32: false,
        has_simd128: false,
    };
    let words = ["miri", "debug", "release"].map(str::to_owned);
    let chosen = snek::testing::targets::choose(&host, &words)
        .unwrap()
        .targets;
    let is_miri = |it: &&Target| it.tool == Tool::Miri;
    let (count, miri) = (chosen.len(), chosen.iter().filter(is_miri).count());
    assert!(miri > 1);
    let queues = queues(chosen.iter().collect(), is_miri);
    assert_eq!(queues.len(), count - miri + 1);
    let (running, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let ran = process::each(&queues, queues.len(), |queue| {
        for _ in queue.iter().filter(|it| is_miri(it)) {
            most.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            std::thread::yield_now();
            running.fetch_sub(1, Ordering::SeqCst);
        }
        Ok(queue.len())
    });
    assert_eq!(ran.unwrap().iter().sum::<usize>(), count, "none is dropped");
    assert_eq!(most.into_inner(), 1);
}

#[test]
fn fifo_tokens_leave_one_slot_per_target_lane() {
    for cpus in [1, 2, 4, 8, 32, 128] {
        for jobs in [1, 2, 7, 100] {
            let lanes = target_lanes(cpus, jobs);
            let tokens = scratch::fifo_tokens(cpus, lanes);
            assert!(lanes + tokens <= cpus, "{cpus} CPUs, {lanes} lanes");
            assert_eq!(tokens, cpus - lanes);
        }
    }
}

#[test]
fn a_run_reuses_its_busy_cargo_directory() {
    let folder = TempDir::new().unwrap();
    let scratch = Scratch::new(folder.path(), 1, 1).unwrap();
    let first = scratch.target("no-avx2-fma").unwrap();
    let persistent = first.folder.clone();
    let other = Scratch::new(folder.path(), 1, 1).unwrap();
    let private = other.target("no-avx2-fma").unwrap();
    assert!(private.folder.starts_with(&other.folder));
    drop(other);
    assert!(!private.folder.exists());
    let second = std::thread::scope(|scope| {
        let waiter = scope.spawn(|| scratch.target("no-avx2-fma").unwrap());
        drop(first);
        waiter.join().unwrap()
    });
    assert_eq!(second.folder, persistent);
}

#[test]
fn a_run_leaves_nothing() {
    let folder = TempDir::new().unwrap();
    let root = folder.path();
    let left = root.join(".tmp/ci/killed");
    fs::create_dir_all(left.join("deep")).unwrap();
    // A dangling entry returns the same ENOENT as a run that cleaned up
    // between read_dir and open.
    let gone = root.join(".tmp/ci/gone");
    std::os::unix::fs::symlink(root.join("absent"), &gone).unwrap();
    let first = Scratch::new(root, 3, 1).unwrap();
    fs::remove_file(gone).unwrap();
    assert!(!left.exists(), "one that was killed left it");
    let second = Scratch::new(root, 3, 1).unwrap();
    assert!(first.folder.is_dir(), "it runs beside the second");
    let mut environment = Environment::new();
    second.join(&mut environment);
    let jobs = environment
        .get(OsStr::new("MAKEFLAGS"))
        .unwrap()
        .to_str()
        .unwrap();
    let jobs = jobs.strip_prefix("-j --jobserver-auth=fifo:").unwrap();
    let mut turns = [0; 2];
    let mut jobs = fs::File::options()
        .read(true)
        .write(true)
        .open(jobs)
        .unwrap();
    jobs.read_exact(&mut turns).unwrap();
    assert_eq!(&turns, b"++");
    drop((first, second));
    assert_eq!(fs::read_dir(root.join(".tmp/ci")).unwrap().count(), 0);
}

#[test]
fn a_single_cpu_uses_cargo_jobs_without_a_fifo() {
    let folder = TempDir::new().unwrap();
    let scratch = Scratch::new(folder.path(), 1, 1).unwrap();
    let mut environment = Environment::from([
        (OsString::from("CARGO_BUILD_JOBS"), OsString::from("32")),
        (OsString::from("MAKEFLAGS"), OsString::from("stale")),
    ]);
    scratch.join(&mut environment);
    assert_eq!(
        environment.get(OsStr::new("CARGO_BUILD_JOBS")),
        Some(&OsString::from("1"))
    );
    assert!(!environment.contains_key(OsStr::new("MAKEFLAGS")));
    assert!(!scratch.folder.join("jobs").exists());
}

#[test]
fn nohup_keeps_hangups_ignored_after_sandbox_startup() {
    let key = "SNEK_TEST_NOHUP";
    if std::env::var_os(key).is_some() {
        let output =
            crate::sandbox::process::output(&mut std::process::Command::new("true")).unwrap();
        assert!(output.status.success());
        let mut action = std::mem::MaybeUninit::<libc::sigaction>::uninit();
        // SAFETY: query only, then read the action initialized on success.
        unsafe {
            assert_eq!(
                libc::sigaction(libc::SIGHUP, std::ptr::null(), action.as_mut_ptr()),
                0
            );
            assert_eq!(action.assume_init().sa_sigaction, libc::SIG_IGN);
        }
        return;
    }
    let status = std::process::Command::new("sh")
        .args(["-c", "trap '' HUP; exec \"$@\"", "sh"])
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "tester::test::nohup_keeps_hangups_ignored_after_sandbox_startup",
        ])
        .env(key, "1")
        .status()
        .unwrap();
    assert!(status.success());
}

/// `snek` itself is the program, as a test can't end its own.
#[test]
fn what_it_started_ends_with_it() {
    let folder = TempDir::new().unwrap();
    let mark = folder.path().join("started");
    if let Some(mark) = std::env::var_os("SNEK_TEST_STARTED") {
        let root = PathBuf::from(std::env::var_os("SNEK_TEST_ROOT").unwrap());
        // An interpreter run installed the sandbox watcher before Rust tests.
        let output =
            crate::sandbox::process::output(&mut std::process::Command::new("true")).unwrap();
        assert!(output.status.success());
        let run_scratch = Scratch::new(&root, 1, 1).unwrap();
        let run_folder = run_scratch.folder.clone();
        let processes = Processes::new(inherited(), move || scratch::remove(&run_folder)).unwrap();
        let mut command = processes.command("sh", &BTreeMap::new());
        // Both leader and pipe-holding grandchild ignore the initial signal.
        let script = "trap '' TERM; sleep 60 & echo $! >\"$1.new\" && mv \"$1.new\" \"$1\"; wait";
        command.args(["-c", script, "sh"]).arg(mark);
        processes.run(command, false).unwrap();
        return;
    }
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tester::test::what_it_started_ends_with_it"])
        .env("SNEK_TEST_STARTED", &mark)
        .env("SNEK_TEST_ROOT", folder.path())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let wait = |is_done: &dyn Fn() -> bool| {
        while !is_done() {
            assert!(start.elapsed() < Duration::from_secs(50), "it still runs");
            thread::sleep(Duration::from_millis(5));
        }
    };
    wait(&|| mark.exists());
    let started = fs::read_to_string(&mark).unwrap();
    let started: i32 = started.trim().parse().unwrap();
    let own = i32::try_from(child.id()).unwrap();
    kill_process(own, Signal::TERM).unwrap();
    let child = std::cell::RefCell::new(child);
    let ended = || child.borrow_mut().try_wait().unwrap();
    wait(&|| ended().is_some());
    assert_eq!(ended().unwrap().code(), Some(143));
    wait(&|| kill_process(started, Signal::ZERO).is_err());
    let scratch = folder.path().join(".tmp/ci");
    wait(&|| fs::read_dir(&scratch).is_ok_and(|mut it| it.next().is_none()));
}

#[test]
fn draining_does_not_wait_for_a_grandchild_after_its_leader_exits() {
    for split in [true, false] {
        let mut command = std::process::Command::new("sh");
        command.args([
            "-c",
            "(sleep 60 && printf leaked) & printf out; printf err >&2",
        ]);
        let done = processes(&[]).run(command, split).unwrap();
        assert_eq!(done.status, 0);
        assert_eq!(done.output, if split { "out" } else { "outerr" });
        assert_eq!(done.errors, if split { "err" } else { "" });
    }
}

#[test]
fn profile_keys_only_include_relevant_packages() {
    let (folder, root) = checkout();
    let keys = Keys {
        processes: processes(&[]),
        root: root.clone(),
        home: folder.path().join("home"),
        rustc: "rustc 1",
        rust: "",
        target: target("debug"),
    };
    let original = keys.of("app");
    fs::write(
        root.join("Cargo.toml"),
        fs::read_to_string(root.join("Cargo.toml")).unwrap()
            + "\n[profile.dev.package.other]\nopt-level = 1\n",
    )
    .unwrap();
    assert_eq!(keys.of("app"), original, "an unrelated package profile");
    fs::write(
        root.join("Cargo.toml"),
        fs::read_to_string(root.join("Cargo.toml")).unwrap()
            + "\n[profile.dev.package.low]\nopt-level = 1\n",
    )
    .unwrap();
    assert_ne!(keys.of("app"), original, "a dependency package profile");
    let changed = keys.of("app");
    fs::write(
        root.join("Cargo.toml"),
        fs::read_to_string(root.join("Cargo.toml")).unwrap()
            + "\n[profile.dev.package.serde]\nopt-level = 1\n",
    )
    .unwrap();
    assert_ne!(
        keys.of("app"),
        changed,
        "an external dependency package profile"
    );
    let changed = keys.of("app");
    fs::write(
        root.join("Cargo.toml"),
        fs::read_to_string(root.join("Cargo.toml")).unwrap()
            + "\n[profile.dev.package.\"https://github.com/rust-lang/crates.io-index#serde@0.0.0\"]\nopt-level = 1\n",
    )
    .unwrap();
    assert_ne!(keys.of("app"), changed, "a URL package profile");
    let changed = keys.of("app");
    fs::write(
        root.join("Cargo.toml"),
        fs::read_to_string(root.join("Cargo.toml")).unwrap() + "\n[profile.dev]\nopt-level = 1\n",
    )
    .unwrap();
    assert_ne!(keys.of("app"), changed, "a global profile");
}

#[test]
fn strict_targets_require_the_probe_the_runner_and_all_named_group_members() {
    let arm = Host {
        arch: "aarch64",
        os: "linux",
        triple: "aarch64-unknown-linux-gnu".into(),
        has_aarch32: false,
        has_simd128: true,
    };
    for (targets, why) in [
        (vec![], "linux32"),
        (vec!["wasm32"], "wasmtime"),
        (vec!["host"], "avx2"),
    ] {
        let mut words = Words {
            targets: targets.into_iter().map(str::to_owned).collect(),
            strict_targets: true,
            crates: vec![],
            cargo: vec![],
            no_cache: false,
            miri_budget: false,
            allow_stale_mir: false,
        };
        let env = Environment::new();
        let error = words.choose(&arm, &env).unwrap_err().to_string();
        assert!(error.contains(why), "{error}");
        words.strict_targets = false;
        words.choose(&arm, &env).unwrap();
    }
}

#[test]
fn thirty_two_bit_execution_is_an_opt_in_or_an_explicit_selection() -> Result<()> {
    let (_folder, root) = checkout();
    let processes = processes(&[]);
    for opt_in in [false, true] {
        fs::write(
            root.join("rattle/low/snek.toml"),
            format!(
                "[rs]\nexports = ['low::f']\ntargets = ['host', 'wasm32', 'armv7']\ntest-32bit = {opt_in}"
            ),
        )?;
        let checkout = Checkout::open(&Repo::at(root.clone())?, &processes, None)?;
        for name in ["wasm32", "armv7"] {
            let host = Host {
                arch: "aarch64",
                os: "linux",
                triple: "aarch64-unknown-linux-gnu".into(),
                has_aarch32: true,
                has_simd128: true,
            };
            let target = named(&host, name)?;
            let all = deciding::parts(&checkout, &target, &BTreeSet::new())?;
            assert!(all.contains(&Part::Build("app".into())));
            assert_eq!(all.contains(&Part::Build("low".into())), !opt_in);
            assert_eq!(all.contains(&Part::Crate("low".into())), opt_in);
            let tested = usize::from(opt_in) + usize::from(name == "armv7");
            // `app` and `mir2rs`, and `low` unless it runs.
            let built = if opt_in { 2 } else { 3 };
            assert_eq!(
                deciding::summary(&target, &all),
                format!("{name}: {tested} tested, {built} build-only")
            );
            let explicit = deciding::parts(&checkout, &target, &["app".into()].into())?;
            assert_eq!(explicit, [Part::Crate("app".into())].into());
        }
    }
    Ok(())
}

#[test]
fn simd128_checks_the_refusal_only_where_the_fixture_lives() {
    let mut host = Host {
        arch: "x86_64",
        os: "linux",
        triple: "x86_64-unknown-linux-gnu".into(),
        has_aarch32: false,
        has_simd128: false,
    };
    let refused = named(&host, "simd128").unwrap();
    assert_eq!(refused.refuses, ["wire_simd"]);
    assert!(refused.emulator.is_none() && refused.runtime.is_none());
    for target in [None, Some("host"), Some("simd128")] {
        let words = Words {
            miri_budget: false,
            targets: target.into_iter().map(str::to_owned).collect(),
            strict_targets: target != Some("host"),
            crates: vec![],
            cargo: vec![],
            no_cache: false,
            allow_stale_mir: false,
        };
        let mut chosen = snek::testing::targets::choose(&host, &words.targets).unwrap();
        words.select_simd128(&mut chosen, true).unwrap();
        assert!(chosen.targets.iter().any(|it| it.name == "simd128"));
        let result = words.select_simd128(&mut chosen, false);
        if target.is_some() {
            assert!(result.unwrap_err().to_string().contains("#887"));
        } else {
            result.unwrap();
            assert!(
                chosen
                    .skipped
                    .iter()
                    .any(|(name, why)| *name == "simd128" && why.contains("#887"))
            );
            assert!(!chosen.targets.iter().any(|it| it.name == "simd128"));
            assert!(chosen.targets.iter().any(|it| it.name == "wasm32"));
        }
    }
    host.has_simd128 = true;
    let fixed = named(&host, "simd128").unwrap();
    assert_ne!(fixed.settings(), refused.settings());
    assert_eq!(fixed.runtime, Some("simd"));
    assert_eq!(fixed.emulator, Some("wasmtime"));
    assert!(fixed.refuses.is_empty());
}
