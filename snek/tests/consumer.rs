//! A package on crates.io that is a proven crate: from a Git checkout with `snek`, and as others get it, without. Rattle proved the
//! crates' MIR. This tests what `mir2rs`, Cargo and `rustc` make of it.
#![cfg(unix)]

use std::fs;
#[cfg(feature = "rs")]
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

/// The test that the package has too. It asks for the answers of Rattle's interpreter where this says.
#[cfg(feature = "rs")]
const ANSWERS: &str = r#"
#[test]
fn answers() {
    let folder = std::path::PathBuf::from(std::env::var_os("ANSWERS").unwrap());
    let cases = std::fs::read_to_string(folder.join("cases.txt")).unwrap();
    let functions: &[(&str, fn(&[u8]) -> u64)] = &[FUNCTIONS];
    for (name, function) in functions {
        let mut count = 0;
        for line in cases.lines() {
            let mut parts = line.split(' ');
            if parts.next() != Some(*name) {
                continue;
            }
            let (case, answer) = (parts.next().unwrap(), parts.next().unwrap());
            let digit = |it: usize| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).unwrap();
            let bytes: Box<[u8]> = (0..case.len() / 2).map(digit).collect();
            assert_eq!(function(&bytes).to_string(), answer, "{line}");
            count += 1;
        }
        assert!(count > 0, "{name} has no cases");
    }
}
"#;

/// A repository with one package, and the folders that its commands use.
#[cfg(feature = "rs")]
struct Consumer {
    folder: TempDir,
    name: &'static str,
}

#[cfg(feature = "rs")]
fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let name = entry.unwrap().file_name();
            copy(&from.join(&name), &to.join(&name));
        }
    } else {
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(from, to).unwrap();
    }
}

#[cfg(feature = "rs")]
impl Consumer {
    /// Of the crate of this name, which uses these.
    fn new(name: &'static str, uses: &[&str], functions: &[&str]) -> Self {
        let here = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let ours = here.parent().unwrap();
        let it = Consumer {
            // Match the physical paths that child processes see through macOS's /tmp symlink.
            folder: TempDir::new_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap(),
            name,
        };
        let root = it.root();
        // The root's `skipped` names this one, which has to be there.
        fs::create_dir_all(root.join("rattle/corpus")).unwrap();
        fs::copy(ours.join("snek.toml"), root.join("snek.toml")).unwrap();
        fs::write(
            root.join(".gitignore"),
            ".tmp/\ntarget/\n**/src/generated/\n",
        )
        .unwrap();
        for used in uses {
            let folder = root.join("rattle").join(used);
            fs::create_dir(&folder).unwrap();
            let manifest = ours.join("rattle").join(used).join("snek.toml");
            fs::copy(manifest, folder.join("snek.toml")).unwrap();
        }
        let package = it.package();
        for part in ["mir", "proofs", "snek.toml", "specs", "src"] {
            copy(
                &ours.join("rattle").join(name).join(part),
                &package.join(part),
            );
        }
        // Freshness is checked before materialization. Bring every local file
        // named by this crate's source ledger into the temporary checkout,
        // including transitive source dependencies.
        let sources = fs::read_to_string(package.join("mir/sources.sha256")).unwrap();
        for line in sources.lines() {
            let Some((_, path)) = line.split_once("  ") else {
                continue;
            };
            if path.contains(':') || path.starts_with("SNEK_") {
                continue;
            }
            let from = ours.join(path);
            if from.is_file() {
                copy(&from, &root.join(path));
            }
        }
        copy(&here.join("tests/consumer"), &package);
        let manifest = fs::read_to_string(package.join("Cargo.toml")).unwrap();
        let manifest = manifest.replace("\"consumer\"", &format!("\"{name}\""));
        fs::write(package.join("Cargo.toml"), manifest).unwrap();
        let functions = functions
            .iter()
            .map(|it| format!("(\"{it}\", {name}::{it})"));
        let functions = functions.collect::<Vec<_>>().join(", ");
        fs::create_dir(package.join("tests")).unwrap();
        let test = ANSWERS.replace("FUNCTIONS", &functions);
        fs::write(package.join("tests/answers.rs"), test).unwrap();
        // The only `snek` there is, and a copy: another check that builds the workspace replaces the one in `target/`, for which Cargo
        // builds the crate again. `cp` writes it, as this process may fork while it has the file open, and then nobody can run that.
        fs::create_dir(it.folder.path().join("bin")).unwrap();
        let snek = env!("CARGO_BIN_EXE_snek");
        it.run(Command::new("cp").arg(snek).arg(it.snek_path()), true);
        it.run(Command::new("git").args(["init", "-q", "../.."]), true);
        it.run(Command::new("git").args(["add", "../.."]), true);
        it
    }

    fn root(&self) -> PathBuf {
        self.folder.path().join("checkout")
    }

    fn package(&self) -> PathBuf {
        self.root().join("rattle").join(self.name)
    }

    fn snek_path(&self) -> PathBuf {
        self.folder.path().join("bin/snek")
    }

    /// Runs this in the package, and returns all that it says.
    fn run(&self, command: &mut Command, is_fine: bool) -> String {
        let path = std::env::var_os("PATH").unwrap();
        let bin = [self.folder.path().join("bin")].into_iter();
        let path = std::env::join_paths(bin.chain(std::env::split_paths(&path))).unwrap();
        if self.package().join("src/generated").is_dir() {
            command.env("SNEK_ALLOW_MATERIALIZED", "1");
        }
        let done = command
            .env("PATH", path)
            .env("ANSWERS", self.package().join("mir"))
            .env_remove("CARGO_MANIFEST_DIR")
            .env_remove("CARGO_TARGET_DIR")
            .current_dir(self.package())
            .output()
            .unwrap();
        let said = [done.stdout, done.stderr].map(|it| String::from_utf8(it).unwrap());
        let said = said.concat();
        assert_eq!(done.status.success(), is_fine, "{command:?}: {said}");
        said
    }

    fn snek(&self, words: &[&str], is_fine: bool) -> String {
        self.run(Command::new("snek").args(words).arg(self.name), is_fine)
    }

    /// At the `opt-level` that asks for it.
    fn takes_the_rust_for_size(&self) {
        let size = "profile.release.opt-level=\"s\"";
        let mut cargo = Command::new("cargo");
        cargo.args(["check", "--release", "--message-format=json", "--config"]);
        let said = self.run(cargo.arg(size), true);
        // Cargo says where the build script wrote.
        let messages = said.lines().filter(|it| it.starts_with('{'));
        let messages = messages.map(|it| serde_json::from_str::<serde_json::Value>(it).unwrap());
        let built: Vec<_> = messages
            .filter_map(|it| Some(PathBuf::from(it.get("out_dir")?.as_str()?)))
            .collect();
        let [built] = &built[..] else {
            panic!("{said}")
        };
        let out = self.folder.path().join("small");
        self.snek(
            &["rs", "emit", "--size", "--out", out.to_str().unwrap()],
            true,
        );
        let read = |folder: &Path| fs::read(folder.join("mir.rs")).unwrap();
        assert!(read(&built.join("generated")) == read(&out));
    }

    fn both_ways(&self) {
        // A Git checkout.
        let said = self.run(Command::new("cargo").arg("test"), true);
        assert!(said.contains("test answers ... ok"), "{said}");
        assert!(!self.package().join("src/generated").exists());
        let said = self.run(Command::new("cargo").args(["test", "--no-run"]), true);
        assert!(!said.contains("Compiling"), "{said}");
        self.takes_the_rust_for_size();
        let said = self.snek(&["rs", "verify-package"], false);
        assert!(said.contains("run `snek rs materialize` first"), "{said}");

        // What a release does.
        self.snek(&["rs", "materialize"], true);
        let generated = self.package().join("src/generated");
        let read = |folder: &Path, name: &str| {
            fs::read_to_string(folder.join(name)).unwrap_or_else(|error| {
                panic!("can't read {}: {error}", folder.join(name).display())
            })
        };
        let committed = read(&self.package(), "mir/rpkg.sha256");
        let banner = format!(
            "// Generated by snek from proven Rattle MIR {} — do not edit.\n",
            &committed[..64]
        );
        let out = self.folder.path().join("emitted");
        self.snek(&["rs", "emit", "--out", out.to_str().unwrap()], true);
        let mut names = Vec::new();
        let said = self.run(Command::new("snek").args(["rs", "translator-digest"]), true);
        let (translator, path) = said.trim_end().split_once('\n').unwrap();
        assert_eq!(Path::new(path), fs::canonicalize(self.snek_path()).unwrap());
        let of = format!(
            "// snek-rpkg-sha256: {}\n// snek-translator-sha256: {translator}\n",
            &committed[..64]
        );
        for entry in fs::read_dir(&generated).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            let expected = match name.as_str() {
                "snek.toml" => read(&self.package(), "snek.toml"),
                "manifest.sha256" => read(&generated, &name),
                "lib.rs" => format!("{banner}{of}{}", read(&out, &name)),
                _ => format!("{banner}{}", read(&out, &name)),
            };
            assert_eq!(read(&generated, &name), expected);
            names.push(name);
        }
        names.sort();
        assert_eq!(
            names,
            [
                "api.rs",
                "lib.rs",
                "manifest.sha256",
                "mir.rs",
                "rt.rs",
                "simd.rs",
                "snek.toml"
            ]
        );
        let status = self.run(Command::new("git").args(["status", "--porcelain"]), true);
        assert!(!status.contains("generated"), "{status}");

        self.materialized_checks();

        // A build here takes it, until what it is of changes.
        self.run(
            Command::new("cargo")
                .arg("check")
                .env("SNEK_ALLOW_MATERIALIZED", "1"),
            true,
        );
        let manifest = read(&self.package(), "snek.toml");
        fs::write(
            self.package().join("snek.toml"),
            format!("{manifest}# Newer.\n"),
        )
        .unwrap();
        let said = self.run(
            Command::new("cargo")
                .arg("check")
                .env("SNEK_ALLOW_MATERIALIZED", "1"),
            false,
        );
        assert!(said.contains("snek.toml has changed since"), "{said}");
        let said = self.snek(&["rs", "verify-package"], false);
        assert!(said.contains("run `snek rs materialize` first"), "{said}");
        fs::write(self.package().join("snek.toml"), manifest).unwrap();

        // The package runs the same test.
        let said = self.snek(&["rs", "verify-package"], true);
        assert!(said.contains("test answers ... ok"), "{said}");
        let size = said.lines().find(|it| it.starts_with("tested the package"));
        println!("{}", size.expect("it says what it did"));

        // As `cargo publish` does before it uploads. It leaves a copy of the crate, which is none of the repository's.
        let mut cargo = Command::new("cargo");
        self.run(cargo.args(["package", "--allow-dirty"]), true);
        assert!(self.package().join("target/package").exists());
        if self.name == "kodecs_h264" {
            let target = "wasm32-unknown-unknown";
            let ok = mir2rs::wasm_simd128_lshr_ok(Command::new("rustc"), target).unwrap();
            for (flags, builds) in [("-simd128", true), ("+simd128", ok)] {
                let said = self.run(
                    Command::new("cargo")
                        .args([
                            "build",
                            "--offline",
                            "--target",
                            target,
                            "--manifest-path",
                            "target/package/kodecs_h264-0.1.0/Cargo.toml",
                        ])
                        .env_remove("CARGO_ENCODED_RUSTFLAGS")
                        .env("RUSTFLAGS", format!("-Ctarget-feature={flags}")),
                    builds,
                );
                if !builds {
                    assert!(
                        said.contains("https://github.com/kixel-ai/snek/issues/887"),
                        "{said}"
                    );
                }
            }
        }
        self.snek(&["rs", "materialize"], true);
    }

    fn materialized_checks(&self) {
        self.run(
            Command::new("cargo")
                .args([
                    "clippy",
                    "--offline",
                    "--",
                    "-D",
                    "warnings",
                    "-F",
                    "clippy::disallowed_methods",
                ])
                .env("SNEK_ALLOW_MATERIALIZED", "1"),
            true,
        );
        self.run(
            Command::new("cargo")
                .args(["check", "--offline"])
                .env_remove("CARGO_ENCODED_RUSTFLAGS")
                .env("SNEK_ALLOW_MATERIALIZED", "1")
                .env("RUSTFLAGS", "--cfg mir2rs_scalar"),
            true,
        );
        self.run(
            Command::new("cargo")
                .args(["doc", "--offline", "--no-deps"])
                .env_remove("CARGO_ENCODED_RUSTFLAGS")
                .env("SNEK_ALLOW_MATERIALIZED", "1")
                .env("RUSTDOCFLAGS", "-D warnings"),
            true,
        );
    }
}

/// What `build.rs` does with the Rust that a package has. It is run by itself, as it needs no crate for that.
#[test]
fn a_build_takes_only_rust_that_is_not_stale() {
    let folder = TempDir::new().unwrap();
    let here = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let script = folder.path().join("script");
    let built = Command::new("rustc")
        .args(["--edition=2024", "-o"])
        .arg(&script)
        .arg(here.join("tests/consumer/build.rs"))
        .status();
    assert!(built.unwrap().success());

    let package = folder.path().join("package");
    let write = |path: &str, text: &str| {
        let path = package.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    let (mir, translator) = ("a".repeat(64), "b".repeat(64));
    let root = format!(
        "// Generated.\n// snek-rpkg-sha256: {mir}\n// snek-translator-sha256: {translator}\nmod mir;\n"
    );
    let source = "// source\n";
    let sources = format!(
        "{}  package/src/lib.rt\n{}  SNEK_PLAN\n",
        snek::Digest::of(source.as_bytes()),
        "d".repeat(64)
    );
    let hashes = format!(
        "{}  cases.txt\n{mir}  rpkg.json\n{}  sources.sha256\n",
        "c".repeat(64),
        snek::Digest::of(sources.as_bytes())
    );
    let generated_manifest = format!(
        "{}  lib.rs\n{}  snek.toml\n",
        snek::Digest::of(root.as_bytes()),
        snek::Digest::of(b"deps = []\n")
    );
    let whole = || {
        write("src/lib.rt", source);
        write("src/generated/lib.rs", &root);
        write("src/generated/snek.toml", "deps = []\n");
        write("src/generated/manifest.sha256", &generated_manifest);
        write("snek.toml", "deps = []\n");
        write("mir/rpkg.sha256", &hashes);
        write("mir/sources.sha256", &sources);
    };
    // A `snek` that does this, or none.
    let run = |snek: Option<&str>, stale: Option<&str>| {
        let bin = folder.path().join("bin");
        let _ = fs::remove_dir_all(&bin);
        fs::create_dir(&bin).unwrap();
        if let Some(it) = snek {
            use std::os::unix::fs::PermissionsExt;
            let path = bin.join("snek");
            fs::write(&path, format!("#!/bin/sh\n{it}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let mut command = Command::new(&script);
        command
            .env("PATH", &bin)
            .env_remove("SNEK_ALLOW_MATERIALIZED")
            .env("CARGO_PKG_NAME", "package-name")
            .env("CARGO_MANIFEST_DIR", &package)
            .env("OUT_DIR", folder.path().join("out"))
            .env("OPT_LEVEL", "0")
            .current_dir(&package);
        if snek.is_some() {
            command.env("SNEK_ALLOW_MATERIALIZED", "1");
        }
        let done = command.output().unwrap();
        let said = [done.stdout, done.stderr].map(|it| String::from_utf8(it).unwrap());
        let said = said.concat();
        assert_eq!(done.status.success(), stale.is_none(), "{said}");
        if let Some(why) = stale {
            assert!(said.contains(why), "{said}");
            if !why.starts_with("src/generated exists") {
                let help = "Run `snek rs materialize";
                assert!(said.contains(help), "{said}");
            }
        }
        let mut watched_files = vec!["mir/rpkg.sha256", "mir/sources.sha256", "snek.toml"];
        if package.join("src/generated").is_dir() {
            watched_files.push("src/generated");
        }
        for file in watched_files {
            let watched = format!("cargo::rerun-if-changed={file}\n");
            assert!(said.contains(&watched), "{said}");
        }
        said
    };
    whole();
    run(None, Some("src/generated exists in a Git checkout"));
    write("Cargo.toml.orig", "");
    let said = run(None, None);
    assert!(said.contains("cargo::rerun-if-env-changed=PATH"), "{said}");

    // Cargo runs it again for an edit below the repository's root, which needs no key that says it is one.
    let top = folder.path().join("snek.toml");
    fs::write(&top, "crates = [\"*\"]\n").unwrap();
    let said = run(None, None);
    for watched in [&top, &folder.path().join("package/src/lib.rt")] {
        let watched = format!("cargo::rerun-if-changed={}\n", watched.display());
        assert!(said.contains(&watched), "{watched}{said}");
    }
    fs::remove_file(&top).unwrap();

    // Cargo's hyphenated package name can differ from the Rattle folder. The
    // checkout command still addresses the folder when [rs] has no override.
    whole();
    fs::remove_dir_all(package.join("src/generated")).unwrap();
    run(Some("printf '%s\\n' \"$*\" > called"), None);
    assert!(
        fs::read_to_string(package.join("called"))
            .unwrap()
            .starts_with("rs emit package --out ")
    );

    for (path, text, why) in [
        (
            "mir/rpkg.sha256",
            hashes.replace(&mir, &translator),
            "the hash of another MIR",
        ),
        ("mir/rpkg.sha256", String::new(), "no hash of rpkg.json"),
        ("snek.toml", "deps = [ ]\n".into(), "snek.toml has changed"),
        (
            "src/generated/lib.rs",
            "// Generated.\nmod mir;\n".into(),
            "no snek-rpkg-sha256",
        ),
        (
            "src/generated/lib.rs",
            root.replace("translator", "other"),
            "src/generated/lib.rs changed since it was materialized",
        ),
    ] {
        whole();
        write(path, &text);
        run(None, Some(why));
    }
    whole();
    fs::remove_file(package.join("src/generated/snek.toml")).unwrap();
    run(None, Some("can't read src/generated/snek.toml"));

    whole();
    write("src/lib.rt", "// changed\n");
    run(
        None,
        Some("package/src/lib.rt changed since its MIR was proved"),
    );

    // The ledger lacks what only `snek prove --tests` reads, and no other proof.
    whole();
    write("proofs/ForTests.antt", "");
    write("proofs/ForTests/Helper.antt", "");
    run(None, None);
    write("proofs/ForTestsExtra.antt", "");
    run(None, Some("no source files from this package"));
    fs::remove_dir_all(package.join("proofs")).unwrap();

    // Whoever builds a published crate may have a `snek` for something else.
    whole();
    write("Cargo.toml.orig", "");
    run(None, None);
    write("snek.toml", "deps = [ ]\n");
    run(None, Some("snek.toml has changed"));
}

#[test]
#[cfg(feature = "rs")]
fn every_translation_and_publish_command_refuses_stale_mir() {
    // A child process supplies Cargo's environment to the real build entry point.
    if std::env::var_os("MIR2RS_TEST_BUILD").is_some() {
        assert_eq!(mir2rs::build(), std::process::ExitCode::SUCCESS);
        return;
    }
    let it = Consumer::new("slab", &["slab_store", "record"], &[]);
    // `snek test` asks Cargo for workspace metadata before reaching its
    // freshness gate. Supply the smallest workspace manifest for this
    // one-package checkout, and commit it so `ffi pack` still sees a clean
    // checkout when it performs its own freshness check.
    fs::write(
        it.root().join("Cargo.toml"),
        "[workspace]\nmembers = [\"rattle/slab\"]\nexclude = []\ndependencies = {}\nresolver = \"3\"\n",
    )
    .unwrap();
    // Let Cargo write the exact lockfile shape this synthetic workspace
    // expects. The command under test then uses `--locked`.
    it.run(Command::new("cargo").arg("generate-lockfile"), true);
    let commands: &[&[&str]] = &[
        &["ffi", "pack", "slab"],
        &["rs", "emit", "slab"],
        &["rs", "materialize", "slab"],
        &["rs", "verify-package", "slab"],
        &["c", "slab"],
        &["js", "slab"],
        &["ffi", "slab", "--lang", "c"],
        &["test", "--no-cache"],
        &["upload", "slab", "--check"],
    ];
    let cargo = it.root().join("generated/slab");
    fs::create_dir_all(&cargo).unwrap();
    fs::copy(it.package().join("Cargo.toml"), cargo.join("Cargo.toml")).unwrap();
    let build = |why: Option<&str>, edit: &str| {
        let out = TempDir::new().unwrap();
        let result = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "every_translation_and_publish_command_refuses_stale_mir",
                "--nocapture",
            ])
            .env("CARGO_MANIFEST_DIR", &cargo)
            .env("CARGO_PKG_NAME", "slab")
            .env("OPT_LEVEL", "0")
            .env("OUT_DIR", out.path())
            .env("MIR2RS_TEST_BUILD", "1")
            .env("SNEK_ALLOW_STALE_MIR", "1")
            .output()
            .unwrap();
        let said = String::from_utf8([result.stdout, result.stderr].concat()).unwrap();
        assert_eq!(result.status.success(), why.is_none(), "{edit}: {said}");
        if let Some(why) = why {
            assert!(said.contains(why), "{edit}: {said}");
            assert!(!out.path().join("lib.rs").exists());
        } else {
            for input in [
                "slab/mir/sources.sha256",
                "slab/src/lib.rt",
                "slab_store/lemmas/Steps.antt",
                "slab_store/snek.toml",
            ] {
                assert!(
                    said.contains(&format!(
                        "cargo::rerun-if-changed={}/rattle/{input}",
                        it.root().display()
                    )),
                    "{said}"
                );
            }
        }
    };
    build(None, "before edits");
    // No crate above reads what only a dependency's program has, so neither `snek` nor Cargo may call it stale.
    let program = it.root().join("rattle/slab_store/src/main.rt");
    fs::write(&program, "fn main() {}\n").unwrap();
    build(None, "a dependency's program");
    it.snek(&["rs", "emit"], true);
    fs::remove_file(program).unwrap();
    // Commit each mutation so that ffi pack sees a clean checkout.
    it.snek(&["rs", "emit"], true);
    for file in [
        "rattle/slab/src/lib.rt",
        "rattle/slab/specs/Lib.antt",
        "rattle/slab/proofs/Lib.antt",
        "rattle/slab_store/lemmas/Steps.antt",
        "rattle/slab_store/src/store.rt",
        "rattle/slab_store/src/new.rt",
        "rattle/slab/src/new.rt",
        "rattle/slab/snek.toml",
        "snek.toml",
    ] {
        let path = it.root().join(file);
        let before = fs::read_to_string(&path).ok();
        let text = before.as_deref().unwrap_or_default();
        let changed = match file {
            "snek.toml" => {
                let mut root: toml::Table = toml::from_str(text).unwrap();
                root["rattle"]["commit"] = "1".repeat(40).into();
                toml::to_string(&root).unwrap()
            }
            "rattle/slab/snek.toml" => text.replace("  \"slab::cache::impl-Cache::advance\",", ""),
            _ => format!("{text}\n"),
        };
        assert_ne!(text, changed);
        fs::write(&path, changed).unwrap();
        it.run(Command::new("git").args(["add", "-A", "../.."]), true);
        it.run(
            Command::new("git").args([
                "-c",
                "user.name=consumer-test",
                "-c",
                "user.email=consumer-test@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                file,
            ]),
            true,
        );
        for words in commands {
            let said = it.run(
                Command::new("snek")
                    .args(*words)
                    .env("SNEK_ALLOW_STALE_MIR", "1"),
                false,
            );
            assert!(
                said.contains("the MIR that Git has of slab is of other sources"),
                "{file} {words:?}: {said}"
            );
        }
        build(Some("changed since"), file);
        if let Some(before) = before {
            fs::write(&path, before).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
    }
    let said = it.snek(&["prove", "--write"], false);
    assert!(said.contains("rattle/** -text"), "{said}");

    fs::write(it.package().join("mir/cases.txt"), "changed").unwrap();
    build(Some("cases.txt"), "skewed sibling");
    let error = rattle_ir::proof::package(&it.package()).expect_err("skewed MIR");
    assert!(error.contains("cases.txt"), "{error}");
    let said = it.snek(&["rs", "emit", "--allow-stale-mir"], false);
    assert!(said.contains("cases.txt"), "{said}");
}

#[test]
#[cfg(feature = "rs")]
/// It uses `rbsp`, which is of another repository, and needs none of its files.
fn kodecs_h264_is_the_same_in_a_checkout_and_in_a_package() {
    Consumer::new("kodecs_h264", &[], &["stream_cases"]).both_ways();
}

#[test]
#[cfg(feature = "rs")]
fn moq_auth_is_the_same_in_a_checkout_and_in_a_package() {
    let functions = [
        "claims_cases",
        "text_cases",
        "grant_cases",
        "wire_cases",
        "lease_cases",
    ];
    let uses = ["kixel_net", "record"];
    Consumer::new("moq_auth", &uses, &functions).both_ways();
}

#[test]
#[cfg(feature = "rs")]
fn an_avx2_package_is_warning_free_without_workspace_cfgs() {
    let it = Consumer::new("wire_simd", &["kuic_varint", "record"], &[]);
    it.snek(&["rs", "materialize"], true);
    it.materialized_checks();
    fs::write(
        it.package().join("tests/access.rs"),
        "use wire_simd::allow_avx2;",
    )
    .unwrap();
    let said = it.run(
        Command::new("cargo")
            .args(["check", "--all-features", "--test", "access"])
            .env("SNEK_ALLOW_MATERIALIZED", "1"),
        false,
    );
    assert!(
        said.contains("unresolved import `wire_simd::allow_avx2`"),
        "{said}"
    );
}

/// None of these builds a package.
#[test]
#[cfg(feature = "rs")]
fn a_package_that_is_not_whole_is_refused() {
    let it = Consumer::new("kodecs_h264", &[], &["stream_cases"]);
    let (package, generated) = (it.package(), it.package().join("src/generated"));
    it.snek(&["rs", "materialize"], true);
    it.snek(&["rs", "materialize"], true);

    let mir = fs::read(generated.join("mir.rs")).unwrap();
    let mut edited = mir.clone();
    edited[0] ^= 1;
    fs::write(generated.join("mir.rs"), edited).unwrap();
    let said = it.run(Command::new("cargo").args(["check", "--offline"]), false);
    assert!(
        said.contains("src/generated/mir.rs changed since it was materialized"),
        "{said}"
    );
    let said = it.snek(&["rs", "verify-package"], false);
    assert!(
        said.contains("mir.rs isn't the Rust of the crate's MIR"),
        "{said}"
    );
    fs::write(generated.join("mir.rs"), mir).unwrap();

    let manifest = fs::read_to_string(package.join("Cargo.toml")).unwrap();
    for (from, to, expected) in [
        (
            "  \"/mir/sources.sha256\",\n",
            "",
            "the package lacks mir/sources.sha256",
        ),
        ("  \"/specs/**\",\n", "", "the package lacks specs/"),
        (
            "  \"/src/**\",\n",
            "  \"/src/**/*.rt\", \"/src/lib.rs\",\n",
            "lacks src/generated/api.rs",
        ),
        (
            "/mir/rpkg.sha256",
            "/mir/**",
            "the package has mir/cases.txt",
        ),
    ] {
        assert!(manifest.contains(from));
        fs::write(package.join("Cargo.toml"), manifest.replace(from, to)).unwrap();
        let said = it.snek(&["rs", "verify-package"], false);
        assert!(said.contains(expected), "{said}");
    }

    fs::write(generated.join("ours.rs"), "").unwrap();
    let said = it.snek(&["rs", "materialize"], false);
    assert!(said.contains("ours.rs isn't what snek writes"), "{said}");
    fs::remove_file(package.join("Cargo.toml")).unwrap();
    let said = it.snek(&["rs", "materialize"], false);
    assert!(said.contains("has no Cargo.toml"), "{said}");
}

/// The second run needs no MIR, and an edit that can change the Rust does.
#[test]
#[cfg(feature = "rs")]
fn the_cache_has_what_the_same_inputs_made() {
    let it = Consumer::new("kodecs_h264", &[], &["stream_cases"]);
    let cache = it.folder.path().join("cache");
    let hash = fs::read_to_string(it.package().join("mir/rpkg.sha256")).unwrap();
    let mir = format!("snek/mir/{}.rpkg.zst", &hash[..64]);
    let home = std::env::var_os("XDG_CACHE_HOME").filter(|it| !it.is_empty());
    let home = home.map(PathBuf::from);
    let home = home.unwrap_or_else(|| std::env::home_dir().unwrap().join(".cache"));
    fs::create_dir_all(cache.join("snek/mir")).unwrap();
    fs::copy(home.join(&mir), cache.join(&mir)).unwrap();
    let out = it.folder.path().join("out");
    let emit = |words: &[&str], is_fine: bool| {
        let mut snek = Command::new("snek");
        snek.args(["rs", "emit", it.name, "--out"]).arg(&out);
        it.run(snek.args(words).env("XDG_CACHE_HOME", &cache), is_fine)
    };
    let read = || fs::read(out.join("mir.rs")).unwrap();
    emit(&[], true);
    let first = read();
    fs::write(out.join("stale.rs"), "// Written by mir2rs.\nold").unwrap();
    emit(&[], true);
    assert!(
        !out.join("stale.rs").exists(),
        "emit must remove stale output files"
    );
    emit(&["--size"], true);
    let small = read();
    assert_ne!(first, small);

    fs::remove_file(cache.join(&mir)).unwrap();
    emit(&[], true);
    assert_eq!(read(), first);
    // As when a build replaces the `snek` that runs.
    if cfg!(target_os = "linux") {
        let script = "cp \"$(readlink -f \"$1\")\" gone; exec 3<gone; rm gone; exec /proc/self/fd/3 rs emit \"$2\" --out \"$3\"";
        let mut shell = Command::new("sh");
        shell.args(["-euc", script, "sh"]);
        shell
            .arg(it.folder.path().join("bin/snek"))
            .arg(it.name)
            .arg(&out);
        it.run(shell.env("XDG_CACHE_HOME", &cache), true);
        assert_eq!(read(), first);
    }
    emit(&["--size"], true);
    assert_eq!(read(), small);
    let lacks = "which `snek fetch kodecs_h264` gets";
    let said = emit(&["--export", "kodecs_h264::cases::stream_cases"], false);
    assert!(said.contains(lacks), "{said}");
    let manifest = it.package().join("snek.toml");
    let text = fs::read_to_string(&manifest).unwrap();
    let fewer = text.replace("  \"kodecs_h264::parser::impl-Parser::sps\",\n", "");
    assert_ne!(text, fewer);
    fs::write(&manifest, fewer).unwrap();
    let said = emit(&[], false);
    assert!(said.contains("other sources than these"), "{said}");

    // Whose build says what to do.
    let mut build = Command::new("cargo");
    let build = build.arg("check").env("XDG_CACHE_HOME", &cache);
    let said = it.run(build, false);
    assert!(said.contains("run `snek fetch kodecs_h264`"), "{said}");
}

#[test]
fn standalone_build_script_carries_the_shared_wasm_probe() {
    assert!(
        include_str!("consumer/build.rs").ends_with(include_str!("../../mir2rs-rt/src/wasm.rs"))
    );
}
