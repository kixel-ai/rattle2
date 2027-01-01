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
        let crates = at("crates");
        find(folders, &crates, &logic, &query, scoped).unwrap()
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
