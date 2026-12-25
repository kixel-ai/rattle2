use super::*;
use alloc::string::ToString;

const ROOT: &str = r#"
targets = ["host", "wasm32"]
repository = "kixel-ai/rattle2"
[rattle]
commit = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
compiler = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
stdlib = { release = "stdlib-3237c149", sha256 = "ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa" }
[upstream.moq]
url = "https://github.com/moq-dev/moq"
pins = { wire = "e0c7a57fbdca1d71c3e7b57f670f848f2e3d18a5" }
"#;

fn root() -> Root {
    toml::from_str(ROOT).unwrap()
}

/// Folders, each with what it says.
fn of(entries: &[(&str, &str)]) -> Result<Manifest, Error> {
    let read = |it: &(&str, &str)| (it.0.to_owned(), toml::from_str(it.1).unwrap());
    Manifest::new(root(), entries.iter().map(read).collect())
}

fn ours() -> Manifest {
    of(&[
        ("clock", ""),
        ("kio", "deps = [\"clock\"]"),
        ("maps", "[rs]\nexports = []\ntargets = [\"host\", \"tsan\"]"),
        ("track", "deps = [\"maps\", \"kio\"]\n[rs]\nexports = []\nwrappers = { rattle-track = [\"host\"] }"),
        ("kongest", "deps = [\"kio\"]"),
        ("kongest/facade", "deps = [\"kongest\", \"kio\"]\n[rs]\npackage = \"kongest\"\nexports = [\"facade::f\"]\nstand-ins = { clock = \"ours::clock\" }"),
    ])
    .unwrap()
}

#[test]
fn a_crate_brings_those_that_it_uses() {
    let manifest = ours();
    let chain = |name: &str| manifest.chain(manifest.folder(name).unwrap()).unwrap();
    assert_eq!(chain("kio"), ["clock", "kio"]);
    assert_eq!(chain("maps"), ["maps"]);
    assert_eq!(chain("track"), ["maps", "clock", "kio", "track"]);
    // The package has another folder than the library of that name.
    let facade = ["clock", "kio", "kongest", "kongest/facade"];
    assert_eq!(chain("kongest"), facade);
    assert_eq!(chain("facade"), facade);
    assert_eq!(manifest.chain("kongest").unwrap(), facade[..3]);
    assert_eq!(manifest.chain("no"), None);
    let programs: Vec<_> = manifest.programs().collect();
    assert_eq!(
        programs,
        [
            ("kongest", "kongest/facade"),
            ("maps", "maps"),
            ("track", "track")
        ]
    );
    assert_eq!(manifest.program_in("kongest"), None);
    assert_eq!(manifest.program_in("kongest/facade"), Some("kongest"));
}

#[test]
fn a_package_is_tested_where_its_file_says() {
    let manifest = ours();
    assert_eq!(
        manifest.tested_on(Runner::Host),
        ["kongest", "maps", "track", "rattle-track"]
    );
    assert_eq!(manifest.tested_on(Runner::Tsan), ["maps"]);
    assert_eq!(manifest.tested_on(Runner::Wasm32), ["kongest", "track"]);
    assert_eq!(
        manifest.built_for(Runner::Wasm32),
        ["kongest", "track", "rattle-track"]
    );
}

fn foreign(image: &str, source: &str) -> String {
    alloc::format!(
        "[foreign]\nimage = \"{image}\"\nsources = [\"{source}\"]\naxioms = \"a.axioms\"\nstack = 1"
    )
}

#[test]
fn a_program_names_its_foreign_code() {
    let manifest = of(&[("a", &foreign("b/image.sh", "c")), ("b", "")]).unwrap();
    let it = manifest.foreign("a").unwrap();
    assert_eq!(
        (&*it.image, &*it.axioms, it.stack),
        ("b/image.sh", "a.axioms", 1)
    );
    assert_eq!(it.sources, ["c"]);
    assert!(manifest.foreign("b").is_none());
}

#[test]
fn a_library_for_c_is_kept_beside_the_packages() {
    let c = "[c]\nsources = [\"b.c\"]\nopaque = [\"a::T\"]\nhost = [\"g\"]\nexports = { \"b::f\" = \"b_f\" }\nimports = { \"a::g\" = \"g\" }";
    let below = "deps = [\"a\"]\n".to_owned() + c;
    let manifest = of(&[("a", ""), ("b", &below), ("d", "[rs]\nexports = []")]).unwrap();
    let kept: Vec<_> = manifest.kept().collect();
    assert_eq!(kept, [("d", "d"), ("b", "b")]);
    assert_eq!(manifest.programs().count(), 1);
    assert_eq!(manifest.kept_in("b"), Some("b"));
    assert_eq!(manifest.kept_in("a"), None);
    let it = manifest.c("b").unwrap();
    assert_eq!((&*it.exports["b::f"], &*it.imports["a::g"]), ("b_f", "g"));
    assert_eq!(it.sources, ["b.c"]);
    assert_eq!(it.opaque, ["a::T".to_owned()].into());
    assert_eq!(it.host, ["g".to_owned()].into());
    assert!(manifest.c("d").is_none() && manifest.rs("b").is_none());
}

#[test]
fn a_library_for_javascript_is_kept_too() {
    let js = "[js]\nexports = { \"b::f\" = \"f\" }\ncalls = \"b::calls\"\n\
              [js.vec]\nany = [\"b::push\"]\ncopy = [\"b::get\"]\nother = [\"b::at\"]\ncopied = [\"u8\"]\nmoved = [\"b::T\"]";
    let both = "[rs]\nexports = []\n[js]\nrefused = [\"d::f\"]";
    let manifest = of(&[("b", js), ("d", both)]).unwrap();
    let kept: Vec<_> = manifest.kept().collect();
    assert_eq!(kept, [("d", "d"), ("b", "b")]);
    assert_eq!(manifest.programs().count(), 1);
    let it = manifest.js("b").unwrap();
    assert_eq!(it.functions(), ["b::f", "b::push", "b::get", "b::at"]);
    assert_eq!(
        (&*it.vec.copied, &*it.vec.moved),
        (&["u8".to_owned()][..], &["b::T".to_owned()][..])
    );
    for more in [
        "[rs]\nexports = []",
        "[c]\nexports = {}",
        &foreign("image.sh", "x"),
    ] {
        let text = [js, more].join("\n");
        assert_eq!(
            of(&[("a", &text)]).unwrap_err(),
            Error::BadJs("a".to_owned())
        );
    }
    for text in ["[js]", "[rs]\nexports = []\n[js]\ncalls = \"a::calls\""] {
        assert_eq!(
            of(&[("a", text)]).unwrap_err(),
            Error::BadJs("a".to_owned())
        );
    }
}

#[test]
fn a_mistake_is_refused_and_named() {
    let unknown = ours().folder("wires").unwrap_err().to_string();
    assert!(
        unknown.starts_with("no crate is named `wires`; there are ") && unknown.ends_with("track")
    );
    let same =
        |name: &str, a: &str, b: &str| Error::Same(name.to_owned(), [a.to_owned(), b.to_owned()]);
    let rs = "[rs]\nexports = []";
    for (entries, expected) in [
        (&[("std", "")][..], Error::BadName("std".to_owned())),
        (&[("a/A", "")], Error::BadName("A".to_owned())),
        (&[("9a", "")], Error::BadName("9a".to_owned())),
        (
            &[("a", "[rs]\npackage = \"a-b\"\nexports = []")],
            Error::BadName("a-b".to_owned()),
        ),
        (&[("a/x", ""), ("b/x", "")], same("x", "a/x", "b/x")),
        (
            &[("a", rs), ("b", "[rs]\npackage = \"a\"\nexports = []")],
            same("a", "a", "b"),
        ),
        (
            &[("a", "deps = [\"b\"]")],
            Error::NoDep("a".to_owned(), "b".to_owned()),
        ),
        (
            &[("a", "deps = [\"b\"]"), ("b", "deps = [\"a\"]")],
            Error::Cycle(["a", "b", "a"].map(ToOwned::to_owned).into()),
        ),
        // `a` is outside of it.
        (
            &[
                ("a", "deps = [\"b\"]"),
                ("b", "deps = [\"c\"]"),
                ("c", "deps = [\"b\"]"),
            ],
            Error::Cycle(["b", "c", "b"].map(ToOwned::to_owned).into()),
        ),
        (
            &[("a", "[rs]\nexports = []\nstand-ins = { a = \"x\" }")],
            Error::NoStandIn("a".to_owned(), "a".to_owned()),
        ),
        (
            &[("a", &*foreign("image.sh", "../x"))],
            Error::BadPath("a".to_owned(), "../x".to_owned()),
        ),
        (
            &[("a", &*foreign("/image.sh", "x"))],
            Error::BadPath("a".to_owned(), "/image.sh".to_owned()),
        ),
        (
            &[("a", &*[&*foreign("image.sh", "x"), rs].join("\n"))],
            Error::ForeignRs("a".to_owned()),
        ),
        (
            &[("a", &*["[c]\nexports = {}", rs].join("\n"))],
            Error::OtherThanC("a".to_owned(), "rs"),
        ),
        (
            &[(
                "a",
                &*["[c]\nexports = {}", &foreign("image.sh", "x")].join("\n"),
            )],
            Error::OtherThanC("a".to_owned(), "foreign"),
        ),
        (
            &[("a", "[c]\nexports = {}\nsources = [\"../b.c\"]")],
            Error::BadPath("a".to_owned(), "../b.c".to_owned()),
        ),
    ] {
        assert_eq!(of(entries).unwrap_err(), expected);
    }
    assert_eq!(check_chain("a", &[]), Err(Error::Empty("a".to_owned())));
}

#[test]
fn an_unknown_key_is_refused() {
    for text in [
        "dep = []",
        "exports = []",
        "[rs]\nexport = []\nexports = []",
        "[rs]\nexports = []\nstand_ins = {}",
        "[rs]\nexports = []\ntargets = [\"wasm64\"]",
        // It was read as the first two.
        "[rs]\nexports = []\n[[rs.benches]]\npackage = \"a\"\npairs = [[\"a\", \"b\", \"c\"]]",
        "[rs]\nexports = []\n[[rs.benches]]\npackage = \"a\"\nthreads = [[\"a\"]]",
        "[c]\nimports = {}",
        "[c]\nexports = []",
        "[c]\nexports = {}\nimport = {}",
        "[foreign]\nimage = \"a\"\naxioms = \"b\"\nstack = 1",
        "[foreign]\nimage = \"a\"\nsources = []\naxioms = \"b\"\nstack = -1",
        "[foreign]\nimage = \"a\"\nsources = []\naxioms = \"b\"\nstack = 1\naxiom = []",
    ] {
        assert!(toml::from_str::<Entry>(text).is_err(), "{text}");
    }
    for more in [
        "target = []\n",
        "[rattle.stdlib2]\n",
        "[upstream.a]\nurl = \"\"\npin = {}\n",
    ] {
        let text = if more.starts_with('[') {
            [ROOT, more].concat()
        } else {
            [more, ROOT].concat()
        };
        assert!(toml::from_str::<Root>(&text).is_err(), "{more}");
    }
}

#[test]
fn only_a_commit_is_a_pin() {
    let root = root();
    assert!(root.pin("moq.wire").unwrap().starts_with("e0c7"));
    for name in ["wire", "moq", "moq.", "kodecs.wire"] {
        let refused = root.pin(name).unwrap_err().to_string();
        assert!(refused.ends_with("there are moq.wire"), "{refused}");
    }
    let changed = |from: &str, to: &str| {
        assert_eq!(ROOT.matches(from).count(), 1, "{from}");
        Manifest::new(toml::from_str(&ROOT.replace(from, to)).unwrap(), Vec::new()).unwrap_err()
    };
    // A script would run it.
    assert!(matches!(
        changed("stdlib-3237c149", "$(id)"),
        Error::BadWord(_)
    ));
    assert!(matches!(
        changed("kixel-ai/rattle2", "--repo"),
        Error::BadWord(_)
    ));
    assert!(matches!(changed("e0c7a57", "main"), Error::BadCommit(_)));
    assert!(matches!(
        changed("3237c1496", "3237C1496"),
        Error::BadCommit(_)
    ));
}

#[test]
fn a_bench_compares_the_recorded_cases_unless_it_names_others() {
    let bench = |text: &str| toml::from_str::<Bench>(text).unwrap();
    let cases = bench("package = \"parity/a\"\n");
    assert_eq!(cases.name, "cases");
    let recorded = ["recorded[a/*/port]", "recorded[a/*/original]"].map(str::to_owned);
    assert_eq!(cases.compared("a", false), [recorded]);
    let own = bench("package = \"a\"\npairs = [[\"f\", \"g\"]]\nthreads = [[\"h\", \"i\"]]\n");
    let [counted, timed] = [false, true].map(|it| own.compared("a", it));
    assert_eq!(counted, [["f", "g"].map(str::to_owned)]);
    assert_eq!(
        timed,
        [["f", "g"], ["h", "i"]].map(|it| it.map(str::to_owned))
    );
    // Without a clock, nothing takes the place of threads.
    assert!(
        bench("package = \"a\"\nthreads = [[\"h\", \"i\"]]\n")
            .compared("a", false)
            .is_empty()
    );
    assert!(toml::from_str::<Bench>("package = \"a\"\npair = []\n").is_err());
}

const BLOB: &str = "a71be9dcf92195d5e6827307baab28de00327224";

/// What a crate says that ports this file, and more.
fn port(path: &str, more: &str) -> String {
    alloc::format!("{more}\n[oracle.files.\"moq.wire\"]\n\"{path}\" = \"{BLOB}\"")
}

const HARNESS: &str = "[oracle]\nharness = \"parity/wire\"\n";

#[test]
fn a_harness_has_the_sources_that_its_crates_name() {
    let whole = HARNESS.to_owned() + "checkout = \"moq.wire\"";
    let some = HARNESS.to_owned() + "ported = [\"moq.wire\"]";
    let (a, b) = (port("src/a.rs", ""), port("src/b.rs", &some));
    let manifest = of(&[("a", &a), ("b", &b)]).unwrap();
    let files = ["src/a.rs", "src/b.rs"].map(|it| (it, ("moq.wire", BLOB)));
    let sources = manifest.sources("parity/wire").unwrap();
    assert_eq!(sources, Some(Sources::Ported(files.into())));
    assert_eq!(manifest.sources("parity/no").unwrap(), None);
    let ported: Vec<_> = manifest.ported().map(|it| (it.folder, it.path)).collect();
    assert_eq!(ported, [("a", "src/a.rs"), ("b", "src/b.rs")]);

    let bench =
        "[rs]\nexports = []\n[[rs.benches]]\npackage = \"parity/relay\"\ncheckout = \"moq.wire\"";
    let manifest = of(&[("a", &whole), ("b", &whole), ("c", bench)]).unwrap();
    for harness in ["parity/wire", "parity/relay"] {
        let sources = manifest.sources(harness).unwrap();
        assert_eq!(sources, Some(Sources::Checkout("moq.wire")));
    }
    let error = of(&[("a", &whole), ("b", &some)]).unwrap_err();
    assert!(error.to_string().contains("other sources"), "{error}");
}

#[test]
fn crates_may_port_parts_of_one_file_as_it_is_in_one_commit() {
    let some = HARNESS.to_owned() + "ported = [\"moq.wire\"]";
    let (a, b) = (port("src/a.rs", ""), port("src/a.rs", &some));
    let manifest = of(&[("a", &a), ("b", &b)]).unwrap();
    let sources = manifest.sources("parity/wire").unwrap();
    let files = [("src/a.rs", ("moq.wire", BLOB))];
    assert_eq!(sources, Some(Sources::Ported(files.into())));

    let other = a.replace(BLOB, &BLOB.replace('a', "b"));
    let error = of(&[("a", &other), ("b", &b)]).unwrap_err();
    assert!(error.to_string().contains("src/a.rs"), "{error}");
}

#[test]
fn an_oracle_that_makes_no_sense_is_refused() {
    let refused = |text: &str| of(&[("a", text)]).unwrap_err().to_string();
    for text in [
        "[oracle]\nanswers = \"moq.txt\"",
        HARNESS,
        &(HARNESS.to_owned() + "checkout = \"moq.wire\"\nported = [\"moq.wire\"]"),
    ] {
        let error = refused(text);
        assert!(error.starts_with("the [oracle] of rattle/a"), "{error}");
    }
    assert!(refused(&(HARNESS.to_owned() + "checkout = \"moq.no\"")).contains("moq.no"));
    assert!(refused(&port("../a.rs", "")).contains("../a.rs"));
    assert!(refused(&port("a.rs", "").replace(BLOB, "main")).contains("main"));
    let text = "[oracle]\nharness = \"/etc\"\ncheckout = \"moq.wire\"";
    assert!(refused(text).contains("/etc"));
}

#[test]
fn a_library_lists_its_handles_and_pointers() {
    let read = |text: &str| toml::from_str::<Entry>(text);
    let entry =
        read("[c]\nhandles = [\"a::Held\"]\npointers = [\"a::Handle\"]\nexports = {}").unwrap();
    let c = entry.c.unwrap();
    assert!(c.handles.contains("a::Held") && c.pointers.contains("a::Handle"));
    assert!(read("[c]\npointer = [\"a::Handle\"]\nexports = {}").is_err());
}
