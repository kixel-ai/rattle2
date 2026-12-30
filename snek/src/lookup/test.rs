use super::*;
use tempfile::TempDir;

/// A bundle and a source with one library of lemmas, `lib`, and the crates `core` and `spare`, of which only one is proved.
struct Pinned {
    folder: TempDir,
}

impl Pinned {
    fn new(files: &[(&str, &str)]) -> Self {
        let folder = TempDir::new().unwrap();
        let it = Pinned { folder };
        it.write("crates/core.rti", "");
        it.write("library/core/src/lib.rt", "");
        it.write("logic/lib/src/Lib.antt", "");
        for (path, text) in files {
            it.write(path, text);
        }
        it
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.folder.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn find(&self, words: &str) -> Found {
        self.lookup(&words.split_whitespace().collect::<Vec<_>>())
    }

    fn lookup(&self, args: &[&str]) -> Found {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["snek", "lookup"].iter().chain(args)).unwrap();
        let crate::Task::Lookup(query) = cli.command else {
            unreachable!()
        };
        let at = |it: &str| self.folder.path().join(it);
        let folders = Folders {
            logic: at("logic"),
            library: at("library"),
        };
        let logic = ["lib".to_owned()];
        find(folders, &at("crates"), &logic, &query).unwrap()
    }

    fn imports(&self, words: &str) -> Vec<String> {
        let found = self.find(words).lemmas.into_iter();
        found.map(|it| it.import).collect()
    }
}

#[test]
fn an_import_goes_only_through_what_is_public() {
    let it = Pinned::new(&[
        (
            "logic/lib/src/Lib.antt",
            "pub mod Open\nmod Closed\npub mod Folder\npub mod Section\n",
        ),
        (
            "logic/lib/src/Open.antt",
            "mod Defs\npub mod Child\npub from Defs use *\n\n\
             pub find-own : ℕ\nfind-own = 1\n\nfind-private : ℕ\nfind-private = 1\n",
        ),
        (
            "logic/lib/src/Open/Defs.antt",
            "pub find-passed : ℕ -- for all\n",
        ),
        (
            "logic/lib/src/Open/Child.antt",
            "pub from lib.Closed use\n    find-listed, find-renamed as other\n\
             pub from lib.Section 1 use find-applied-late\n\
             pub find-child : ℕ\n",
        ),
        (
            "logic/lib/src/Closed.antt",
            "pub find-listed : ℕ\npub find-renamed : ℕ\npub find-lost : ℕ\n",
        ),
        // A module's file may be in the folder of its children.
        ("logic/lib/src/Folder/Lib.antt", "pub mod Deep\n"),
        ("logic/lib/src/Folder/Deep.antt", "pub find-deep : ℕ\n"),
        ("logic/lib/src/Section.antt", ""),
        ("library/core/specs/Lib.antt", "pub find-spec : ℕ\n"),
    ]);
    let mut found = it.imports("find");
    found.sort();
    assert_eq!(
        found,
        [
            "from Rattle.core.specs use find-spec",
            "from lib.Folder.Deep use find-deep",
            "from lib.Open use find-own",
            "from lib.Open use find-passed",
            "from lib.Open.Child use find-child",
            "from lib.Open.Child use find-listed",
        ]
    );
}

#[test]
fn each_kind_of_declaration_is_read() {
    let it = Pinned::new(&[(
        "logic/lib/src/Lib.antt",
        "mod Lib {ℓ} where\n\
         from std.Path use ◌≡◌\n\n\
         {- pub not-this : ℕ\n   pub nor-this : ℕ -}\n\
         abbrev pub short {κ} : ℕ → ℕ\nshort n = n\n  where\n    pub-like : ℕ\n\n\
         pub first second :\n    ℕ\n    → ℕ\nfirst n = n\n\
         pub ends-- : ℕ\n\
         pub record Pair : Type 0 where\n  pub left : ℕ\n\n\
         pub data Kind (A : Type 0)\n    : Type 0 where\n  none-of also : Kind A\n  made-by :\n    A → Kind A\n\n\
         pub ruleset rules = (short,\n    first)\n\n\
         mod _ (n : ℕ)\n    ⦃m : ℕ⦄\n  where\n  pub inner : ℕ\n\n\
         pub mod Named where\n  pub block : ℕ\n\n\
         mod Hidden where\n  pub unseen : ℕ\n",
    )]);
    let one = |word: &str| {
        let mut found = it.find(word).lemmas;
        assert_eq!(found.len(), 1, "{word}: {found:?}");
        found.remove(0)
    };
    let second = one("second");
    assert_eq!(second.import, "from lib use second");
    assert_eq!(second.signature, "pub first second :\n    ℕ\n    → ℕ");
    assert_eq!(
        (Path::new(&second.file), second.line),
        (Path::new("logic/lib/src/Lib.antt"), 11)
    );
    assert_eq!(one("ends--").import, "from lib use ends--");
    assert_eq!(one("short").signature, "abbrev pub short {κ} : ℕ → ℕ");
    assert_eq!(
        one("pair").signature,
        "pub record Pair : Type 0 where\n  pub left : ℕ"
    );
    assert_eq!(one("also").import, "from lib use also");
    assert_eq!(one("made-by").signature, "made-by :\n  A → Kind A");
    assert!(one("rules").signature.ends_with("first)"));
    assert_eq!(one("inner").sections, ["mod _ (n : ℕ) ⦃m : ℕ⦄ where"]);
    assert_eq!(one("inner").import, "from lib use inner");
    assert_eq!(one("block").import, "from lib.Named use block");
    for word in ["unseen", "not-this", "nor-this", "pub-like"] {
        assert!(it.find(word).lemmas.is_empty(), "{word}");
    }
}

#[test]
fn the_best_fit_is_first() {
    let it = Pinned::new(&[
        (
            "logic/lib/src/Lib.antt",
            "pub mod List\npub length : ℕ\npub about : length ≡ append\n",
        ),
        (
            "logic/lib/src/List.antt",
            "pub length-append : ℕ\npub take_length-append : ℕ\npub reverse : ℕ\n",
        ),
        (
            "library/core/src/lib.rt",
            "fn f(x: u8)\n    requires { length append }\n{\n}\n",
        ),
    ]);
    let names = ["length-append", "take_length-append"];
    let expected = names.map(|it| format!("from lib.List use {it}"));
    for words in [
        "length append",
        "append length",
        "Length_Append",
        " length  append",
    ] {
        assert_eq!(it.imports(words), expected, "{words}");
    }
    // The module is as good as a part of the name, but comes after it, and a type only counts if there is nothing else.
    assert_eq!(it.imports("list reverse"), ["from lib.List use reverse"]);
    assert!(it.find("length append").contracts.is_empty());
    assert_eq!(it.imports("about append"), ["from lib use about"]);
    assert_eq!(it.find("f length").contracts.len(), 1);
    assert_eq!(it.find("nothing").total, (0, 0));
}

#[cfg(unix)]
#[test]
fn a_contract_has_its_place_and_no_body() {
    let it = Pinned::new(&[
        (
            "third_party/vec.rt",
            "impl<T> Vec<T>\nwhere\n    T: Copy,\n{\n    /// Adds.\n    #[inline]\n    pub const fn push(\n        &mut self,\n        value: T,\n    ) -> u8\n    \
             where\n        T: Copy,\n        requires { 0 < room }\n        ensures* pushes {\n            self.new ≡ value\n        }\n    \
             {\n        fn push_inside() {}\n        1\n    }\n\n    fn push_plain(&self) -> u8 {\n        1\n    }\n}\n\n\
             pub(crate) unsafe fn push_free(it: u8)\n    ensures { ⊤ }\n{\n}\n",
        ),
        (
            "library/spare/src/lib.rt",
            "fn push_spare()\n    ensures { ⊤ }\n{\n}\n",
        ),
    ]);
    // Most files of the real one are links too.
    std::os::unix::fs::symlink(
        it.folder.path().join("third_party/vec.rt"),
        it.folder.path().join("library/core/src/vec.rt"),
    )
    .unwrap();
    let found = it.find("push").contracts;
    let names: Vec<_> = found.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(names, ["push", "push_free"]);
    let [push, free] = &found[..] else {
        unreachable!()
    };
    assert_eq!(push.owner.as_deref(), Some("impl<T> Vec<T> where T: Copy,"));
    assert_eq!((push.module.as_str(), push.line), ("core::vec", 7));
    assert_eq!(push.file, "library/core/src/vec.rt");
    assert!(push.text.starts_with("pub const fn push(\n    &mut self,"));
    assert!(
        push.text
            .ends_with("ensures* pushes {\n        self.new ≡ value\n    }")
    );
    assert_eq!((&free.owner, free.line), (&None, 27));
}

#[test]
fn a_library_that_lacks_a_module_is_an_error() {
    let it = Pinned::new(&[("logic/lib/src/Lib.antt", "pub mod Gone\n")]);
    let mut index = antt::Index::default();
    let folder = it.folder.path().join("logic/lib/src");
    let error = index.add("lib", &folder).unwrap_err().to_string();
    assert!(error.ends_with("of lib.Gone"), "{error}");
}

#[test]
fn rulesets_list_all_public_bodies_and_accept_filters() {
    let long = format!(
        "pub ruleset long = (\n{}    last)",
        "    first,\n".repeat(LINES)
    );
    let mut specs = long.clone();
    for i in 0..10 {
        specs.push_str(&format!("\npub ruleset group_{i} = (first)"));
    }
    let it = Pinned::new(&[
        (
            "logic/lib/src/Lib.antt",
            "mod Inner\npub from Inner use passed\npub first : ℕ\nruleset private = (first)\n",
        ),
        (
            "logic/lib/src/Inner.antt",
            "pub ruleset passed = (first)\npub ruleset hidden = (first)\n",
        ),
        ("library/core/specs/Lib.antt", &specs),
        (
            "library/spare/specs/Lib.antt",
            "pub ruleset missing = (first)",
        ),
        ("library/core/src/lib.rt", "pub fn first() {}"),
    ]);

    let all = it.lookup(&["--rulesets"]);
    assert_eq!(all.total, (12, 0));
    assert_eq!(all.lemmas.len(), 12);
    assert!(all.text(true).contains("    last)"));
    let by_body = it.lookup(&["--rulesets", "last"]);
    assert_eq!(by_body.total, (1, 0));
    assert_eq!(by_body.lemmas[0].signature, long);
    assert_eq!(by_body.lemmas[0].import, "from Rattle.core.specs use long");
    let limited = it.lookup(&["--rulesets", "core", "GROUP-", "--limit", "2"]);
    assert_eq!(limited.total, (10, 0));
    assert_eq!(limited.lemmas.len(), 2);
    assert_eq!(
        it.lookup(&["--rulesets", "passed"]).lemmas[0].import,
        "from lib use passed"
    );
    assert_eq!(it.lookup(&["--rulesets", "first"]).total, (12, 0));
    assert_eq!(it.find("ruleset").lemmas.len(), 10);
}

#[test]
fn words_are_required_without_rulesets() {
    use clap::Parser;
    assert!(crate::Cli::try_parse_from(["snek", "lookup"]).is_err());
}
