//! `snek release bump` end to end, on scratch git workspaces against a directory index.

mod seed;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
    index: PathBuf,
    dl: PathBuf,
    home: PathBuf,
    /// What a `post-bump` hook writes.
    log: PathBuf,
    /// Whether the plan checks each changed API, or only its features.
    api: Cell<Api>,
}

/// How a plan checks each changed library's API in a test.
#[derive(Clone, Copy)]
enum Api {
    /// The stand-in skipping rustdoc and `cargo-semver-checks`, for tests of everything else.
    Stub,
    /// rustdoc and `cargo-semver-checks`, for the tests of the API checks themselves.
    Checked,
}

/// A library `alpha`, a library `beta` on it through `[workspace.dependencies]`, a binary `gamma`
/// pinning it, and an unpublished `internal` with a dev requirement on it and a git dependency on
/// another package named `alpha`.
const ROOT: &str = "\n[workspace.dependencies]\n# Shared requirement.\nalpha = { path = \"alpha\", version = \"0.1.0\" } # trailing\n";
const BETA: &str = "\n[dependencies]\nalpha.workspace = true\n";
const GAMMA: &str = "\n# The pin stays a pin.\n[dependencies]\nalpha = { path = \"../alpha\", version = \"=0.1.0\" }\n\n[lib]\ncrate-type = [\"staticlib\", \"rlib\"]\n";

impl Fixture {
    /// A workspace of `crates`, each `(name, version line, manifest tail)`, under a root manifest
    /// with `root` appended, committed.
    fn new(root: &str, crates: &[(&str, &str, &str)]) -> Self {
        // A root naming `{base}` commits this fixture's own path, which no copy may share.
        if root.contains("{base}") {
            return Fixture::build(root, crates);
        }
        let dir = seed::copy(&format!("new {root:?} {crates:?}"), || {
            Fixture::build(root, crates)._dir
        });
        Fixture::at(dir)
    }

    /// The fixture laid out in `dir`, with its index's download template pointing there.
    fn at(dir: tempfile::TempDir) -> Self {
        let base = dir.path();
        let fixture = Fixture {
            root: base.join("repo"),
            index: base.join("index"),
            dl: base.join("dl"),
            home: base.join("cargo-home"),
            log: base.join("log"),
            api: Cell::new(Api::Stub),
            _dir: dir,
        };
        write(
            &fixture.index.join("config.json"),
            &json!({"dl": format!("{}/{{crate}}-{{version}}.crate", file_url(&fixture.dl))})
                .to_string(),
        );
        fixture
    }

    fn build(root: &str, crates: &[(&str, &str, &str)]) -> Self {
        let fixture = Fixture::at(tempfile::tempdir().unwrap());
        let base = fixture.root.parent().unwrap();
        let repo = &fixture.root;
        std::fs::create_dir_all(&fixture.dl).unwrap();
        write(&fixture.log, "");

        // Another package named `alpha` at the member's version, from git, so `Cargo.lock` holds
        // an external entry sharing a bumped member's name and version, as moq's does, for the
        // crates naming `{ext}`. No test writes to it, so every fixture shares one.
        let ext = crates
            .iter()
            .any(|(.., tail)| tail.contains("{ext}"))
            .then(|| {
                seed::path("ext", || {
                    let ext = tempfile::tempdir().unwrap();
                    write(
                        &ext.path().join("Cargo.toml"),
                        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
                    );
                    write(&ext.path().join("src/lib.rs"), "pub fn old() {}\n");
                    git_in(ext.path(), &["init", "-q", "-b", "main"]);
                    git_in(ext.path(), &["add", "-A"]);
                    git_in(ext.path(), &["commit", "-q", "-m", "ext"]);
                    ext
                })
            });

        let root = root.replace("{base}", &slashed(base));
        let (root, release) = root.split_at(root.find("[release]").unwrap_or(root.len()));
        if !release.is_empty() {
            write(&repo.join("snek.toml"), release);
        }
        let members: Vec<String> = crates
            .iter()
            .map(|(name, ..)| format!("\"{name}\""))
            .collect();
        write(
            &repo.join("Cargo.toml"),
            &format!(
                "[workspace]\nmembers = [{}]\nresolver = \"3\"\n{}",
                members.join(", "),
                root
            ),
        );
        for (name, version, tail) in crates {
            let tail = match &ext {
                Some(ext) => tail.replace("{ext}", &file_url(ext)),
                None => tail.to_string(),
            };
            write(
                &repo.join(name).join("Cargo.toml"),
                &format!(
                    "[package]\nname = \"{name}\"\n{version}\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"fixture\"\n{tail}"
                ),
            );
            write(&repo.join(name).join("src/lib.rs"), "pub fn f() {}\n");
        }
        write(&repo.join(".gitignore"), "/target\n");
        write(&repo.join("docs.txt"), "docs\n");

        fixture.git(&["init", "-q", "-b", "main"]);
        let status = fixture
            .cargo()
            .args(["generate-lockfile", "--quiet", "--manifest-path"])
            .arg(repo.join("Cargo.toml"))
            .status()
            .unwrap();
        assert!(status.success());
        fixture.commit("chore: init");
        fixture
    }

    /// The `alpha`, `beta`, `gamma`, `internal` workspace.
    fn chain() -> Self {
        Fixture::chain_with(ROOT)
    }

    fn chain_with(root: &str) -> Self {
        Fixture::new(
            root,
            &[
                ("alpha", "version = \"0.1.0\"", ""),
                ("beta", "version = \"0.1.0\"", BETA),
                ("gamma", "version = \"0.1.0\"", GAMMA),
                (
                    "internal",
                    "version = \"0.1.0\"",
                    "publish = false\n\n[dependencies]\nold-alpha = { package = \"alpha\", git = \"{ext}\" }\n\n[dev-dependencies]\nalpha = { path = \"../alpha\", version = \"0.1\" }\n",
                ),
            ],
        )
    }

    fn cargo(&self) -> Command {
        let mut cargo = Command::new(env!("CARGO"));
        isolate(&mut cargo, &self.home);
        cargo
    }

    /// Run the real API checks, for a test whose verdict depends on them.
    fn check_api(&self) {
        self.api.set(Api::Checked);
    }

    /// Skip rustdoc and `cargo-semver-checks` unless this test checks the API.
    fn api(&self, command: &mut Command) {
        if let Api::Stub = self.api.get() {
            command.env("SNEK_RELEASE_TEST_FEATURES_ONLY", "1");
        }
    }

    fn git(&self, args: &[&str]) -> String {
        git_in(&self.root, args)
    }

    fn edit(&self, path: &str, text: &str) {
        write(&self.root.join(path), text);
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.root.join(path)).unwrap()
    }

    fn commit(&self, subject: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", subject]);
        self.git(&["rev-parse", "HEAD"]).trim().to_string()
    }

    /// Publish each publishable crate not yet in the index by hand, as crates.io would, and tag it.
    fn publish_by_hand(&self) {
        let workspace = &self.root;
        let pending: Vec<(String, String)> = members(workspace)
            .into_iter()
            .filter(|(name, version, publish)| *publish && !self.listed(name).contains(version))
            .map(|(name, version, _)| (name, version))
            .collect();
        if !pending.is_empty() {
            let packed = self.root.parent().unwrap().join("packed");
            let mut cargo = self.cargo();
            cargo
                .current_dir(workspace)
                .args([
                    "package",
                    "--no-verify",
                    "--offline",
                    "--quiet",
                    "--target-dir",
                ])
                .arg(&packed)
                .arg("--manifest-path")
                .arg(workspace.join("Cargo.toml"));
            for (name, _) in &pending {
                cargo.args(["-p", name]);
            }
            assert!(cargo.status().unwrap().success());
            for (name, version) in &pending {
                let bytes =
                    std::fs::read(packed.join(format!("package/{name}-{version}.crate"))).unwrap();
                add_to_index(
                    &self.index,
                    &self.dl,
                    json!({"name": name, "vers": version, "deps": [], "features": self.features(name)}),
                    &bytes,
                );
                self.git(&["tag", &format!("{name}-v{version}")]);
            }
        }
        write(&self.log, "");
    }

    /// The `[features]` table of `name`'s manifest, as the index records it.
    fn features(&self, name: &str) -> Value {
        let manifest: toml::Table =
            std::fs::read_to_string(self.root.join(name).join("Cargo.toml"))
                .unwrap()
                .parse()
                .unwrap();
        manifest.get("features").map_or_else(
            || json!({}),
            |features| serde_json::to_value(features).unwrap(),
        )
    }

    /// The versions the index lists for `name`.
    fn listed(&self, name: &str) -> BTreeSet<String> {
        std::fs::read_to_string(self.index.join(index_path(name)))
            .unwrap_or_default()
            .lines()
            .map(|l| {
                serde_json::from_str::<Value>(l).unwrap()["vers"]
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect()
    }

    /// Run `snek release` with `args` against `index`, offline but for that index.
    fn run(&self, args: &[&str], index: &str, env: &[(&str, &str)]) -> Result<String, String> {
        let (stdout, stderr) = self.output(args, index, env);
        stdout.map_err(|()| stderr)
    }

    /// `snek release`'s stdout if it succeeds, and its stderr.
    fn output(
        &self,
        args: &[&str],
        index: &str,
        env: &[(&str, &str)],
    ) -> (Result<String, ()>, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_snek-release"));
        isolate(&mut command, &self.home);
        self.api(&mut command);
        let output = command
            .args(args)
            .args(["--index", index, "--manifest-path"])
            .arg(self.root.join("Cargo.toml"))
            .envs(env.iter().copied())
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        (
            if output.status.success() {
                Ok(stdout)
            } else {
                Err(())
            },
            stderr,
        )
    }

    fn bump(&self) -> Result<Value, String> {
        self.bump_args(&[])
    }

    fn bump_args(&self, extra: &[&str]) -> Result<Value, String> {
        let index = self.index.to_str().unwrap().to_string();
        let args = [["bump", "--json"].as_slice(), extra].concat();
        self.run(&args, &index, &[("CARGO_NET_OFFLINE", "true")])
            .map(|out| serde_json::from_str(&out).unwrap())
    }

    fn plan(&self) -> Value {
        let index = self.index.to_str().unwrap().to_string();
        serde_json::from_str(&self.run(&["plan", "--json"], &index, &[]).unwrap()).unwrap()
    }

    fn events(&self) -> Vec<String> {
        std::fs::read_to_string(&self.log)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// The changed, added, and deleted paths since `HEAD`, untracked files included.
    fn status(&self) -> String {
        self.git(&["status", "--porcelain", "--untracked-files=all"])
    }
}

/// Keep the user's configuration, credentials, and caches, and the harness's clippy wrapper,
/// away from the scratch repositories.
fn isolate(command: &mut Command, home: &Path) {
    // Nix's Cargo wrapper exports a curl override that nextest passes through.
    // Unlike SIP-protected system tools, Nix git, cargo, rustc and cargo-semver-checks
    // all pay for dyld's extra library searches when they inherit it.
    #[cfg(target_os = "macos")]
    command.env_remove("DYLD_LIBRARY_PATH");
    command
        .env("CARGO_HOME", home)
        .env("XDG_CACHE_HOME", home.with_file_name("cache"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t");
    for var in [
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_WARNINGS",
        "RUSTC_WORKSPACE_WRAPPER",
        "CARGO_REGISTRY_TOKEN",
    ] {
        command.env_remove(var);
    }
}

fn git_in(dir: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    isolate(&mut command, Path::new("/nonexistent"));
    let output = command
        .arg("-C")
        .arg(dir)
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// `path` with `/` separators, as file URLs need on Windows too.
fn slashed(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// The `file:` URL of the absolute `path`, such as `file:///C:/dir` on Windows.
fn file_url(path: &Path) -> String {
    format!("file:///{}", slashed(path).trim_start_matches('/'))
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Each workspace member's `(name, version, publishable)`, read from the manifests as Cargo would.
fn members(root: &Path) -> Vec<(String, String, bool)> {
    let read = |dir: &Path| -> toml::Table {
        std::fs::read_to_string(dir.join("Cargo.toml"))
            .unwrap()
            .parse()
            .unwrap()
    };
    let manifest = read(root);
    let workspace = &manifest["workspace"];
    let mut dirs: Vec<PathBuf> = workspace["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|member| {
            let member = member.as_str().unwrap();
            assert!(
                !member.contains('*'),
                "a fixture lists its members without globs"
            );
            root.join(member)
        })
        .collect();
    if manifest.contains_key("package") {
        dirs.insert(0, root.to_path_buf());
    }
    dirs.iter()
        .map(|dir| {
            let manifest = read(dir);
            let package = &manifest["package"];
            let version = match package.get("version") {
                None => "0.0.0",
                Some(toml::Value::String(version)) => version,
                Some(inherited) => {
                    assert_eq!(
                        inherited.get("workspace"),
                        Some(&toml::Value::Boolean(true))
                    );
                    workspace["package"]["version"].as_str().unwrap()
                }
            };
            let publish = match package.get("publish") {
                None => true,
                Some(toml::Value::Boolean(publish)) => *publish,
                Some(registries) => !registries.as_array().unwrap().is_empty(),
            };
            (
                package["name"].as_str().unwrap().to_string(),
                version.to_string(),
                publish,
            )
        })
        .collect()
}

fn index_path(name: &str) -> String {
    match name.len() {
        1 => format!("1/{name}"),
        2 => format!("2/{name}"),
        3 => format!("3/{}/{name}", &name[..1]),
        _ => format!("{}/{}/{name}", &name[..2], &name[2..4]),
    }
}

/// Record `.crate` `bytes` in the index at `entry` with its checksum, and serve it from `dl`.
fn add_to_index(index: &Path, dl: &Path, mut entry: Value, bytes: &[u8]) {
    let (name, vers) = (
        entry["name"].as_str().unwrap().to_string(),
        entry["vers"].as_str().unwrap().to_string(),
    );
    let cksum: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    entry["cksum"] = cksum.into();
    entry["yanked"] = false.into();
    std::fs::write(dl.join(format!("{name}-{vers}.crate")), bytes).unwrap();
    let path = index.join(index_path(&name));
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    text.push_str(&format!("{entry}\n"));
    write(&path, &text);
}

fn krate<'a>(plan: &'a Value, name: &str) -> &'a Value {
    plan["crates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap()
}

/// Each crate's `(name, current, next)`.
fn versions(plan: &Value) -> Vec<(String, String, String)> {
    plan["crates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let s = |k: &str| c[k].as_str().unwrap().to_string();
            (s("name"), s("current"), s("next"))
        })
        .collect()
}

/// Planning the bumped tree again keeps every next version, now each manifest's own.
fn assert_fixed_point(fixture: &Fixture, plan: &Value) {
    let want: Vec<_> = versions(plan)
        .into_iter()
        .map(|(name, _, next)| (name, next.clone(), next))
        .collect();
    assert_eq!(versions(&fixture.plan()), want);
}

/// `Cargo.lock`'s `[[package]]` entries, by `(name, version, source)`.
fn lock_entries(text: &str) -> BTreeMap<(String, String, String), toml::Value> {
    let lock: toml::Table = text.parse().unwrap();
    lock["package"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let s = |k: &str| {
                p.get(k)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            ((s("name"), s("version"), s("source")), p.clone())
        })
        .collect()
}

#[test]
fn patch_bump_edits_only_versions_and_keeps_compatible_requirements() {
    let fixture = Fixture::chain();
    fixture.publish_by_hand();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha): handle the edge");
    let before = |p: &str| fixture.read(p);
    let (alpha, gamma, root, lock) = (
        before("alpha/Cargo.toml"),
        before("gamma/Cargo.toml"),
        before("Cargo.toml"),
        before("Cargo.lock"),
    );

    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.1.1".into()),
            ("beta".into(), "0.1.0".into(), "0.1.0".into()),
            ("gamma".into(), "0.1.0".into(), "0.1.1".into()),
        ]
    );
    assert_eq!(
        fixture.read("alpha/Cargo.toml"),
        alpha.replace("version = \"0.1.0\"", "version = \"0.1.1\"")
    );
    // The pin rejects 0.1.1, so it moves with its operator and comment; the compatible
    // workspace requirement and internal's dev requirement stay.
    assert_eq!(
        fixture.read("gamma/Cargo.toml"),
        gamma
            .replace("version = \"0.1.0\"", "version = \"0.1.1\"")
            .replace("\"=0.1.0\"", "\"=0.1.1\"")
    );
    assert_eq!(fixture.read("Cargo.toml"), root);
    assert_eq!(
        fixture.status(),
        " M Cargo.lock\n M alpha/Cargo.toml\n M gamma/Cargo.toml\n"
    );

    // Only the members' own entries moved; every other entry, the git `alpha` at the members'
    // old version included, keeps its version, source, and checksum.
    let (old, new) = (
        lock_entries(&lock),
        lock_entries(&fixture.read("Cargo.lock")),
    );
    let key = |name: &str, version: &str| (name.to_string(), version.to_string(), String::new());
    let mut expected: BTreeSet<_> = old.keys().cloned().collect();
    for name in ["alpha", "gamma"] {
        assert!(expected.remove(&key(name, "0.1.0")));
        expected.insert(key(name, "0.1.1"));
    }
    assert_eq!(new.keys().cloned().collect::<BTreeSet<_>>(), expected);
    let checksums = |entries: &BTreeMap<(String, String, String), toml::Value>| -> Vec<_> {
        entries
            .iter()
            .filter(|((_, _, source), _)| !source.is_empty())
            .map(|(k, v)| (k.clone(), v.get("checksum").cloned()))
            .collect()
    };
    assert_eq!(checksums(&new), checksums(&old));
    assert!(new.keys().any(|(name, version, source)| name == "alpha"
        && version == "0.1.0"
        && source.starts_with("git+")));

    assert_fixed_point(&fixture, &plan);
}

#[cfg(unix)]
#[test]
fn bump_verifies_dependent_rattle_packages_against_the_staged_registry() {
    let fixture = Fixture::new(
        "",
        &[
            ("alpha", "version = \"0.1.0\"", ""),
            (
                "beta",
                "version = \"0.1.0\"",
                "[dependencies]\nalpha = { path = \"../alpha\", version = \"=0.1.0\" }\n",
            ),
        ],
    );
    for name in ["alpha", "beta"] {
        write(
            &fixture.root.join(name).join("snek.toml"),
            "[rs]\nexports = []\n",
        );
        seed::records(&fixture.root.join(name), &"a".repeat(64));
    }
    let snek = fixture.root.join("tools/snek");
    write(
        &snek,
        "#!/bin/sh\nset -eu\ncase \"$1 $2\" in\n  'rs materialize') mkdir -p \"$3/src/generated\"; printf 'pub fn generated() {}\\n' > \"$3/src/generated/lib.rs\" ;;\n  'rs verify-package') test -f \"$CARGO_HOME/config.toml\"; printf '%s:%s\\n' \"$3\" \"$CARGO_HOME\" >> \"$VERIFY_LOG\" ;;\n  *) exit 1 ;;\nesac\n",
    );
    let mut permissions = std::fs::metadata(&snek).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    std::fs::set_permissions(&snek, permissions).unwrap();

    fixture.commit("feat: add Rattle packages");
    fixture.publish_by_hand();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha): keep compatibility");

    let index = fixture.index.to_str().unwrap().to_string();
    let output = fixture
        .run(
            &["bump", "--json"],
            &index,
            &[
                ("CARGO_NET_OFFLINE", "true"),
                ("SNEK", snek.to_str().unwrap()),
                ("VERIFY_LOG", fixture.log.to_str().unwrap()),
            ],
        )
        .unwrap();
    let plan: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.1.1".into()),
            ("beta".into(), "0.1.0".into(), "0.1.1".into())
        ]
    );
    let verifies = fixture.events();
    assert!(verifies.iter().any(|line| line.starts_with("alpha:")));
    assert!(verifies.iter().any(|line| line.starts_with("beta:")));
    assert!(!fixture.root.join("alpha/src/generated").exists());
    assert!(!fixture.root.join("beta/src/generated").exists());
}

#[test]
fn bump_holds_the_plan_to_its_ceilings_before_it_edits() {
    let fixture = Fixture::new(
        "",
        &[
            ("alpha", "version = \"0.1.0\"", "[features]\nextra = []\n"),
            ("bravo", "version = \"0.1.0\"", ""),
        ],
    );
    fixture.publish_by_hand();
    let refused = |args: &[&str], why: &str| {
        let head = fixture.read("alpha/Cargo.toml");
        let error = fixture.bump_args(args).unwrap_err();
        assert!(error.contains("above its fix ceiling"), "{error}");
        assert!(error.contains(why), "{error}");
        assert_eq!(fixture.read("alpha/Cargo.toml"), head);
        assert!(fixture.status().is_empty());
    };
    // A marker in a commit.
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha)!: f does another thing");
    refused(&["--max", "fix"], "breaking commit");
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);

    // A feature.
    let manifest = fixture.read("alpha/Cargo.toml");
    fixture.edit("alpha/Cargo.toml", &manifest.replace("extra = []\n", ""));
    fixture.commit("fix(alpha): drop a feature");
    refused(&["--max", "fix"], "extra");
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);

    // What `cargo-semver-checks` finds.
    fixture.check_api();
    fixture.edit("alpha/src/lib.rs", "pub fn renamed() {}\n");
    fixture.commit("fix(alpha): rename f");
    fixture.edit("bravo/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(bravo): f");
    refused(&["--max", "fix"], "function alpha::f");
    // The other unit is within the ceiling, whatever this one is.
    refused(
        &["--max", "fix", "--unit", "breaking-alpha"],
        "function alpha::f",
    );
    let plan = fixture
        .bump_args(&["--max", "fix", "--unit", "fix"])
        .unwrap();
    assert_eq!(krate(&plan, "bravo")["next"], "0.1.1");
}

#[test]
fn bump_one_unit_packages_its_crates_and_keeps_disjoint_manifests() {
    let fixture = Fixture::new(
        "\n[release]\npost-bump = [\"sh\", \"-c\", \"echo bumped >> {base}/log\"]\n",
        &[
            ("alpha", "version = \"0.1.0\"", ""),
            ("bravo", "version = \"0.1.0\"", ""),
            ("charlie", "version = \"0.1.0\"", ""),
            ("private", "version = \"0.1.0\"", "publish = false\n"),
        ],
    );
    fixture.publish_by_hand();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha): preserve API (#12)");
    fixture.edit("bravo/src/lib.rs", "pub fn g() {}\n");
    fixture.edit("charlie/src/lib.rs", "pub fn h() {}\n");
    fixture.commit("feat!: rename both APIs (#13)");

    let bravo = fixture.read("bravo/Cargo.toml");
    let charlie = fixture.read("charlie/Cargo.toml");
    let error = fixture.bump_args(&["--unit", "new-private"]).unwrap_err();
    assert!(
        error.contains("no unblocked release unit named \"new-private\""),
        "{error}"
    );
    assert!(fixture.status().is_empty());

    let plan = fixture.bump_args(&["--unit", "fix"]).unwrap();
    assert_eq!(plan["units"][0]["slug"], "fix");
    assert_eq!(plan["units"][0]["commits"][0]["pr"], 12);
    assert_eq!(plan["crates"].as_array().unwrap().len(), 1);
    assert_eq!(krate(&plan, "alpha")["next"], "0.1.1");
    assert_eq!(fixture.read("bravo/Cargo.toml"), bravo);
    assert_eq!(fixture.read("charlie/Cargo.toml"), charlie);
    let packaged = fixture.root.join("target/package");
    assert!(packaged.join("alpha-0.1.1.crate").is_file());
    assert!(!packaged.join("bravo-0.2.0.crate").exists());
    assert!(!packaged.join("charlie-0.2.0.crate").exists());
    assert_eq!(fixture.events(), ["bumped"]);
    fixture.commit("chore(release): alpha 0.1.1");

    let plan = fixture.bump_args(&["--unit", "breaking-bravo"]).unwrap();
    assert_eq!(plan["units"][0]["slug"], "breaking-bravo");
    assert_eq!(plan["crates"].as_array().unwrap().len(), 1);
    assert_eq!(krate(&plan, "bravo")["next"], "0.2.0");
    assert_eq!(fixture.read("charlie/Cargo.toml"), charlie);
    assert!(packaged.join("bravo-0.2.0.crate").is_file());
    assert!(!packaged.join("charlie-0.2.0.crate").exists());
    assert!(!packaged.join("snek-release-staged/alpha-0.1.1").exists());
    assert_eq!(fixture.events(), ["bumped", "bumped"]);
}

#[test]
fn bump_one_unit_repairs_a_private_dev_pin_when_workspace_version_moves() {
    let fixture = Fixture::new(
        "\n[workspace.package]\nversion = \"0.1.0\"\n",
        &[
            ("alpha", "version.workspace = true", ""),
            ("bravo", "version.workspace = true", ""),
            (
                "private",
                "version.workspace = true",
                "publish = false\n\n[dev-dependencies]\nalpha = { path = \"../alpha\", version = \"=0.1.0\" }\n",
            ),
        ],
    );
    fixture.publish_by_hand();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha): preserve API");

    let plan = fixture.bump_args(&["--unit", "fix"]).unwrap();
    assert_eq!(plan["crates"].as_array().unwrap().len(), 2);
    assert_eq!(krate(&plan, "bravo")["next"], "0.1.1");
    assert!(fixture.read("Cargo.toml").contains("version = \"0.1.1\""));
    assert!(
        fixture
            .read("private/Cargo.toml")
            .contains("version = \"=0.1.1\"")
    );
    assert!(lock_entries(&fixture.read("Cargo.lock")).contains_key(&(
        "private".into(),
        "0.1.1".into(),
        "".into()
    )));
    assert!(
        !fixture
            .root
            .join("target/package/private-0.1.1.crate")
            .exists()
    );
}

#[test]
fn partial_bump_resolves_external_dependencies_of_a_published_fallback() {
    let fixture = Fixture::new(
        "",
        &[
            ("alpha", "version = \"0.1.0\"", ""),
            ("beta", "version = \"0.1.0\"", ""),
        ],
    );
    fixture.check_api();
    let base = fixture.root.parent().unwrap();
    let legacy = base.join("legacy");
    write(
        &legacy.join("Cargo.toml"),
        "[package]\nname = \"legacy\"\nversion = \"1.0.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"fixture\"\n",
    );
    write(&legacy.join("src/lib.rs"), "pub fn old() {}\n");
    assert!(
        fixture
            .cargo()
            .current_dir(&legacy)
            .args([
                "package",
                "--allow-dirty",
                "--no-verify",
                "--offline",
                "--quiet"
            ])
            .status()
            .unwrap()
            .success()
    );
    let packed = std::fs::read(legacy.join("target/package/legacy-1.0.0.crate")).unwrap();
    let cache = fixture.home.join("registry/cache/fixture");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("legacy-1.0.0.crate"), &packed).unwrap();
    let vendor = base.join("vendor");
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(packed.as_slice()));
    archive.unpack(&vendor).unwrap();
    let checksum: String = Sha256::digest(&packed)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    write(
        &vendor.join("legacy-1.0.0/.cargo-checksum.json"),
        &json!({"files": {}, "package": checksum}).to_string(),
    );
    fixture.edit(
		".cargo/config.toml",
		&format!(
			"[source.crates-io]\nreplace-with = \"fixture-vendor\"\n[source.fixture-vendor]\ndirectory = {:?}\n",
			slashed(&vendor),
		),
	);
    let beta = fixture.read("beta/Cargo.toml");
    fixture.edit(
        "beta/Cargo.toml",
        &format!("{beta}\n[dependencies]\nlegacy = \"1\"\n"),
    );
    let lock = || {
        assert!(
            fixture
                .cargo()
                .current_dir(&fixture.root)
                .args(["update", "--workspace", "--offline", "--quiet"])
                .status()
                .unwrap()
                .success()
        );
    };
    lock();
    fixture.commit("feat(beta): use legacy");
    fixture.publish_by_hand();

    let beta_index = fixture.index.join(index_path("beta"));
    let mut line: Value =
        serde_json::from_str(&std::fs::read_to_string(&beta_index).unwrap()).unwrap();
    line["deps"] = json!([{"name": "legacy", "req": "^1", "kind": "normal"}]);
    write(&beta_index, &format!("{line}\n"));
    fixture.edit("beta/Cargo.toml", &beta);
    fixture.edit("beta/src/lib.rs", "pub fn f() {}\npub fn g() {}\n");
    fixture.commit("feat(beta): replace legacy");
    let alpha = fixture.read("alpha/Cargo.toml");
    fixture.edit(
        "alpha/Cargo.toml",
        &format!(
            "{alpha}\n[dev-dependencies]\nbeta = {{ path = \"../beta\", version = \"0.1\" }}\n",
        ),
    );
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    lock();
    fixture.commit("fix(alpha): keep compatibility");
    assert!(!fixture.read("Cargo.lock").contains("legacy"));

    let plan = fixture.bump_args(&["--unit", "fix"]).unwrap();
    assert_eq!(plan["crates"].as_array().unwrap().len(), 1);
    let stage = fixture.root.join("target/package/snek-release-staged");
    assert!(stage.join("legacy-1.0.0/Cargo.toml").is_file());
    assert!(stage.join("alpha-0.1.1/Cargo.toml").is_file());
    assert!(!stage.join("beta-0.1.1").exists());
    assert!(!fixture.read("Cargo.lock").contains("legacy"));
}

#[test]
fn breaking_bump_raises_every_rejecting_requirement() {
    let fixture = Fixture::chain();
    fixture.publish_by_hand();
    fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
    fixture.commit("feat(alpha)!: rename f");
    let root = fixture.read("Cargo.toml");
    let internal = fixture.read("internal/Cargo.toml");

    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.2.0".into()),
            ("beta".into(), "0.1.0".into(), "0.1.1".into()),
            ("gamma".into(), "0.1.0".into(), "0.1.1".into()),
        ]
    );
    assert_eq!(krate(&plan, "beta")["recheck"], true);
    assert_eq!(
        fixture.read("Cargo.toml"),
        root.replace(
            "version = \"0.1.0\" } # trailing",
            "version = \"0.2.0\" } # trailing"
        )
    );
    assert!(
        fixture
            .read("gamma/Cargo.toml")
            .contains("version = \"=0.2.0\" }")
    );
    assert_eq!(
        fixture.read("internal/Cargo.toml"),
        internal.replace("version = \"0.1\" }", "version = \"0.2.0\" }")
    );
    let lock = fixture.read("Cargo.lock");
    assert!(lock.contains("\"alpha 0.2.0\""), "{lock}");
    assert_fixed_point(&fixture, &plan);
}

#[test]
fn parked_members_never_enter_the_plan_stage_or_publish_batch() {
    let fixture = Fixture::new(
        "[release]\n[release.crates.parked]\nrelease = false\n",
        &[
            ("parked", "version = \"0.1.0\"", "publish = true\n"),
            (
                "live",
                "version = \"1.0.0\"",
                "[dev-dependencies]\nparked = { path = \"../parked\" }\n",
            ),
        ],
    );
    // A parked package must never be built, looked up for a tag, or registered for first publish.
    fixture.edit("parked/src/lib.rs", "compile_error!(\"parked\");\n");
    fixture.commit("chore: park until verified");
    let index = fixture.index.to_str().unwrap();
    let wanted = [("live".into(), "1.0.0".into(), "1.0.0".into())];
    assert_eq!(versions(&fixture.plan()), wanted);
    let summary = fixture.run(&["plan"], index, &[]).unwrap();
    assert!(
        summary.contains("first publish") && !summary.contains("parked"),
        "{summary}"
    );
    let manifest = fixture.read("parked/Cargo.toml");
    assert_eq!(versions(&fixture.bump().unwrap()), wanted);
    assert_eq!(fixture.read("parked/Cargo.toml"), manifest);
    assert!(
        !fixture
            .root
            .join("target/package/parked-0.1.0.crate")
            .exists()
    );
    let batch = fixture.run(&["publish", "--dry-run"], index, &[]).unwrap();
    assert_eq!(batch.trim(), "live 1.0.0");
    let err = fixture
        .run(&["publish", "--dry-run", "parked@0.1.0"], index, &[])
        .unwrap_err();
    assert!(
        err.contains("parked") && err.contains("release = false"),
        "{err}"
    );
}

#[test]
fn bump_refuses_to_raise_a_parked_requirement_before_editing() {
    let fixture = Fixture::new(
        "[workspace.package]\nversion = \"0.1.3\"\n",
        &[
            ("alpha", "version.workspace = true", ""),
            (
                "live",
                "version.workspace = true",
                "[dependencies]\nalpha = { path = \"../alpha\", version = \"0.1\" }\n",
            ),
        ],
    );
    fixture.publish_by_hand();
    fixture.edit("snek.toml", "[release.crates.alpha]\nrelease = false\n");
    fixture.edit("live/src/lib.rs", "pub fn g() {}\n");
    fixture.commit("feat(live)!: incompatible change");
    let err = fixture.bump().unwrap_err();
    assert!(
        err.contains("workspace version 0.2.0")
            && err.contains("alpha")
            && err.contains("release = false"),
        "{err}"
    );
    assert_eq!(fixture.status(), "");
}

#[test]
fn parked_dependency_can_only_supply_an_existing_registry_version() {
    let fixture = Fixture::new(
        "",
        &[
            ("alpha", "version = \"0.1.0\"", ""),
            (
                "live",
                "version = \"1.0.0\"",
                "[dependencies]\nalpha = { path = \"../alpha\", version = \"0.1\" }\n",
            ),
        ],
    );
    fixture.publish_by_hand();
    fixture.edit("snek.toml", "[release.crates.alpha]\nrelease = false\n");
    fixture.edit(
        "alpha/src/lib.rs",
        "compile_error!(\"only the registry can supply alpha\");\n",
    );
    fixture.edit("live/src/lib.rs", "pub fn f() { alpha::f() }\n");
    fixture.commit("fix(live): call alpha");
    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [("live".into(), "1.0.0".into(), "1.0.1".into())]
    );
    assert!(
        !fixture
            .root
            .join("target/package/alpha-0.1.0.crate")
            .exists()
    );
    fixture.edit(
        "alpha/Cargo.toml",
        &fixture.read("alpha/Cargo.toml").replace("0.1.0", "0.1.1"),
    );
    fixture.edit(
        "live/Cargo.toml",
        &fixture
            .read("live/Cargo.toml")
            .replace("\"0.1\"", "\"0.1.1\""),
    );
    let err = fixture
        .run(&["plan"], fixture.index.to_str().unwrap(), &[])
        .unwrap_err();
    assert!(
        err.contains("alpha") && err.contains("no published version"),
        "{err}"
    );
}

#[test]
fn bump_keeps_inherited_versions_in_lockstep() {
    let fixture = Fixture::new(
        "\n[workspace.package]\nversion = \"0.3.0\"\n",
        &[
            ("first", "version.workspace = true", "publish = false\n"),
            ("left", "version.workspace = true", ""),
            ("right", "version = { workspace = true }", ""),
            ("solo", "version = \"0.3.0\"", ""),
            ("tool", "version.workspace = true", "publish = false\n"),
            (
                "bare",
                "",
                "publish = false\n\n[dev-dependencies]\ntool = { path = \"../tool\", version = \"=0.3.0\" }\n",
            ),
        ],
    );
    fixture.publish_by_hand();
    fixture.edit(
        "first/Cargo.toml",
        &fixture
            .read("first/Cargo.toml")
            .replace("publish = false\n", ""),
    );
    fixture.edit("left/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(left): one side");

    let plan = fixture.bump().unwrap_or_else(|err| panic!("{err}"));
    assert_eq!(
        versions(&plan),
        [
            ("first".into(), "0.3.0".into(), "0.3.1".into()),
            ("left".into(), "0.3.0".into(), "0.3.1".into()),
            ("right".into(), "0.3.0".into(), "0.3.1".into()),
            ("solo".into(), "0.3.0".into(), "0.3.0".into()),
        ]
    );
    assert_eq!(krate(&plan, "first")["kind"], "new");
    assert_eq!(
        krate(&plan, "right")["reasons"],
        json!(["inherits workspace version"])
    );
    assert!(fixture.read("Cargo.toml").contains("version = \"0.3.1\""));
    assert!(
        fixture
            .read("bare/Cargo.toml")
            .contains("version = \"=0.3.1\"")
    );
    assert!(
        fixture
            .read("Cargo.lock")
            .contains("name = \"tool\"\nversion = \"0.3.1\"")
    );
    assert_eq!(
        fixture.status(),
        " M Cargo.lock\n M Cargo.toml\n M bare/Cargo.toml\n"
    );
    assert_fixed_point(&fixture, &plan);
}

/// A build script resolving its own packaged manifest with a nested `cargo metadata`, as
/// cbindgen's `with_crate` does, which fails unless that Cargo resolves every dependency.
const NESTED_METADATA: &str = r#"fn main() {
	let manifest = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("Cargo.toml");
	let out = std::process::Command::new(std::env::var("CARGO").unwrap())
		.args(["metadata", "--format-version", "1", "--manifest-path"])
		.arg(&manifest)
		.output()
		.unwrap();
	assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
"#;

#[test]
fn a_build_script_resolves_unpublished_and_published_siblings() {
    let fixture = Fixture::new(
        "",
        &[
            ("alpha", "version = \"0.1.0\"", ""),
            ("beta", "version = \"0.1.0\"", ""),
            (
                "bindings",
                "version = \"0.1.0\"",
                "\n[dependencies]\nalpha = { path = \"../alpha\", version = \"0.1.0\" }\nbeta = { path = \"../beta\", version = \"0.1.0\" }\n\n[lib]\ncrate-type = [\"staticlib\", \"rlib\"]\n",
            ),
            // Verified against `bindings` from the stage, whose build script then runs there.
            (
                "wrapper",
                "version = \"0.1.0\"",
                "\n[dependencies]\nbindings = { path = \"../bindings\", version = \"0.1.0\" }\n",
            ),
        ],
    );
    fixture.edit("bindings/build.rs", NESTED_METADATA);
    fixture.commit("feat(bindings): generate bindings");
    fixture.publish_by_hand();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.edit("wrapper/src/lib.rs", "pub fn f() { let _ = 2; }\n");
    // A dev-dependency back on its dependent, which packaging one crate at a time must survive.
    let manifest = fixture.read("alpha/Cargo.toml");
    fixture.edit(
		"alpha/Cargo.toml",
		&format!("{manifest}\n[dev-dependencies]\nbindings = {{ path = \"../bindings\", version = \"0.1.0\" }}\n"),
	);
    update_lock(&fixture);
    fixture.commit("fix(alpha): edge");

    // The nested Cargo, offline, finds `alpha` 0.1.1 only in the packaged batch and `beta` 0.1.0
    // only as published.
    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.1.1".into()),
            ("beta".into(), "0.1.0".into(), "0.1.0".into()),
            ("bindings".into(), "0.1.0".into(), "0.1.1".into()),
            ("wrapper".into(), "0.1.0".into(), "0.1.1".into()),
        ]
    );
    assert_eq!(
        fixture.status(),
        " M Cargo.lock\n M alpha/Cargo.toml\n M bindings/Cargo.toml\n M wrapper/Cargo.toml\n"
    );
}

#[test]
fn a_versioned_dev_dependency_packages_after_its_sibling() {
    // `alpha` sorts first and depends on `beta` only for its tests, by version, so `cargo package`
    // keeps the requirement and needs `beta`'s next version staged before `alpha`.
    let fixture = Fixture::new(
        "\n[workspace.dependencies]\nbeta = { path = \"beta\", version = \"0.1.0\" }\n",
        &[
            (
                "alpha",
                "version = \"0.1.0\"",
                "\n[dev-dependencies]\nbeta.workspace = true\n",
            ),
            ("beta", "version = \"0.1.0\"", ""),
        ],
    );
    fixture.publish_by_hand();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha): edge");
    fixture.edit("beta/src/lib.rs", "pub fn g() {}\n");
    fixture.commit("feat(beta)!: rename f");

    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.1.1".into()),
            ("beta".into(), "0.1.0".into(), "0.2.0".into()),
        ]
    );
    assert!(fixture.read("Cargo.toml").contains("version = \"0.2.0\" }"));
    assert_fixed_point(&fixture, &plan);
}

/// Bring `Cargo.lock` up to date with the manifests, offline.
fn update_lock(fixture: &Fixture) {
    let status = fixture
        .cargo()
        .args([
            "update",
            "--workspace",
            "--offline",
            "--quiet",
            "--manifest-path",
        ])
        .arg(fixture.root.join("Cargo.toml"))
        .status()
        .unwrap();
    assert!(status.success());
}

/// `crates`, published at 0.1.0 with the workspace requiring each, then given `dev` as
/// `(crate, dev-dependencies table body)`.
fn dev_linked(crates: &[(&str, &str)], dev: &[(&str, &str)]) -> Fixture {
    let root: String = crates
        .iter()
        .map(|(name, _)| format!("{name} = {{ path = \"{name}\", version = \"0.1.0\" }}\n"))
        .collect();
    let members: Vec<(&str, &str, &str)> = crates
        .iter()
        .map(|(name, extra)| (*name, "version = \"0.1.0\"", *extra))
        .collect();
    let fixture = Fixture::new(&format!("\n[workspace.dependencies]\n{root}"), &members);
    fixture.publish_by_hand();
    for (name, table) in dev {
        let path = format!("{name}/Cargo.toml");
        let manifest = fixture.read(&path);
        fixture.edit(&path, &format!("{manifest}\n[dev-dependencies]\n{table}"));
    }
    update_lock(&fixture);
    fixture.commit("test: dev-dependencies");
    fixture
}

#[test]
fn a_forwarded_feature_stages_the_older_version_that_has_it() {
    // `beta` 0.1.0 has `new`; the published 0.1.1 dropped it, and the workspace has it back. `alpha`
    // tests with `beta/new` and, the first of two mutual dev-dependents, packages before `beta`
    // from the published 0.1.0, which must be staged beside the latest 0.1.1.
    let fixture = dev_linked(&[("alpha", ""), ("beta", "\n[features]\nnew = []\n")], &[]);
    let with_new = fixture.read("beta/Cargo.toml");
    fixture.edit(
        "beta/Cargo.toml",
        &with_new
            .replace("new = []\n", "")
            .replace("0.1.0\"\n", "0.1.1\"\n"),
    );
    update_lock(&fixture);
    fixture.commit("fix(beta): drop new");
    fixture.publish_by_hand();
    fixture.edit(
        "beta/Cargo.toml",
        &format!(
            "{}\n[dev-dependencies]\nalpha.workspace = true\n",
            with_new.replace("0.1.0\"\n", "0.1.1\"\n")
        ),
    );
    fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.edit(
        "alpha/Cargo.toml",
        &format!(
            "{}\n[features]\nf = [\"beta/new\"]\n\n[dev-dependencies]\nbeta.workspace = true\n",
            fixture.read("alpha/Cargo.toml")
        ),
    );
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    update_lock(&fixture);
    fixture.commit("fix: edges");

    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.1.1".into()),
            ("beta".into(), "0.1.1".into(), "0.1.2".into()),
        ]
    );
}

#[test]
fn a_forwarded_feature_no_published_version_has_is_refused_up_front() {
    // `beta` has `new` but its index entry lists none, and it does not release, so nothing could
    // ever give `alpha`'s package the feature.
    let fixture = dev_linked(&[("alpha", ""), ("beta", "\n[features]\nnew = []\n")], &[]);
    let path = fixture.index.join(index_path("beta"));
    write(
        &path,
        &std::fs::read_to_string(&path)
            .unwrap()
            .replace("\"features\":{\"new\":[]}", "\"features\":{}"),
    );
    fixture.edit(
		"alpha/Cargo.toml",
		&format!(
			"{}\n[features]\nf = [\"b/new\"]\n\n[dev-dependencies]\nb = {{ package = \"beta\", path = \"../beta\", version = \"0.1.0\" }}\n",
			fixture.read("alpha/Cargo.toml")
		),
	);
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    update_lock(&fixture);
    fixture.commit("fix(alpha): test with new");

    let error = fixture.bump().unwrap_err();
    assert!(
		error.contains("alpha depends on b (beta) ^0.1.0 with features new, which no published version provides"),
		"{error}"
	);
}

/// `alpha` and `beta`, each a versioned dev-dependency of the other.
fn mutual() -> Fixture {
    dev_linked(
        &[("alpha", ""), ("beta", "")],
        &[
            ("alpha", "beta.workspace = true\n"),
            ("beta", "alpha.workspace = true\n"),
        ],
    )
}

#[test]
fn a_crate_outside_the_batch_never_waits_in_the_order() {
    // `alpha` tests with `beta`, which depends on `alpha`; only `beta` releases, so `alpha`'s
    // raised requirement on the unreleased `beta` 0.2.0 orders nothing.
    let fixture = dev_linked(
        &[
            ("alpha", ""),
            ("beta", "\n[dependencies]\nalpha.workspace = true\n"),
        ],
        &[("alpha", "beta.workspace = true\n")],
    );
    fixture.edit("beta/src/lib.rs", "pub fn g() {}\n");
    fixture.commit("feat(beta)!: rename f");

    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.1.0".into()),
            ("beta".into(), "0.1.0".into(), "0.2.0".into()),
        ]
    );
    assert_fixed_point(&fixture, &plan);
}

#[test]
fn a_dev_dependency_off_the_cycle_still_waits_for_its_sibling() {
    off_the_cycle_alpha("[dev-dependencies]\nbeta = { workspace = true, features = [\"new\"] }\n");
}

#[test]
fn a_feature_forwarded_to_a_dev_dependency_waits_for_its_sibling() {
    off_the_cycle_alpha(
        "[features]\nf = [\"beta/new\"]\n\n[dev-dependencies]\nbeta.workspace = true\n",
    );
}

#[test]
fn a_feature_forwarded_to_a_renamed_dev_dependency_waits_for_its_sibling() {
    off_the_cycle_alpha(
        "[features]\nf = [\"b/new\"]\n\n[dev-dependencies]\nb = { package = \"beta\", path = \"../beta\", version = \"0.1.0\" }\n",
    );
}

/// `beta` and `gamma` test with each other, which only relaxing one of them can order; `alpha`
/// tests with a feature only `beta`'s next version has, requested as `alpha_tail` says, so it
/// must still wait for `beta`.
fn off_the_cycle_alpha(alpha_tail: &str) {
    let fixture = dev_linked(
        &[("alpha", ""), ("beta", ""), ("gamma", "")],
        &[
            ("beta", "gamma.workspace = true\n"),
            ("gamma", "beta.workspace = true\n"),
        ],
    );
    let beta = fixture.read("beta/Cargo.toml");
    fixture.edit(
        "beta/Cargo.toml",
        &format!("{beta}\n[features]\nnew = []\n"),
    );
    fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.edit("gamma/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    let alpha = fixture.read("alpha/Cargo.toml");
    fixture.edit("alpha/Cargo.toml", &format!("{alpha}\n{alpha_tail}"));
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    update_lock(&fixture);
    fixture.commit("fix: edges");

    let partial = fixture.plan();
    assert!(
        partial["blocked"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| { c["name"] == "alpha" && c["blocked_by"] == json!(["additive-beta"]) })
    );
    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.1.1".into()),
            ("beta".into(), "0.1.0".into(), "0.1.1".into()),
            ("gamma".into(), "0.1.0".into(), "0.1.1".into()),
        ]
    );
    assert_fixed_point(&fixture, &plan);
}

#[test]
fn mutual_dev_dependencies_publish_the_one_a_published_version_meets_first() {
    // `beta`'s requirement on `alpha` still accepts the published 0.1.0, so `beta` goes first,
    // though `alpha` sorts first and its requirement on `beta` rises to 0.2.0.
    let fixture = mutual();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha): edge");
    fixture.edit("beta/src/lib.rs", "pub fn g() {}\n");
    fixture.commit("feat(beta)!: rename f");

    let plan = fixture.bump().unwrap();
    assert_eq!(
        versions(&plan),
        [
            ("alpha".into(), "0.1.0".into(), "0.1.1".into()),
            ("beta".into(), "0.1.0".into(), "0.2.0".into()),
        ]
    );
    assert_fixed_point(&fixture, &plan);
}

#[test]
fn mutual_dev_dependencies_no_published_version_meets_are_refused() {
    let fixture = mutual();
    fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
    fixture.edit("beta/src/lib.rs", "pub fn g() {}\n");
    fixture.commit("feat!: rename f");

    let error = fixture.bump().unwrap_err();
    assert!(
        error.contains("no publish order among [\"alpha\", \"beta\"]")
            && error.contains("alpha on beta ^0.2.0, beta on alpha ^0.2.0"),
        "{error}"
    );
}

/// The fixture with `alpha` published and a fix committed, with `post-bump` running `script`.
fn hooked(script: &str) -> Fixture {
    let root = format!("{ROOT}\n[release]\npost-bump = [\"sh\", \"-c\", {script:?}]\n");
    let fixture = Fixture::new(&root, &[("alpha", "version = \"0.1.0\"", "")]);
    fixture.publish_by_hand();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha): edge");
    fixture
}

#[test]
fn post_bump_runs_after_the_edits_and_a_failure_leaves_the_tree() {
    let fixture = hooked("grep ^version alpha/Cargo.toml > generated.txt");
    fixture.bump().unwrap();
    assert_eq!(fixture.read("generated.txt"), "version = \"0.1.1\"\n");

    let fixture = hooked("echo junk > generated.txt; exit 3");
    let err = fixture.bump().unwrap_err();
    assert!(err.contains("post-bump failed"), "{err}");
    assert!(err.contains("git reset --hard && git clean -fd"), "{err}");
    assert!(
        fixture
            .read("alpha/Cargo.toml")
            .contains("version = \"0.1.1\"")
    );
    assert_eq!(fixture.read("generated.txt"), "junk\n");
}

#[test]
fn a_bump_waits_for_another_sharing_its_target_dir() {
    let fixture = hooked("true");
    let target = fixture.root.join("target");
    let path = target.join("snek-release/bump.lock");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let held = std::fs::File::create(&path).unwrap();
    held.lock().unwrap();

    let mut command = Command::new(env!("CARGO_BIN_EXE_snek-release"));
    isolate(&mut command, &fixture.home);
    fixture.api(&mut command);
    let mut bump = command
        .args([
            "bump",
            "--index",
            fixture.index.to_str().unwrap(),
            "--manifest-path",
        ])
        .arg(fixture.root.join("Cargo.toml"))
        .env("CARGO_NET_OFFLINE", "true")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stderr = BufReader::new(bump.stderr.take().unwrap());
    let mut seen = String::new();
    loop {
        let mut line = String::new();
        assert_ne!(
            stderr.read_line(&mut line).unwrap(),
            0,
            "bump never waited: {seen}"
        );
        seen.push_str(&line);
        if line.starts_with("waiting for another bump to release") {
            break;
        }
    }
    // Waiting, it has touched neither the stage nor its config.
    assert!(!target.join("package/snek-release-staged").exists());
    assert!(!target.join("package/.cargo/config.toml").exists());

    drop(held);
    stderr.read_to_string(&mut seen).unwrap();
    assert!(bump.wait().unwrap().success(), "{seen}");
    assert!(
        fixture
            .read("alpha/Cargo.toml")
            .contains("version = \"0.1.1\"")
    );
}

#[test]
fn a_dirty_tree_or_pending_operation_is_refused() {
    let fixture = hooked("true");
    fixture.edit("docs.txt", "scratch\n");
    fixture.edit("untracked.txt", "scratch\n");
    let status = fixture.status();
    let err = fixture.bump().unwrap_err();
    assert!(err.contains("nothing to commit"), "{err}");
    assert!(
        err.contains("docs.txt") && err.contains("untracked.txt"),
        "{err}"
    );
    assert_eq!(fixture.status(), status);
    assert!(!fixture.read("alpha/Cargo.toml").contains("0.1.1"));

    // A merge that changes nothing leaves the tree clean but `MERGE_HEAD` pending.
    let fixture = hooked("true");
    fixture.git(&["checkout", "-q", "-b", "side", "HEAD~1"]);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "side"]);
    fixture.git(&["checkout", "-q", "main"]);
    fixture.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    assert_eq!(fixture.status(), "");
    let err = fixture.bump().unwrap_err();
    assert!(err.contains("a merge is in progress"), "{err}");
    assert!(!fixture.read("alpha/Cargo.toml").contains("0.1.1"));

    // A cherry-pick sequence whose conflict was committed by hand: no `CHERRY_PICK_HEAD`, a
    // clean tree, and picks still queued.
    let fixture = hooked("true");
    fixture.git(&["checkout", "-q", "-b", "side", "HEAD~1"]);
    fixture.edit("docs.txt", "side\n");
    fixture.commit("docs: side");
    fixture.edit("notes.txt", "queued\n");
    fixture.commit("docs: queued");
    fixture.git(&["checkout", "-q", "main"]);
    fixture.edit("docs.txt", "main\n");
    fixture.commit("docs: main");
    let mut pick = Command::new("git");
    isolate(&mut pick, &fixture.home);
    let picked = pick
        .current_dir(&fixture.root)
        .args(["cherry-pick", "side~1", "side"])
        .output()
        .unwrap();
    assert!(!picked.status.success());
    fixture.edit("docs.txt", "resolved\n");
    fixture.git(&["add", "docs.txt"]);
    fixture.git(&["commit", "-q", "--no-edit"]);
    assert_eq!(fixture.status(), "");
    let err = fixture.bump().unwrap_err();
    assert!(
        err.contains("a cherry-pick or revert sequence is in progress"),
        "{err}"
    );

    // `--locked` needs a committed lockfile.
    let fixture = hooked("true");
    fixture.edit(".gitignore", "/target\nCargo.lock\n");
    fixture.git(&["rm", "-q", "--cached", "Cargo.lock"]);
    fixture.commit("chore: ignore the lockfile");
    let err = fixture.bump().unwrap_err();
    assert!(err.contains("no committed Cargo.lock"), "{err}");
    assert!(!fixture.read("alpha/Cargo.toml").contains("0.1.1"));
}
