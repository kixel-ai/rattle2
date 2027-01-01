//! Exercise the CLI against real Git blobs and the pinned Rattle/AnTT.
use serde_json::Value;
use std::fs;
use std::process::Command;
use tempfile::TempDir;

const AUTO: &str = "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n";
const LAW: &str = "rattle/numbers/lemmas/Law.antt";
const PROOF: &str = "rattle/caller/proofs/Lib.antt";
const SOURCE: &str = "rattle/numbers/src/lib.rt";
const CALL: &str = "pub fn call() -> u8\n    ensures { result ≡ 1 }\n{\n    numbers::value()\n}\n";

struct Checkout(TempDir);

impl Checkout {
    fn new() -> Self {
        let repo = Self(tempfile::tempdir().unwrap());
        repo.git(&["init", "-q"]);
        repo.write("snek.toml", "repository = \"local/libraries\"\n");
        repo.write("rattle/numbers/snek.toml", "");
        repo.write("rattle/numbers/proofs/Lib.antt", AUTO);
        repo.write("rattle/numbers/specs/Lib.antt", "pub mod Lemmas\n");
        repo.write("rattle/numbers/specs/Lemmas.antt", "pub mod Law\n");
        repo.write(
            SOURCE,
            "pub fn value() -> u8 ensures { result ≡ 1 } { 1 }\n",
        );
        repo.write(LAW, "from RattleGenerated.Prelude use ℕ, refl, ◌≡◌\npub law : (n : ℕ) → n ≡ n\nlaw n = refl\n");
        repo.write("rattle/caller/snek.toml", "deps = [\"numbers\"]\n");
        repo.write("rattle/caller/src/lib.rt", CALL);
        repo.write(PROOF, format!("{AUTO}from RattleGenerated.Prelude use ℕ, ◌≡◌\nfrom Rattle.numbers.specs.Lemmas.Law use law\npub witness : (n : ℕ) → n ≡ n\nwitness n = law n\n"));
        // Any attempt to prove this unrelated crate fails.
        repo.write("rattle/unrelated/snek.toml", "");
        repo.write("rattle/unrelated/src/lib.rt", "invalid Rattle");
        repo.write(
            ".gitattributes",
            "proofs/** export-ignore\nrattle/caller/proofs/** export-ignore\n",
        );
        repo.commit();
        repo
    }

    fn write(&self, path: &str, text: impl AsRef<str>) {
        let file = self.0.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text.as_ref()).unwrap();
    }

    fn git(&self, args: &[&str]) -> String {
        let mut git = Command::new("git");
        for (name, _) in std::env::vars_os() {
            if name.as_encoded_bytes().starts_with(b"GIT_") {
                git.env_remove(name);
            }
        }
        let out = git
            .current_dir(self.0.path())
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=a@example.com",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().into()
    }

    fn commit(&self) -> String {
        self.git(&["add", "snek.toml", "rattle", ".gitattributes"]);
        self.git(&["commit", "-qm", "fixture"]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn run(&self, args: &[&str], code: i32) -> Value {
        let mut command = Command::new(env!("CARGO_BIN_EXE_snek"));
        let cache = self.0.path().join("cache");
        if cache.exists() {
            command.env("XDG_CACHE_HOME", cache);
        }
        let out = command
            .current_dir(self.0.path())
            .env_remove("CARGO_MANIFEST_DIR")
            .env_remove("SNEK_SEED_CACHE")
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn audit(&self, base: &str, code: i32) -> Value {
        let report = self.run(&["audit", "callers", "numbers", "--against", base], code);
        assert_eq!(report["schema_version"], 1);
        assert_eq!(report["ok"], code == 0);
        assert_eq!(report["baseline"], base);
        assert_eq!(report["candidate"], self.git(&["rev-parse", "HEAD"]));
        assert_eq!(report["callers"].as_array().unwrap().len(), 1);
        let caller = &report["callers"][0];
        assert_eq!(caller["crate"], "caller");
        caller.clone()
    }
}

#[test]
#[ignore = "needs the pinned proving toolchain"]
fn same_caller_despite_compatible_and_coordinated_edits() {
    let repo = Checkout::new();
    let base = repo.git(&["rev-parse", "HEAD"]);
    repo.run(&["prove", "caller"], 0);
    repo.write(
        SOURCE,
        "pub fn value() -> u8 ensures { result ≡ 1 } { let x = 1u8; x }\n",
    );
    repo.commit();
    assert_eq!(repo.audit(&base, 0)["status"], "pass");

    repo.write(LAW, "from RattleGenerated.Prelude use ℕ, refl, ◌≡◌\npub law : (n m : ℕ) → n ≡ n\nlaw n _ = refl\n");
    let old = fs::read_to_string(repo.0.path().join(PROOF)).unwrap();
    repo.write(PROOF, old.replace("law n", "law n n"));
    repo.commit();
    repo.run(&["prove", "caller"], 0);
    let caller = repo.audit(&base, 1);
    assert_eq!(caller["status"], "regressed");
    assert_eq!(caller["candidate"]["open_goals"], 0);
    let site = &caller["regressions"][0];
    assert_eq!(site["crate"], "caller");
    assert_eq!(site["file"], PROOF);
    assert_eq!(site["line"], 5);
    assert_eq!(site["fn"], "witness");
    assert_eq!(site["source_line"], "witness n = law n");
    assert!(site["error"].as_str().unwrap().contains("expected type"));
}

#[test]
#[ignore = "needs the pinned proving toolchain"]
fn open_goals_and_preexisting_failures() {
    let repo = Checkout::new();
    let base = repo.git(&["rev-parse", "HEAD"]);
    repo.write(
        SOURCE,
        "pub fn value() -> u8 ensures { result ≡ 2 } { 2 }\n",
    );
    let broken = repo.commit();
    let caller = repo.audit(&base, 1);
    assert_eq!(caller["candidate"]["open_goals"], 1);
    let site = &caller["regressions"][0];
    assert_eq!(site["fn"], "call");
    assert_eq!(site["goal"], "returns");
    assert_eq!(site["file"], "rattle/caller/src/lib.rt");
    assert_eq!(site["line"], 4);
    assert_eq!(site["source_line"], "numbers::value()");
    let same = repo.audit(&broken, 0);
    assert_eq!(same["status"], "still-failing");
    assert_eq!(same["regressions"], serde_json::json!([]));
    repo.write(LAW, "from RattleGenerated.Prelude use ℕ, refl, ◌≡◌\npub law : (n m : ℕ) → n ≡ n\nlaw n _ = refl\n");
    repo.commit();
    let other = repo.audit(&broken, 1);
    assert_eq!(other["status"], "still-failing");
    assert_eq!(other["regressions"][0]["file"], PROOF);
    let hand_failure = repo.git(&["rev-parse", "HEAD"]);
    repo.write(LAW, "from RattleGenerated.Prelude use ℕ, refl, ◌≡◌\npub law : (n m k : ℕ) → n ≡ n\nlaw n _ _ = refl\n");
    repo.commit();
    let changed = repo.audit(&hand_failure, 0);
    assert_eq!(changed["status"], "still-failing");
    assert_ne!(
        changed["baseline"]["failures"],
        changed["candidate"]["failures"]
    );
    assert_eq!(changed["regressions"], serde_json::json!([]));
    let fixed = repo.run(
        &[
            "audit",
            "callers",
            "numbers",
            "--against",
            &broken,
            "--candidate",
            &base,
        ],
        0,
    );
    assert_eq!(fixed["callers"][0]["status"], "fixed");
}

#[test]
#[ignore = "needs the pinned proving toolchain"]
fn downstream_pins_and_transitive_program_use_frozen_sources() {
    let repo = Checkout::new();
    let base = repo.git(&["rev-parse", "HEAD"]);
    repo.write("rattle/numbers/snek.toml", "deps = [\"internal\"]\n");
    repo.write("rattle/internal/snek.toml", "");
    repo.write(
        "rattle/internal/src/lib.rt",
        "pub fn two() -> u8 ensures { result ≡ 2 } { 2 }\n",
    );
    repo.write("rattle/internal/proofs/Lib.antt", AUTO);
    repo.write(
        SOURCE,
        "pub fn value() -> u8 ensures { result ≡ 2 } { internal::two() }\n",
    );
    repo.commit();
    let down = Checkout(tempfile::tempdir().unwrap());
    down.write("snek.toml",format!("repository = \"local/users\"\n[external.numbers]\ngit = \"https://github.com/local/libraries\"\nrev = \"{base}\"\npath = \"rattle/numbers\"\n"));
    down.write("rattle/consumer/snek.toml", "deps = [\"numbers\"]\n");
    down.write("rattle/consumer/src/lib.rt", CALL);
    down.write("rattle/consumer/proofs/Lib.antt", AUTO);
    down.write("rattle/app/snek.toml", "program-deps = [\"consumer\"]\n");
    down.write(
        "rattle/app/src/main.rt",
        "fn main() -> u8 { consumer::call() }\n",
    );
    down.write("rattle/app/proofs/Lib.antt", AUTO);
    let path = down.0.path().to_str().unwrap();
    let found = repo.run(
        &[
            "audit",
            "callers",
            "--against",
            &base,
            "numbers",
            "--caller-repo",
            path,
        ],
        1,
    );
    let all = found["callers"].as_array().unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all[1]["crate"], "app");
    assert_eq!(all[2]["crate"], "consumer");
    for caller in &all[1..] {
        assert_eq!(caller["repo"], path);
        assert_eq!(caller["status"], "regressed", "{caller}");
        assert_eq!(caller["regressions"][0]["crate"], "consumer");
    }
    assert!(!down.0.path().join(".tmp").exists());
}

#[test]
fn audit_requires_a_proving_host_and_a_library() {
    let repo = Checkout::new();
    repo.write("rattle/entry/snek.toml", "");
    repo.write("rattle/entry/src/main.rt", "fn main() -> u8 { 0 }\n");
    repo.commit();
    let error = repo.run(&["audit", "callers", "--against", "HEAD", "entry"], 2);
    assert_eq!(error["command"], "audit callers");
    let message = error["error"].as_str().unwrap();
    if cfg!(any(
        all(target_arch = "x86_64", target_os = "linux"),
        all(
            feature = "llvm",
            target_arch = "aarch64",
            any(target_os = "linux", target_os = "macos")
        )
    )) {
        assert!(message.contains("not a local library"), "{message}");
    } else {
        for host in ["x86_64-linux", "aarch64-linux", "aarch64-darwin"] {
            assert!(message.contains(host));
        }
    }
}

#[test]
#[ignore = "needs the pinned proving toolchain"]
fn unavailable_glue_does_not_hide_handwritten_callers() {
    let repo = Checkout::new();
    repo.write(
        "rattle/numbers_c/snek.toml",
        "generated = { from = \"numbers\", lang = \"c\" }\ndeps = [\"numbers\"]\n",
    );
    let base = repo.commit();
    let report = repo.run(&["audit", "callers", "--against", &base, "numbers"], 2);
    assert_eq!(report["ok"], false);
    assert_eq!(report["complete"], false);
    assert_eq!(report["callers"][0]["status"], "pass");
    assert_eq!(report["callers"][1]["crate"], "numbers_c");
    assert_eq!(report["callers"][1]["status"], "unsupported");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
#[ignore = "needs the pinned proving toolchain"]
fn native_foreign_program_needs_a_linked_image() {
    let repo = Checkout::new();
    repo.write("rattle/client/snek.toml", "deps = [\"numbers\"]\n[foreign]\nimage = \"link.sh\"\nsources = [\"client.c\"]\naxioms = \"client.axioms\"\nstack = 1048576\n");
    repo.write(
        "rattle/client/src/main.rt",
        "fn main() -> u8 { numbers::value() }\n",
    );
    let base = repo.commit();
    let report = repo.run(&["audit", "callers", "--against", &base, "numbers"], 2);
    assert_eq!(report["ok"], false);
    assert_eq!(report["callers"][0]["status"], "pass");
    assert_eq!(report["callers"][1]["status"], "unsupported");
    assert!(
        report["callers"][1]["error"]
            .as_str()
            .unwrap()
            .contains("linked [foreign] image")
    );
}

#[test]
#[ignore = "needs the pinned proving toolchain"]
fn a_named_downstream_must_contribute_callers() {
    let repo = Checkout::new();
    let down = Checkout::new();
    let path = down.0.path().to_str().unwrap();
    let error = repo.run(
        &[
            "audit",
            "callers",
            "--against",
            "HEAD",
            "numbers",
            "--caller-repo",
            path,
        ],
        2,
    );
    assert!(error["error"].as_str().unwrap().contains(path));
}

#[cfg(unix)]
#[test]
#[ignore = "needs the pinned proving toolchain"]
fn cached_intermediate_and_shared_pin_are_frozen() {
    use std::os::unix::fs::symlink;
    let repo = Checkout::new();
    let cache = repo.0.path().join("cache/snek");
    fs::create_dir_all(cache.join("git")).unwrap();
    let home = std::env::var_os("XDG_CACHE_HOME")
        .filter(|it| !it.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::home_dir().unwrap().join(".cache"));
    for name in ["rattle", "runners"] {
        let source = home.join("snek").join(name);
        if source.exists() {
            symlink(source, cache.join(name)).unwrap();
        }
    }
    let pin = |name: &str, rev: &str| {
        format!(
            "[external.{name}]\ngit = \"https://github.com/local/other\"\nrev = \"{rev}\"\npath = \"rattle/{name}\"\n"
        )
    };
    let dependency = |name: &str, root: &str, entry: &str, body: &str| {
        let other = Checkout(tempfile::tempdir().unwrap());
        other.git(&["init", "-q"]);
        other.write(".gitattributes", "");
        other.write("snek.toml", root);
        other.write(&format!("rattle/{name}/snek.toml"), entry);
        other.write(&format!("rattle/{name}/src/lib.rt"), body);
        other.write(&format!("rattle/{name}/proofs/Lib.antt"), AUTO);
        let rev = other.commit();
        fs::rename(other.0.keep(), cache.join("git").join(&rev)).unwrap();
        pin(name, &rev)
    };
    let common = dependency("common", "", "", "pub fn zero() -> u8 { 0 }\n");
    // Only the baseline pins bridge. It shares common with the downstream.
    let bridge = dependency(
        "bridge",
        &common,
        "deps = [\"common\"]\n",
        "pub fn relay() -> u8 { common::zero() }\n",
    );
    repo.write(
        "snek.toml",
        format!("repository = \"local/libraries\"\n{common}{bridge}"),
    );
    repo.write(
        "rattle/numbers/snek.toml",
        "deps = [\"common\", \"bridge\"]\n",
    );
    let base = repo.commit();
    let middle = dependency(
        "middle",
        &format!(
            "[external.numbers]\ngit = \"https://github.com/LOCAL/Libraries.git/\"\nrev = \"{base}\"\npath = \"rattle/numbers\"\n"
        ),
        "deps = [\"numbers\"]\n",
        CALL,
    );
    repo.write(
        SOURCE,
        "pub fn value() -> u8 ensures { result ≡ 2 } { 2 }\n",
    );
    repo.commit();
    let down = Checkout(tempfile::tempdir().unwrap());
    down.write("snek.toml", format!("{middle}{common}"));
    down.write("rattle/app/snek.toml", "deps = [\"middle\", \"common\"]\n");
    down.write(
        "rattle/app/src/lib.rt",
        "pub fn user() -> u8 { middle::call() }\n",
    );
    down.write("rattle/app/proofs/Lib.antt", AUTO);
    let path = down.0.path().to_str().unwrap();
    let found = repo.run(
        &[
            "audit",
            "callers",
            "--against",
            &base,
            "numbers",
            "--caller-repo",
            path,
        ],
        1,
    );
    let app = &found["callers"][1];
    assert_eq!(app["crate"], "app");
    assert_eq!(app["status"], "regressed", "{app}");
    assert_eq!(app["regressions"][0]["crate"], "middle");
    assert_eq!(app["regressions"][0]["line"], 4);
}

#[test]
#[ignore = "needs the pinned proving toolchain"]
fn stand_in_contract_changes_are_located() {
    let repo = Checkout::new();
    repo.write("rattle/caller/snek.toml", "deps = [\"numbers\"]\n[rs]\nexports = [\"caller::call\"]\nno-interp-reason = \"Fixture for stand-in contracts.\"\n[rs.stand-ins]\nnumbers = \"stand_ins::numbers\"\n");
    repo.write(
        "rattle/caller/src/main.rt",
        format!("{CALL}fn main() -> u8 {{ call() }}\n"),
    );
    repo.write("rattle/caller/stand-ins.axioms", "the translation to Rust holds only if the module in the place of each crate keeps these contracts and none of these functions unwinds, and nothing here is proven of Rust\n\naxiom numbers::value, of `::stand_ins::numbers::value`\n    // Why: this fixture compares the declared contract.\n    pub fn value() -> u8 ensures { result ≡ 1 }\n");
    let base = repo.commit();
    repo.write(
        SOURCE,
        "pub fn value() -> u8 ensures { result ≡ 1 } ensures { result < 2 } { 1 }\n",
    );
    repo.commit();
    let caller = repo.audit(&base, 1);
    assert_eq!(caller["status"], "regressed", "{caller}");
    let site = &caller["regressions"][0];
    assert_eq!(site["file"], "rattle/caller/stand-ins.axioms");
    assert_eq!(site["line"], 5);
    assert_eq!(site["fn"], "numbers::value");
}
