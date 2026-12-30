//! `snek fmt` with the formatters of the pinned bundle, in a repository of its own. It needs the toolchain, so a plain `cargo test` leaves
//! it out: `just test-fmt` runs it. All of this is tested, and nothing here is proven.
#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

const ROUGH: &str = "pub fn a( x : u8 )->u8 { x }\n";
const SMOOTH: &str = "pub fn a(x: u8) -> u8 {\n    x\n}\n";

/// How AnTT lays out this proof depends on how `◌++◌` and `◌∙◌` bind, which only the logic's own library says.
const ROUGH_PROOF: &str = "from std.List use List, ◌++◌\nfrom std.Path use ◌≡◌, ◌∙◌\n\npub both : {A : Type 0} → {a b c : List A} →   a ++ b ≡ c → c ≡ a ++ b → a ++ b ≡ a ++ b\nboth there back   = there ∙ back\n";

/// A repository with one crate, `a`, all of it committed as `origin/main`.
struct Checkout(TempDir);

impl Checkout {
    fn new(files: &[(&str, &str)]) -> Self {
        let it = Checkout(TempDir::new().unwrap());
        // The pinned Rattle is that of `snek`.
        it.write("snek.toml", "repository = \"example/example\"\n");
        it.write("rattle/a/snek.toml", "");
        it.write("rattle/a/src/lib.rt", SMOOTH);
        for (path, text) in files {
            it.write(path, text);
        }
        it.git(&["init", "-q"]);
        it.commit();
        it.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        it
    }

    fn at(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, path: &str, text: impl AsRef<[u8]>) {
        let path = self.at().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.at().join(path)).unwrap()
    }

    fn git(&self, words: &[&str]) {
        let mut git = Command::new("git");
        git.current_dir(self.at());
        for (name, _) in std::env::vars_os() {
            if name.as_encoded_bytes().starts_with(b"GIT_") {
                git.env_remove(name);
            }
        }
        git.args(["-c", "user.name=a", "-c", "user.email=a@example.com"]);
        assert!(git.args(words).status().unwrap().success(), "{words:?}");
    }

    fn commit(&self) {
        self.git(&["add", "-A"]);
        self.git(&[
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "a",
            "--no-verify",
        ]);
    }

    fn fmt(&self, words: &[&str]) -> Output {
        self.fmt_in("", words)
    }

    fn fmt_in(&self, folder: &str, words: &[&str]) -> Output {
        let mut snek = Command::new(env!("CARGO_BIN_EXE_snek"));
        snek.env_remove("CARGO_MANIFEST_DIR")
            .current_dir(self.at().join(folder));
        snek.arg("fmt").args(words).output().unwrap()
    }

    /// The exit code and what `--json` says.
    fn json(&self, words: &[&str]) -> (i32, Value) {
        self.json_in("", words)
    }

    fn json_in(&self, folder: &str, words: &[&str]) -> (i32, Value) {
        let done = self.fmt_in(folder, &[words, &["--json"]].concat());
        let text = String::from_utf8(done.stdout).unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        let value = serde_json::from_str(&text).unwrap_or_else(|_| panic!("{text}{said}"));
        (done.status.code().unwrap(), value)
    }
}

fn text(bytes: &[u8]) -> &str {
    str::from_utf8(bytes).unwrap()
}

#[test]
#[ignore = "needs the toolchain"]
fn a_source_is_checked_and_then_formatted() {
    let it = Checkout::new(&[]);
    assert_eq!(it.json(&["--check", "a"]).0, 0);
    it.write("rattle/a/src/lib.rt", ROUGH);
    let script = it.at().join("rattle/a/src/lib.rt");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o640)).unwrap();

    let checked = it.fmt(&["--check", "a"]);
    assert_eq!(checked.status.code(), Some(1));
    let diff = text(&checked.stdout);
    assert!(diff.contains("-pub fn a( x : u8 )->u8 { x }\n"), "{diff}");
    assert!(diff.contains("+pub fn a(x: u8) -> u8 {\n"), "{diff}");
    assert!(diff.contains("a/rattle/a/src/lib.rt"), "{diff}");
    assert_eq!(it.read("rattle/a/src/lib.rt"), ROUGH);

    assert!(it.fmt(&["a"]).status.success());
    assert_eq!(it.read("rattle/a/src/lib.rt"), SMOOTH);
    let mode = fs::metadata(&script).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
    // Again changes nothing.
    let (code, said) = it.json(&["a"]);
    assert_eq!((code, &said["changed"]), (0, &serde_json::json!([])));
}

#[test]
#[ignore = "needs the toolchain"]
fn a_proof_is_formatted_by_the_operators_of_the_logic() {
    let it = Checkout::new(&[]);
    it.write("rattle/a/proofs/Lib.antt", ROUGH_PROOF);
    assert_eq!(it.fmt(&["--check"]).status.code(), Some(1));
    assert_eq!(it.read("rattle/a/proofs/Lib.antt"), ROUGH_PROOF);

    let done = it.fmt(&[]);
    assert!(done.status.success(), "{}", text(&done.stderr));
    let new = it.read("rattle/a/proofs/Lib.antt");
    assert!(new.contains("\nboth there back = there ∙ back\n"), "{new}");
    assert!(it.fmt(&["--check"]).status.success());
    assert!(it.fmt(&[]).status.success());
    assert_eq!(it.read("rattle/a/proofs/Lib.antt"), new);
}

/// An operator of the crate itself, of one that it uses, and of the standard library's.
#[test]
#[ignore = "needs the toolchain"]
fn a_proof_is_formatted_by_the_operators_of_crates() {
    let own = "from Prim.Native.Nat use ℕ\n\ninfixl 6 ◌⊹◌\npub ◌⊹◌ : ℕ → ℕ → ℕ\na ⊹ b = a\n";
    let uses = "from Prim.Native.Nat use ℕ\nfrom Rattle.record.specs use ◌⊹◌\nfrom Rattle.b.crate.proofs.Own use ◌⋄◌\n\npub two : ℕ → ℕ → ℕ\ntwo a b =   a ⊹ b ⋄ a\n";
    let it = Checkout::new(&[
        // Its name is a word of AnTT.
        ("rattle/record/snek.toml", ""),
        ("rattle/record/src/lib.rt", SMOOTH),
        ("rattle/record/specs/Lib.antt", own),
        ("rattle/b/snek.toml", "deps = [\"record\"]\n"),
        ("rattle/b/src/lib.rt", SMOOTH),
        ("rattle/b/proofs/Lib.antt", "mod Own\nmod Uses\n"),
        ("rattle/b/proofs/Own.antt", &own.replace('⊹', "⋄")),
        ("rattle/b/proofs/Uses.antt", uses),
    ]);
    let done = it.fmt(&["b"]);
    assert!(done.status.success(), "{}", text(&done.stderr));
    let new = it.read("rattle/b/proofs/Uses.antt");
    assert!(new.contains("two a b = a ⊹ b ⋄ a\n"), "{new}");

    // Where nothing says how an operator binds, the file stays as it is.
    it.write("rattle/b/snek.toml", "");
    it.write("rattle/b/proofs/Uses.antt", uses);
    let (code, said) = it.json(&["b"]);
    assert_eq!(code, 1);
    let why = said["refused"]["rattle/b/proofs/Uses.antt"]
        .as_str()
        .unwrap();
    assert!(why.contains("fixities"), "{why}");
    assert_eq!(it.read("rattle/b/proofs/Uses.antt"), uses);

    it.write("rattle/loose.antt", uses);
    let (code, said) = it.json(&["rattle/loose.antt"]);
    assert_eq!(code, 1);
    let why = said["refused"]["rattle/loose.antt"].as_str().unwrap();
    assert!(why.contains("snek.toml"), "{why}");

    // Each of these has a reason of its own, though AnTT says them all at once.
    let mut deep = String::new();
    for depth in 0..600 {
        deep += &format!("{}mod m where\n", "  ".repeat(depth));
    }
    deep += &format!("{0}a : Nat\n{0}a = 0\n", "  ".repeat(600));
    it.write("rattle/b/proofs/Syntax.antt", "pub a : = \n");
    it.write("rattle/b/proofs/Deep.antt", &deep);
    let (code, said) = it.json(&["--check", "b"]);
    assert_eq!(code, 1, "{said}");
    for (file, reason) in [("Syntax", "1:9: Parse: "), ("Deep", "ResourceLimit: ")] {
        let why = &said["refused"][format!("rattle/b/proofs/{file}.antt")];
        assert!(why.as_str().unwrap().contains(reason), "{said}");
    }
}

#[test]
#[ignore = "needs the toolchain"]
fn a_refused_file_is_named_and_nothing_is_written() {
    let it = Checkout::new(&[("rattle/a/src/rough.rt", ROUGH)]);
    for (path, bad) in [
        ("syntax", "pub fn a( {\n"),
        ("mark", "\u{feff}pub fn a() {}\n"),
        ("script", "#!/usr/bin/env rattle\npub fn a() {}\n"),
        // Without the space this is a fraction, so it is no syntax error and yet refused.
        ("fraction", "pub fn a() {\n    1 .0\n}\n"),
    ] {
        let path = format!("rattle/a/src/{path}.rt");
        it.write(&path, bad);
        for words in [&["a"][..], &["--check", "a"]] {
            let (code, said) = it.json(words);
            assert_eq!(code, 1, "{said}");
            assert_eq!(said["ok"], false);
            assert_eq!(
                said["changed"],
                serde_json::json!(["rattle/a/src/rough.rt"])
            );
            let why = said["refused"][&path].as_str().unwrap();
            let is_syntax = why.contains("syntax error");
            assert!(
                is_syntax || why == "formatting would change the program",
                "{why}"
            );
            assert_eq!(is_syntax, !path.contains("fraction"), "{why}");
            assert_eq!(it.read("rattle/a/src/rough.rt"), ROUGH);
            assert_eq!(it.read(&path), bad);
        }
        let done = it.fmt(&["a"]);
        assert!(text(&done.stderr).contains(&format!("refused {path}: ")));
        fs::remove_file(it.at().join(&path)).unwrap();
    }
}

#[test]
#[ignore = "needs the toolchain"]
fn what_is_generated_or_opted_out_stays() {
    let written = format!("// Written by `snek ffi`. Do not edit.\n{ROUGH}");
    let proof = format!("-- Written by `snek ffi`.\n{ROUGH_PROOF}");
    let own = format!("#[rattlefmt::skip]\n{ROUGH}");
    let it = Checkout::new(&[
        ("rattle/a/src/functions.rt", &written),
        ("rattle/a/proofs/Lib.antt", &proof),
        ("rattle/a/src/own.rt", &own),
        (
            "rattle/a_c/snek.toml",
            "generated = { from = \"a\", lang = \"c\" }\n",
        ),
        ("rattle/a_c/tests/lib.rt", ROUGH),
        // Only this repository has rustfmt take such a file.
        ("rattle/moq_auth/src/cases.rt", SMOOTH),
    ]);
    for words in [&["rattle"][..], &["--check", "rattle"]] {
        let (code, said) = it.json(words);
        assert_eq!(code, 0, "{said}");
        let skipped: Vec<_> = said["skipped"].as_object().unwrap().keys().collect();
        assert_eq!(
            skipped,
            [
                "rattle/a/proofs/Lib.antt",
                "rattle/a/src/functions.rt",
                "rattle/a_c/tests/lib.rt"
            ]
        );
    }
    assert_eq!(it.read("rattle/a/src/functions.rt"), written);
    assert_eq!(it.read("rattle/a/proofs/Lib.antt"), proof);
    assert_eq!(it.read("rattle/a/src/own.rt"), own);
    assert_eq!(it.read("rattle/a_c/tests/lib.rt"), ROUGH);
}

#[test]
#[ignore = "needs the toolchain"]
fn without_a_path_only_what_changed_is_formatted() {
    let it = Checkout::new(&[
        ("rattle/a/src/old.rt", ROUGH),
        ("rattle/a/src/gone.rt", ROUGH),
    ]);
    assert_eq!(it.json(&["--check"]).0, 0);
    it.write("rattle/a/src/committed.rt", ROUGH);
    it.commit();
    it.write("rattle/a/src/new.rt", ROUGH);
    fs::remove_file(it.at().join("rattle/a/src/gone.rt")).unwrap();
    let changed = serde_json::json!(["rattle/a/src/committed.rt", "rattle/a/src/new.rt"]);
    assert_eq!(it.json(&["--check"]).1["changed"], changed);
    assert_eq!(
        it.json(&["--check", "--base", "HEAD"]).1["changed"],
        serde_json::json!([changed[1]])
    );
    assert_eq!(it.json(&[]).0, 0);
    assert_eq!(it.read("rattle/a/src/old.rt"), ROUGH);

    // It says so if it can't tell what changed, or if there is nothing by that name.
    it.git(&["update-ref", "-d", "refs/remotes/origin/main"]);
    let done = it.fmt(&["--check"]);
    assert_eq!(done.status.code(), Some(2));
    assert!(text(&done.stderr).contains("--base"));
    assert_eq!(it.fmt(&["nothing"]).status.code(), Some(2));
    assert_eq!(it.fmt(&["snek.toml"]).status.code(), Some(2));
}

/// `snek init` makes such a repository in a checkout that is there already.
#[test]
#[ignore = "needs the toolchain"]
fn a_repository_below_that_of_git_has_only_its_own_files() {
    let it = Checkout::new(&[
        ("inside/snek.toml", "repository = \"example/inside\"\n"),
        ("inside/rattle/b/snek.toml", ""),
        ("inside/rattle/b/src/lib.rt", SMOOTH),
    ]);
    it.write("inside/rattle/b/src/lib.rt", ROUGH);
    it.write("inside/rattle/b/src/new.rt", ROUGH);
    it.write("rattle/a/src/lib.rt", ROUGH);
    it.write("rattle/a/src/new.rt", ROUGH);
    let (code, said) = it.json_in("inside", &[]);
    assert_eq!(code, 0, "{said}");
    let changed = serde_json::json!(["rattle/b/src/lib.rt", "rattle/b/src/new.rt"]);
    assert_eq!(said["changed"], changed);
    assert_eq!(it.read("inside/rattle/b/src/lib.rt"), SMOOTH);
    assert_eq!(it.read("inside/rattle/b/src/new.rt"), SMOOTH);
    assert_eq!(it.read("rattle/a/src/lib.rt"), ROUGH);
    assert_eq!(it.read("rattle/a/src/new.rt"), ROUGH);
}

/// Copies crates that stay here, and formats those. Each has proofs that import others.
#[test]
#[ignore = "needs the toolchain"]
fn our_own_crates_can_be_formatted() {
    let it = Checkout::new(&[]);
    for name in ["snek_key", "sha256", "mir2llvm_wide"] {
        let from = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../rattle")
            .join(name);
        let to = it.at().join("rattle").join(name);
        let done = Command::new("cp").arg("-r").arg(&from).arg(&to).status();
        assert!(done.unwrap().success());
    }
    let all = ["snek_key", "sha256", "mir2llvm_wide"];
    let done = it.fmt(&all);
    assert!(done.status.success(), "{}", text(&done.stderr));
    let (code, said) = it.json(&[&["--check"], &all[..]].concat());
    assert_eq!((code, &said["changed"]), (0, &serde_json::json!([])));
}
