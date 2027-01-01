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
        self.lookup_with(args, &[])
    }

    fn lookup_with(&self, args: &[&str], scoped: &[Scoped]) -> Found {
        let query = query(args);
        let at = |it: &str| self.folder.path().join(it);
        let folders = Folders {
            logic: at("logic"),
            library: at("library"),
            root: at("repo"),
        };
        let logic = ["lib".to_owned()];
        let pattern = goal::Conclusion::query(&query, std::io::empty()).unwrap();
        let crates = at("crates");
        find(folders, &crates, &logic, &query, pattern.as_ref(), scoped).unwrap()
    }

    fn imports(&self, words: &str) -> Vec<String> {
        let found = self.find(words).lemmas.into_iter();
        found.map(|it| it.import).collect()
    }
}

fn query(args: &[&str]) -> Lookup {
    use clap::Parser;
    let cli = crate::Cli::try_parse_from(["snek", "lookup"].iter().chain(args)).unwrap();
    let crate::Task::Lookup(query) = cli.command else {
        unreachable!()
    };
    query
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

#[test]
fn goals_rank_exact_then_shape_then_head_before_limiting() {
    let it = Pinned::new(&[
        (
            "logic/lib/src/Lib.antt",
            "pub mod More
pub a-head : (n : ℕ) → R zero n
pub b-shape : (n : ℕ) → R n n
pub not-it : (n m : ℕ) → S n m
pub instance hidden : R x y
instance pub also-hidden : R x y
pub ruleset rules = (not-it)
mod _ (n m : ℕ) where
  pub z-exact : (A → B) → R n m -- unrelated : S n m
  pub y-exact : R m n
",
        ),
        ("logic/lib/src/More.antt", "pub a : {x y : ℕ} -> R x y"),
        (
            "library/core/src/lib.rt",
            "pub fn r()\n    requires { R x y }\n{\n}\n",
        ),
    ]);
    let expected = [
        "from lib use y-exact",
        "from lib use z-exact",
        "from lib.More use a",
        "from lib use b-shape",
        "from lib use a-head",
    ];
    let mut previous = None;
    for args in [
        ["--goal", "x : ℕ\ny : ℕ\n⊢ R x y"],
        ["--goal", "u v : ℕ\n|- R u v"],
        [
            "--goal",
            "src/Holes.antt:19:49: goal ? in `f`\n  a b : ℕ\n  ⊢ R a b  (computed: S a b)",
        ],
        [
            "--goal",
            "known.args : { x : ℕ; }\n  goal returns, line 2 : R known.args.x self.now\n    | return x\n    -- hint",
        ],
        ["--conclusion", "(x y : ℕ) -> (A → B) → R x y"],
    ] {
        let found = it.lookup(&args);
        assert_eq!(found.total, (5, 0));
        assert_eq!(
            found
                .lemmas
                .iter()
                .map(|it| it.import.as_str())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(found.text(false).contains("Advisory"));
        let json = serde_json::to_value(&found).unwrap();
        assert_eq!(json["schema_version"], 1);
        assert_eq!(json["advisory"], true);
        if let Some(before) = previous.replace(json.clone()) {
            assert_eq!(json, before);
        }
    }
    let filtered = it.lookup(&["--conclusion", "R a b", "exact", "--limit", "1"]);
    assert_eq!(filtered.total, (2, 0));
    assert_eq!(filtered.lemmas[0].import, expected[0]);
    assert_eq!(it.lookup(&["--goal", "⊢ Wrong x y"]).total, (0, 0));
    assert_eq!(it.find("hidden").total, (2, 0));
    assert_eq!(
        serde_json::to_value(it.find("hidden")).unwrap()["schema_version"],
        1
    );
}

#[test]
fn nested_arrows_and_operators_keep_their_heads() {
    let it = Pinned::new(&[(
        "logic/lib/src/Lib.antt",
        "pub end : (A → B) → C
pub nested : {f : A -> B} ⦃h : P [ A → B ]⦄ → C
pub other : D → F (B → C)
pub le : (x y : ℕ) → x ≤ y
pub lt : (x y : ℕ) → x < y
pub eq : (x y : ℕ) → x ≡ y
pub wrapped : (x : ℕ) → x ≤ length self.now
pub not : ¬ (a ≡ b)
pub iff : x ≡ y ↔ P
pub product : x < y × P
pub disj : P ∨₁ Q
pub append : xs ++ ys
pub cons : a ∷ b",
    )]);
    for (pattern, name) in [
        ("x < y", "lt"),
        ("x ≡ y", "eq"),
        ("¬ (a < b)", "not"),
        ("P ↔ Q", "iff"),
        ("P × Q", "product"),
        ("Y ∨₁ Z", "disj"),
        ("a ++ b", "append"),
        ("a ∷ b", "cons"),
        ("F (A -> B)", "other"),
    ] {
        let found = it.lookup(&["--conclusion", pattern]);
        assert_eq!(found.total, (1, 0), "{pattern}");
        assert_eq!(found.lemmas[0].import, format!("from lib use {name}"));
    }
    for arrow in ["→", "->"] {
        let pattern = format!("(A {arrow} B) {arrow} C");
        assert_eq!(it.lookup(&["--conclusion", &pattern]).total, (2, 0));
    }
    // A real goal line from tests/refused/moq_coding.txt.
    let goal = include_str!("../../tests/refused/moq_coding.txt")
        .lines()
        .find(|it| it.contains("goal split_at-head-requires,"))
        .unwrap();
    let found = it.lookup(&["--goal", goal]);
    assert_eq!(found.lemmas[0].import, "from lib use wrapped");
}

fn pattern(args: &[&str], stdin: impl std::io::Read) -> Result<goal::Conclusion> {
    use clap::Parser;
    let cli = crate::Cli::try_parse_from(["snek", "lookup"].iter().chain(args))?;
    let crate::Task::Lookup(query) = cli.command else {
        unreachable!()
    };
    goal::Conclusion::query(&query, stdin)?.context("missing pattern")
}

#[test]
fn stdin_is_bounded_and_flags_are_exclusive() {
    let stdin = |s: &str| pattern(&["--goal", "-"], s.as_bytes());
    assert!(stdin("x : ℕ\n|- P x").is_ok());
    assert!(stdin("").is_err());
    let mut input = std::io::repeat(b'a');
    let err = pattern(&["--goal", "-"], &mut input).unwrap_err();
    assert!(err.to_string().contains("bytes"));
    for args in [
        &["--goal", "⊢ C", "--conclusion", "C"][..],
        &["--rulesets", "--goal", "⊢ C"],
        &["--rulesets", "--conclusion", "C"],
    ] {
        assert!(pattern(args, std::io::empty()).is_err());
    }
}

/// A crate in the folder `repo/NAME` with these files.
fn crate_with(pinned: &Pinned, name: &str, files: &[(&str, &str)]) -> Scoped {
    let files = files.iter();
    Scoped {
        name: name.to_owned(),
        folder: pinned.folder.path().join("repo").join(name),
        files: files
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
            .collect(),
    }
}

#[test]
fn a_crate_has_its_specs_and_lemmas_as_in_a_proof() {
    let it = Pinned::new(&[]);
    let own = crate_with(
        &it,
        "app",
        &[
            (
                "specs/Lib.antt",
                "pub mod Lemmas\npub mod ForTests\npub find-spec : ℕ\n",
            ),
            ("specs/ForTests.antt", "pub find-tested : ℕ\n"),
            // The one that it names comes before it in the order of their paths.
            (
                "lemmas/Lib.antt",
                "pub mod Deep\nmod Shut\npub find-lemma : ℕ\n",
            ),
            ("lemmas/Deep/Lib.antt", "pub mod Under\n"),
            ("lemmas/Deep/Under.antt", "pub find-under : ℕ\n"),
            ("lemmas/Shut.antt", "pub find-shut : ℕ\n"),
            ("lemmas/Unnamed.antt", "pub find-unnamed : ℕ\n"),
            ("proofs/Lib.antt", "pub find-proof : ℕ\n"),
        ],
    );
    let found = it.lookup_with(&["find"], &[own]);
    let mut shown: Vec<_> = (found.lemmas.iter())
        .map(|it| (&*it.import, &*it.file, it.crate_name.as_deref()))
        .collect();
    shown.sort_unstable();
    let app = Some("app");
    assert_eq!(
        shown,
        [
            (
                "from Rattle.app.specs use find-spec",
                "app/specs/Lib.antt",
                app
            ),
            (
                "from Rattle.app.specs.Lemmas use find-lemma",
                "app/lemmas/Lib.antt",
                app
            ),
            (
                "from Rattle.app.specs.Lemmas.Deep.Under use find-under",
                "app/lemmas/Deep/Under.antt",
                app
            ),
        ]
    );
}

#[test]
fn a_module_without_just_one_file_is_an_error() {
    let refused = |files: &[(&str, &str)]| {
        let it = crate_with(&Pinned::new(&[]), "app", files);
        let mut index = antt::Index::default();
        let error = index.add_crate(&it.name, &it.folder, &it.files);
        format!("{:#}", error.unwrap_err())
    };
    for files in [
        &[("specs/Lib.antt", "pub mod Gone\n")][..],
        &[
            ("specs/Lib.antt", "pub mod Lemmas\n"),
            ("specs/Lemmas.antt", "mod Gone\n"),
        ],
    ] {
        let error = refused(files);
        assert!(error.contains("Gone, which a `mod` names"), "{error}");
    }
    let error = refused(&[
        ("specs/Lib.antt", "pub mod Lemmas\n"),
        ("specs/Lemmas.antt", ""),
        ("lemmas/Lib.antt", ""),
    ]);
    assert!(error.contains("are one module"), "{error}");
}

/// Both others have shorter paths than the pinned library's own.
#[test]
fn a_crate_never_takes_the_import_of_a_pinned_library() {
    let it = Pinned::new(&[
        ("library/core/specs/Lib.antt", "mod Defs\npub mod Deep\n"),
        (
            "library/core/specs/Defs.antt",
            "pub find-canonical : ℕ\npub find-only : ℕ\n",
        ),
        ("library/core/specs/Deep.antt", "pub mod Deeper\n"),
        (
            "library/core/specs/Deep/Deeper.antt",
            "pub from Rattle.core.specs.Defs use find-canonical\n",
        ),
    ]);
    let own = crate_with(
        &it,
        "app",
        &[(
            "specs/Lib.antt",
            "pub from Rattle.core.specs.Defs use *\n\
             pub mod In where\n  pub from Rattle.core.specs.Defs use find-canonical\n",
        )],
    );
    let found = it.lookup_with(&["find"], &[own]);
    let mut imports: Vec<_> = found.lemmas.into_iter().map(|it| it.import).collect();
    imports.sort();
    assert_eq!(
        imports,
        [
            "from Rattle.app.specs use find-only",
            "from Rattle.core.specs.Deep.Deeper use find-canonical",
        ]
    );
}

#[test]
fn the_contracts_of_a_crate_say_whose_they_are() {
    let it = Pinned::new(&[]);
    let text = "pub fn find_it() -> u8\n    ensures { result ≡ 0 }\n{\n    0\n}\n";
    let files = ["src/lib.rt", "src/deep/more.rt", "src/tests/no.rt"].map(|it| (it, text));
    let own = crate_with(&it, "app", &files);
    let found = it.lookup_with(&["find"], &[own]);
    let shown: Vec<_> = (found.contracts.iter())
        .map(|it| (&*it.module, &*it.file, it.crate_name.as_deref()))
        .collect();
    assert_eq!(
        shown,
        [
            ("app", "app/src/lib.rt", Some("app")),
            ("app::deep::more", "app/src/deep/more.rt", Some("app")),
        ]
    );
}

/// A repository with these crates, whose `snek.toml` are these.
fn repository(crates: &[(&str, &str)]) -> (TempDir, Repo) {
    let folder = TempDir::new().unwrap();
    let root = folder.path();
    let text = format!(
        "repository = \"a/b\"\ncrates = [\"rattle/*\", \"more/*\"]\n\
         [rattle]\ncommit = \"{0}\"\nhosts = {{}}\n\
         [external.far]\ngit = \"https://example.com/far\"\nrev = \"{0}\"\npath = \"rattle/far\"\n",
        "0".repeat(40)
    );
    fs::write(root.join("snek.toml"), text).unwrap();
    fs::create_dir(root.join("more")).unwrap();
    for (folder, text) in crates {
        fs::create_dir_all(root.join(folder)).unwrap();
        fs::write(root.join(folder).join("snek.toml"), text).unwrap();
    }
    let repo = Repo::at(fs::canonicalize(root).unwrap()).unwrap();
    (folder, repo)
}

fn selected(repo: &Repo, args: &[&str]) -> Result<Vec<String>> {
    let found = scoped(repo, &repo.root.join("cache"), &query(args))?;
    Ok(found.into_iter().map(|it| it.name).collect())
}

#[test]
fn a_scope_has_the_crates_that_it_uses_and_no_other() {
    let (_folder, repo) = repository(&[
        ("rattle/base", ""),
        ("more/mid-dle", "deps = [\"base\"]"),
        ("rattle/top", "deps = [\"mid-dle\"]"),
        ("rattle/sibling", "deps = [\"base\"]"),
    ]);
    let of = |args: &[&str]| {
        let mut names = selected(&repo, args).unwrap();
        names.sort();
        names
    };
    assert_eq!(of(&["it"]), [""; 0]);
    assert_eq!(of(&["it", "--crate", "base"]), ["base"]);
    assert_eq!(of(&["it", "--crate", "mid_dle"]), ["base", "mid_dle"]);
    assert_eq!(of(&["it", "--crate", "top"]), ["base", "mid_dle", "top"]);
    assert_eq!(
        of(&["it", "--workspace"]),
        ["base", "mid_dle", "sibling", "top"]
    );
    let error = selected(&repo, &["it", "--crate", "nobody"]).unwrap_err();
    assert!(format!("{error:#}").contains("nobody"), "{error:#}");
}

#[test]
fn a_scope_needs_only_the_commits_that_it_uses() {
    let (_folder, repo) = repository(&[
        ("rattle/near", ""),
        ("rattle/user", "deps = [\"far\"]"),
        ("rattle/above", "deps = [\"user\"]"),
        // Nobody can say whether `far` uses that one without its commit.
        (
            "rattle/stands",
            "deps = [\"far\"]\n[rs]\nexports = [\"stands::f\"]\nstand-ins = { deeper = \"stands\" }",
        ),
        ("rattle/prints", "program-deps = [\"far\"]"),
        ("rattle/below", "deps = [\"prints\"]"),
    ]);
    let program = repo.root.join("rattle/prints/src");
    fs::create_dir(&program).unwrap();
    fs::write(program.join("main.rt"), "").unwrap();
    assert_eq!(
        selected(&repo, &["it", "--crate", "near"]).unwrap(),
        ["near"]
    );
    // What only the program of a crate uses is nothing to those above it.
    let below = selected(&repo, &["it", "--crate", "below"]).unwrap();
    assert_eq!(below, ["below", "prints"]);
    for args in [
        &["it", "--crate", "above"][..],
        &["it", "--crate", "prints"],
        &["it", "--workspace"],
    ] {
        let error = format!("{:#}", selected(&repo, args).unwrap_err());
        assert!(error.contains("run `snek fetch --sources`"), "{error}");
    }
    assert!(!repo.root.join("cache").exists());
}

#[test]
fn a_folder_that_is_no_crate_hides_none_of_snek() {
    let (_folder, repo) = repository(&[("rattle/user", "deps = [\"record\"]")]);
    let left = repo.root.join("rattle/record/src");
    fs::create_dir_all(&left).unwrap();
    fs::write(left.join("lib.rt"), "left").unwrap();
    let found = scoped(
        &repo,
        &repo.root.join("cache"),
        &query(&["it", "--crate", "user"]),
    );
    let found = found.unwrap();
    let record = found.iter().find(|it| it.name == "record").unwrap();
    assert_eq!(record.folder, Path::new("bundled-with-snek/record"));
    assert_ne!(record.files["src/lib.rt"], b"left");
}

/// What an older run wrote of a generated crate is never read.
#[test]
fn a_generated_crate_that_cannot_be_written_is_left_out_or_refused() {
    let (_folder, repo) = repository(&[
        ("rattle/hand", ""),
        (
            "rattle/made",
            "generated = { from = \"hand\", lang = \"c\" }",
        ),
    ]);
    let old = repo.glue("rattle/made").join("src");
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("lib.rt"), "old").unwrap();
    assert_eq!(selected(&repo, &["it", "--workspace"]).unwrap(), ["hand"]);
    let error = selected(&repo, &["it", "--crate", "made"]).unwrap_err();
    assert!(format!("{error:#}").contains("made"), "{error:#}");
}

#[test]
fn a_lookup_has_one_scope() {
    use clap::Parser;
    let args = ["snek", "lookup", "it", "--crate", "app", "--workspace"];
    assert!(crate::Cli::try_parse_from(args).is_err());
}

#[test]
fn malformed_and_ambiguous_input_never_becomes_a_search() {
    for block in [
        "",
        "x : A",
        "no marker",
        "⊢",
        "|- ",
        "bad\n⊢ P",
        "x : (A\n⊢ B",
        "goal missing",
        "goal (x, line 2 : P",
        "goal x, line +1 : P",
        "goal x : ⟦P⟧ where f =",
        "⊢ ???",
        "goal x, line zero : A",
        "goal x, line 4 : ",
        "goal x : A\njunk",
        "⊢ A\n⊢ B",
        "⊢ A |- B",
        "goal a : A\n|- B",
        "goal a : A\ngoal b : B",
    ] {
        assert!(
            pattern(&["--goal", block], std::io::empty()).is_err(),
            "{block}"
        );
    }
    let deep = format!("{}P{}", "(".repeat(65), ")".repeat(65));
    for text in [
        "",
        " ",
        "A →",
        "-> P",
        "A -> -> B",
        "A (B]",
        "A ⦃B}",
        "A [B",
        "C)",
        "()",
        "P ≡",
        ": A",
        "⊢ A",
        "(x :) → P x",
        "(x :) × P x",
        "P (λ x.)",
        "P (λ . body)",
        "P (λ (x :). body)",
        "P (λ (x,). body)",
        "(x : A : B) → P x",
        ": → P",
        "P |",
        &deep,
        &"A".repeat(goal::BYTES + 1),
    ] {
        assert!(
            pattern(&["--conclusion", text], std::io::empty()).is_err(),
            "{text}"
        );
    }
}

#[test]
fn rattle_closures_and_tuples_can_contain_empty_records() {
    for diagnostic in [
        include_str!("../../tests/refused/closure.txt"),
        include_str!("../../tests/refused/h264.txt"),
    ] {
        for line in diagnostic
            .lines()
            .filter(|line| line.trim_start().starts_with("goal "))
        {
            pattern(&["--goal", line], std::io::empty()).unwrap();
        }
    }
}

#[test]
fn common_infix_heads_take_precedence_over_their_operands() {
    for op in ["⊎", "≤ℤ", "<ℤ", "^", "%", "&&", "∙"] {
        let signature = format!("pub target : (x y : A) → x {op} y\npub other : x ≡ y");
        let it = Pinned::new(&[("logic/lib/src/Lib.antt", &signature)]);
        let found = it.lookup(&["--conclusion", &format!("(i ≡ k) {op} (i ≢ k)")]);
        assert_eq!(found.total, (1, 0), "{op}");
        assert_eq!(found.lemmas[0].import, "from lib use target");
    }
    let it = Pinned::new(&[(
        "logic/lib/src/Lib.antt",
        "pub sum : (a ≡ b) ⊎ P\npub eq : a ≡ b",
    )]);
    assert_eq!(
        it.lookup(&["--goal", "⊢ a ≡ b ⊎ P"]).lemmas[0].import,
        "from lib use sum"
    );
}

#[test]
fn branch_facts_belong_to_their_hypothesis() {
    let diagnostic = include_str!("../../tests/refused/h264.txt");
    let (_, block) = diagnostic.split_once("error: `blocks-block`").unwrap();
    let start = block.find("      this-call :").unwrap();
    let end = block.find("      copy_chunk_at-2 :").unwrap();
    let block = &block[start..end];
    assert!(block.contains("| inl way"));
    pattern(&["--goal", block], std::io::empty()).unwrap();
    let broken = block.replace("\n      }\n", "\n");
    assert!(pattern(&["--goal", &broken], std::io::empty()).is_err());
}

#[test]
fn inner_binders_are_scoped_and_shadow_outer_names() {
    for (query, exact, other) in [
        ("P (λ x. None)", "P (λ _. None)", "P (λ x. x)"),
        (
            "(n : ℕ) × (x ≡ n)",
            "(m : ℕ) × (x ≡ m)",
            "(m : ℕ) × (x ≡ x)",
        ),
        (
            "P ((x : A) → B x)",
            "P ((y : A) → B y)",
            "P ((x : A) → B y)",
        ),
        (
            "P (λ (x : A). Q x)",
            "P (λ (y : A). Q y)",
            "P (λ (x : B). Q x)",
        ),
        (
            "P (λ (a, _) τ. Q a τ)",
            "P (λ (b, _) t. Q b t)",
            "P (λ (_, a) τ. Q a τ)",
        ),
        (
            "All (λ (it : ℕ × ℕ). 0 ≤ it.0) ranges",
            "All (λ (x : ℕ × ℕ). 0 ≤ x.0) ranges",
            "All (λ (it : ℕ × ℕ). 0 ≤ it.1) ranges",
        ),
        (
            "All (λ x. x.offset ≤ n) xs",
            "All (λ it. it.offset ≤ n) xs",
            "All (λ x. x.length ≤ n) xs",
        ),
        (
            "(p : T) × (p.0 ≡ x)",
            "(q : T) × (q.0 ≡ x)",
            "(p : T) × (p.1 ≡ x)",
        ),
        (
            "(x : A) → P (λ x. Q x.a) x",
            "(a : A) → P (λ b. Q b.a) a",
            "(x : A) → P (λ y. Q x.a) x",
        ),
        ("P (λ x. Q x) x", "P (λ y. Q y) x", "P (λ x. Q x) y"),
        (
            "(x : A) → P (λ x. Q x) x",
            "(a : A) → P (λ b. Q b) a",
            "(x : A) → P (λ y. Q x) x",
        ),
    ] {
        let declarations = format!("pub a-other : {other}\npub z-exact : {exact}");
        let it = Pinned::new(&[("logic/lib/src/Lib.antt", &declarations)]);
        let found = it.lookup(&["--conclusion", query]);
        assert_eq!(found.total, (2, 0), "{query}");
        assert_eq!(found.lemmas[0].import, "from lib use z-exact", "{query}");
    }
}

#[test]
fn enclosing_theorem_ignores_indented_signatures_and_record_expressions() {
    let source = "mod Top where
from Prim use T
pub law {𝓁} :
    needs.goal {𝓁}
law known =
    let x : T = known in
    record {
        field = x
}
mod Inner where
    pub nested : T
    nested = record { field = x }
";
    assert_eq!(declaration("Test.antt", source, 2), None);
    for line in 3..=9 {
        assert_eq!(
            declaration("Test.antt", source, line).as_deref(),
            Some("law")
        );
    }
    assert_eq!(
        declaration("Test.antt", source, 12).as_deref(),
        Some("nested")
    );
}
