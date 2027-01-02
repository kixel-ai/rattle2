use super::*;
use alloc::string::ToString;

const ROOT: &str = r#"
targets = ["host", "wasm32"]
repository = "kixel-ai/snek"
[rattle]
commit = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
[rattle.hosts.x86_64-linux]
compiler = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
stdlib = "ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa"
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
        ("maps", "[rs]\nexports = ['p::f']\ntargets = [\"host\", \"tsan\"]"),
        ("track", "deps = [\"maps\", \"kio\"]\n[rs]\nexports = ['p::f']\nwrappers = { rattle-track = [\"host\"] }"),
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
fn hosted_is_an_explicit_crate_setting() {
    let manifest = of(&[("a", ""), ("b", "hosted = true")]).unwrap();
    assert!(!manifest.hosted("a"));
    assert!(manifest.hosted("b"));
    assert!(!manifest.hosted("unknown"));
    assert_eq!(
        of(&[(
            "a",
            &format!("hosted = true\n{}", foreign("image.sh", "native.c"))
        )])
        .unwrap_err(),
        Error::HostedForeign("a".to_owned())
    );
}

#[test]
fn hosted_foreign_inputs_lift_the_native_image_conflict() {
    let text = r#"
hosted = true
[foreign]
image = "image.sh"
sources = ["native.c"]
axioms = "image.axioms"
stack = 1
[foreign.hosted]
imports = { "crate::call" = "crate_call" }
signatures = { "crate::call" = "fn() -> i32" }
axioms = "imports.axioms"
c = ["native.c"]
"#;
    let manifest = of(&[("a", text)]).unwrap();
    assert!(manifest.foreign("a").unwrap().hosted.is_some());
    let other = text.replace(
        "[foreign.hosted]",
        "[foreign.hosted]\nentry = \"other::main\"",
    );
    assert!(
        matches!(of(&[("a", &other)]), Err(Error::BadHosted(_, reason)) if reason.contains("entry"))
    );
}

#[test]
fn hosted_foreign_inputs_need_code() {
    let text = r#"
[foreign]
image = "image.sh"
sources = ["native.c"]
axioms = "image.axioms"
stack = 1
[foreign.hosted]
imports = { "crate::call" = "crate_call" }
signatures = { "crate::call" = "fn() -> i32" }
axioms = "imports.axioms"
"#;
    assert!(matches!(
        of(&[("a", text)]),
        Err(Error::BadHosted(_, reason)) if reason.contains("needs c or drivers")
    ));
}

#[test]
fn hosted_foreign_inputs_need_committed_signatures() {
    let text = r#"
[foreign]
image = "image.sh"
sources = ["native.c"]
axioms = "image.axioms"
stack = 1
[foreign.hosted]
imports = { "crate::call" = "crate_call" }
axioms = "imports.axioms"
c = ["native.c"]
"#;
    assert!(matches!(
        of(&[("a", text)]),
        Err(Error::BadHosted(_, reason)) if reason.contains("signatures")
    ));
}

#[test]
fn a_library_for_c_is_kept_beside_the_packages() {
    let c = "[c]\nsources = [\"b.c\"]\nopaque = [\"a::T\"]\nhost = [\"g\"]\nexports = { \"b::f\" = \"b_f\" }\nimports = { \"a::g\" = \"g\" }";
    let below = "deps = [\"a\"]\n".to_owned() + c;
    let manifest = of(&[("a", ""), ("b", &below), ("d", "[rs]\nexports = ['p::f']")]).unwrap();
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
fn a_program_just_for_web_is_kept_too() {
    let js = "[js]\nexports = { \"b::f\" = \"f\" }\ncalls = \"b::calls\"";
    let manifest = of(&[("b", js), ("d", "[rs]\nexports = ['p::f']")]).unwrap();
    let kept: Vec<_> = manifest.kept().collect();
    assert_eq!(kept, [("d", "d"), ("b", "b")]);
    assert_eq!(manifest.programs().count(), 1);
    let it = manifest.wanted("b").unwrap();
    assert_eq!(it.exports, ["b::f"]);
    assert_eq!(it.calls.as_deref(), Some("b::calls"));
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
    assert!(unknown.contains("no crate is named `wires`"));
    assert!(unknown.contains("snek status"));
    let same =
        |name: &str, a: &str, b: &str| Error::Same(name.to_owned(), [a.to_owned(), b.to_owned()]);
    let rs = "[rs]\nexports = ['p::f']";
    for (entries, expected) in [
        (&[("std", "")][..], Error::BadName("std".to_owned())),
        (&[("arena", "")], Error::BadName("arena".to_owned())),
        (&[("a/A", "")], Error::BadName("A".to_owned())),
        (&[("9a", "")], Error::BadName("9a".to_owned())),
        (&[("a/x", ""), ("b/x", "")], same("x", "a/x", "b/x")),
        (
            &[
                ("a", rs),
                ("b", "[rs]\npackage = \"a\"\nexports = ['p::f']"),
            ],
            same("a", "a", "b"),
        ),
        (
            &[("a", "deps = [\"b\"]")],
            Error::NoDep("a".to_owned(), "b".to_owned(), ["a".to_owned()].into()),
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
            &[("a", "[rs]\nexports = ['p::f']\nstand-ins = { a = \"x\" }")],
            Error::NoStandIn("a".to_owned(), "a".to_owned()),
        ),
        (
            &[
                (
                    "a",
                    "aliases = { \"b::m\" = \"a::m\" }\n[rs]\nexports = ['p::f']",
                ),
                ("b", ""),
            ],
            Error::BadAliases(
                "a".to_owned(),
                "`b::m` is of a crate that it doesn't use".to_owned(),
            ),
        ),
        (
            &[("a", "aliases = { \"a::m\" = \"a::n\" }")],
            Error::BadAliases(
                "a".to_owned(),
                "it has no [rs] or [js], so no binding is made of it".to_owned(),
            ),
        ),
        (
            &[("a", "model-only = true\n[rs]\nexports = []")],
            Error::TranslatedModel("a".to_owned()),
        ),
        (
            &[("a", "model-only = true\n[c]\nexports = {}")],
            Error::TranslatedModel("a".to_owned()),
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
fn unknown_names_suggest_close_matches_without_listing_every_crate() {
    let mut entries: Vec<(String, Entry)> = (0..250)
        .map(|it| (format!("crate_{it}"), toml::from_str("").unwrap()))
        .collect();
    entries.push(("moq_auth".to_owned(), toml::from_str("").unwrap()));
    let manifest = Manifest::new(root(), entries).unwrap();
    let error = manifest.folder("moq_aut").unwrap_err().to_string();
    assert!(error.contains("did you mean `moq_auth`"), "{error}");
    assert!(error.contains("snek status"));
    assert!(!error.contains("crate_249"));

    let many = manifest.folder("crate_").unwrap_err().to_string();
    assert!(
        many.contains("did you mean `crate_0`, `crate_1`, `crate_2`, `crate_3`, `crate_4`?"),
        "{many}"
    );

    let pin = root().pin("moq.wir").unwrap_err().to_string();
    assert!(pin.contains("did you mean `moq.wire`"), "{pin}");

    let dependency = of(&[("clock", ""), ("kio", "deps = ['clok']")])
        .unwrap_err()
        .to_string();
    assert!(dependency.contains("did you mean `clock`"), "{dependency}");
    assert!(!dependency.contains("snek status"), "{dependency}");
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
        "[rattle.stdlib]\n",
        "[rattle.hosts.aarch64-linux]\ncompiler = \"f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0\"\n",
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
fn apple_arm64_is_a_proving_host() {
    assert_eq!(Host::of("aarch64", "macos"), Some(Host::Arm64Darwin));
    assert_eq!(Host::Arm64Darwin.as_str(), "aarch64-darwin");
}

#[test]
fn only_a_commit_is_a_pin() {
    let root = root();
    assert!(root.pin("moq.wire").unwrap().starts_with("e0c7"));
    for name in ["wire", "moq", "moq."] {
        let refused = root.pin(name).unwrap_err().to_string();
        assert!(
            refused.contains("moq.wire") && refused.contains("[upstream.*.pins]"),
            "{refused}"
        );
    }
    assert!(
        root.pin("kodecs.wire")
            .unwrap_err()
            .to_string()
            .contains("[upstream.*.pins]")
    );
    let changed = |from: &str, to: &str| {
        assert_eq!(ROOT.matches(from).count(), 1, "{from}");
        Manifest::new(toml::from_str(&ROOT.replace(from, to)).unwrap(), Vec::new()).unwrap_err()
    };
    // A script would run it.
    assert!(matches!(
        changed("kixel-ai/snek", "--repo"),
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

    let bench = "[rs]\nexports = ['p::f']\n[[rs.benches]]\npackage = \"parity/relay\"\ncheckout = \"moq.wire\"";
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
        assert!(error.starts_with("the [oracle] of `a`"), "{error}");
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

const REV: &str = "17f1035e79815a7bc54e1acd9493c00362af6ce7";

/// A root's file with this crate of another repository.
fn with(name: &str, git: &str, rev: &str, path: &str) -> Root {
    let more =
        alloc::format!("[external.{name}]\ngit = \"{git}\"\nrev = \"{rev}\"\npath = \"{path}\"\n");
    toml::from_str(&[ROOT, &more].concat()).unwrap()
}

#[test]
fn a_crate_of_another_repository_is_pinned_by_its_commit() {
    let git = "https://github.com/moq-dev/kodecs";
    let new = |root: Root| Manifest::new(root, Vec::new());
    assert!(new(with("rbsp", git, REV, "rattle/rbsp")).is_ok());
    let short = &REV[..12];
    let upper = REV.to_uppercase();
    for (name, git, rev, path, expected) in [
        ("rbsp", git, "main", "rattle/rbsp", "`rev`"),
        ("rbsp", git, "refs/heads/main", "rattle/rbsp", "`rev`"),
        ("rbsp", git, "v1.0", "rattle/rbsp", "`rev`"),
        ("rbsp", git, short, "rattle/rbsp", "`rev`"),
        ("rbsp", git, &upper, "rattle/rbsp", "`rev`"),
        ("rbsp", git, REV, "../rbsp", "`path`"),
        ("rbsp", git, REV, "rattle/../rbsp", "`path`"),
        ("rbsp", git, REV, "/rattle/rbsp", "`path`"),
        ("rbsp", git, REV, "rattle/rbsp/", "`path`"),
        ("rbsp", git, REV, "rattle/a\\nb/rbsp", "`path`"),
        ("rbsp", git, REV, "rattle/other", "another name"),
        ("rbsp", "git@github.com:a/b", REV, "rattle/rbsp", "https://"),
        ("rbsp", "http://a.b/c", REV, "rattle/rbsp", "https://"),
        ("rbsp", "file:///tmp/a", REV, "rattle/rbsp", "https://"),
        ("rbsp", "ext::sh -c id", REV, "rattle/rbsp", "https://"),
        ("rbsp", "https://a:b@c.d/e", REV, "rattle/rbsp", "plain URL"),
        ("rbsp", "https://-a/b", REV, "rattle/rbsp", "plain URL"),
        ("std", git, REV, "rattle/std", "can't be the name"),
        ("arena", git, REV, "rattle/arena", "can't be the name"),
    ] {
        let error = new(with(name, git, rev, path)).unwrap_err().to_string();
        assert!(error.contains(expected), "{git} {rev} {path}: {error}");
    }
    for text in [
        "branch = \"main\"",
        "rev = \"a\"",
        "git = \"a\"\nrev = \"b\"",
    ] {
        let text = alloc::format!("{ROOT}[external.a]\n{text}\n");
        assert!(toml::from_str::<Root>(&text).is_err(), "{text}");
    }
}

#[test]
fn a_crate_of_another_repository_is_none_of_ours() {
    let root = || with("rbsp", "https://a.b/c", REV, "rattle/rbsp");
    let entry = |folder: &str, text: &str| (folder.to_owned(), toml::from_str(text).unwrap());
    let ours = || {
        let stands = "deps = [\"rbsp\"]\n[rs]\nexports = ['p::f']\nstand-ins = { bits = \"x\" }";
        [entry("a", "deps = [\"rbsp\"]"), entry("b", stands)].into()
    };
    let clash = Manifest::new(root(), [entry("x/rbsp", "")].into()).unwrap_err();
    let places = [
        "rattle/x/rbsp".to_owned(),
        alloc::format!("{REV}:rattle/rbsp"),
    ];
    assert_eq!(clash, Error::Clash("rbsp".to_owned(), places));

    let manifest = Manifest::new(root(), ours()).unwrap();
    assert!(!manifest.is_resolved() && self::ours().is_resolved());
    assert_eq!(manifest.chain("a").unwrap(), ["external/rbsp", "a"]);
    assert_eq!(manifest.crates().collect::<Vec<_>>(), ["a", "b"]);
    assert!(manifest.folder("rbsp").is_err() && !manifest.has("external/rbsp"));

    let outside = |name: &str, deps: &[&str]| {
        let mut from = root().external["rbsp"].clone();
        from.path = alloc::format!("rattle/{name}");
        let deps = deps.iter().map(|it| (*it).to_owned()).collect();
        let files = BTreeMap::new();
        let it = Outside {
            from,
            deps,
            is_model_only: name == "bits",
            files,
        };
        (name.to_owned(), it)
    };
    let resolve = |all: Vec<_>| {
        let manifest = Manifest::new(root(), ours()).unwrap();
        manifest.resolve(all.into_iter().collect(), Vec::new(), None)
    };
    let whole = resolve([outside("rbsp", &["bits"]), outside("bits", &[])].into()).unwrap();
    assert_eq!(
        whole.chain("a").unwrap(),
        ["external/bits", "external/rbsp", "a"]
    );
    assert_eq!(whole.below("a").unwrap(), ["bits", "rbsp"]);
    assert_eq!(whole.model_only(), ["bits"]);
    assert!(whole.is_model_only("external/bits") && !whole.is_model_only("a"));
    // What is hashed of our own files is the same on a host without the others.
    assert_eq!(whole.declared("a"), manifest.declared("a"));
    // The stand-in is for one that `rbsp` doesn't use after all.
    assert_eq!(
        resolve([outside("rbsp", &[])].into()).unwrap_err(),
        Error::NoStandIn("b".to_owned(), "bits".to_owned())
    );
    assert!(matches!(
        resolve([outside("rbsp", &["bits"]), outside("bits", &["rbsp"])].into()),
        Err(Error::Cycle(_))
    ));
}

#[test]
fn program_deps_stop_at_the_library_boundary() {
    let manifest = of(&[
        ("base", ""),
        ("record", "deps = ['base']\n[oracle]\nharness = 'parity/x'\ncheckout = 'moq.wire'\nanswers = 'cases.txt'"),
        ("dual", "deps = ['base']\nprogram-deps = ['record']\n[rs]\nexports = ['p::f']\nstand-ins = { record = 'ours::record' }"),
        ("consumer", "deps = ['dual']"),
    ]).unwrap();
    assert_eq!(manifest.chain("dual").unwrap(), ["base", "record", "dual"]);
    assert_eq!(manifest.below("dual").unwrap(), ["base", "record"]);
    assert_eq!(manifest.library_below("dual").unwrap(), ["base"]);
    assert_eq!(
        manifest.answers("dual").unwrap(),
        ["rattle/record/cases.txt".to_owned()].into()
    );
    assert!(manifest.answers("consumer").unwrap().is_empty());
    assert_eq!(
        manifest.chain("consumer").unwrap(),
        ["base", "dual", "consumer"]
    );
    assert_eq!(manifest.below("consumer").unwrap(), ["base", "dual"]);
    for folder in ["consumer", "dual"] {
        assert_eq!(manifest.declared(folder), manifest.chain(folder));
        assert_eq!(
            manifest.library_declared(folder),
            manifest.library_chain(folder)
        );
    }
    // Even if a sibling brings record, the library alone still sees only base.
    assert_eq!(
        manifest.seen(
            Some("dual"),
            ["record".to_owned(), "base".to_owned()].into()
        ),
        ["base"]
    );
}

#[test]
fn program_deps_are_resolved_and_checked() {
    let program = "program-deps = ['b']";
    assert_eq!(
        of(&[("a", program)]).unwrap_err(),
        Error::NoDep("a".into(), "b".into(), ["a".into()].into())
    );
    assert_eq!(
        of(&[("a", program), ("b", "deps = ['a']")]).unwrap_err(),
        Error::Cycle(["a", "b", "a"].map(ToOwned::to_owned).into())
    );
    for duplicate in [
        "deps = ['b']\nprogram-deps = ['b']",
        "program-deps = ['b','b']",
    ] {
        assert_eq!(
            of(&[("a", duplicate), ("b", "")]).unwrap_err(),
            Error::Duplicate("a".into(), "b".into())
        );
    }
    let root = with("b", "https://a.b/c", REV, "rattle/b");
    let manifest = Manifest::new(
        root,
        [("a".into(), toml::from_str(program).unwrap())].into(),
    )
    .unwrap();
    assert_eq!(manifest.declared("a").unwrap(), ["external/b", "a"]);
    assert_eq!(manifest.library_declared("a").unwrap(), ["a"]);
}

#[test]
fn both_dispatch_modes_run_on_cpus_missing_a_feature() {
    let manifest = of(&[
        (
            "parser",
            "[rs]\nexports = ['p::f']\navx2 = \"leaves\"\navx2-roots = [\"parser::scan\"]",
        ),
        ("kernel", "[rs]\nexports = ['p::f']\navx2 = true"),
        ("other", "[rs]\nexports = ['p::f']\navx2 = false"),
    ])
    .unwrap();
    assert_eq!(manifest.tested_on(Runner::Avx2), ["kernel", "parser"]);
    assert!(
        of(&[(
            "other",
            "[rs]\nexports = ['p::f']\navx2-roots = [\"other::f\"]"
        )])
        .unwrap_err()
        .to_string()
        .contains("avx2-roots")
    );
    assert!(toml::from_str::<Rs>("exports = []\navx2 = \"leaf\"").is_err());
}

#[test]
fn driver_facades_need_both_a_local_manifest_and_imports() {
    let valid = r#"
[ffi]
exports = ["a::queue"]
[c]
drivers = ["rattle/a/Cargo.toml"]
exports = {}
imports = { "raw::new" = "new_driver" }
"#;
    assert!(of(&[("a", valid)]).is_ok());
    for bad in [
        valid.replace("rattle/a", "../a"),
        valid.replace("\"rattle/a/Cargo.toml\"", ""),
        valid.replace("\"raw::new\" = \"new_driver\"", ""),
        valid.replace("exports = {}", "exports = { \"a::queue\" = \"queue\" }"),
    ] {
        assert!(of(&[("a", &bad)]).is_err(), "{bad}");
    }
}

#[test]
fn translations_cannot_have_empty_exports_targets_or_excuses() {
    for (text, key) in [
        ("[rs]\nexports = []", "exports"),
        ("[c]\nexports = {}", "exports"),
        ("[rs]\nexports = ['a::f']\ntargets = []", "targets"),
        (
            "[rs]\nexports = ['a::f']\nno-interp-reason = ' '",
            "no-interp-reason",
        ),
        (
            "[c]\nexports = { 'a::f' = 'f' }\nno-interp-reason = ''",
            "no-interp-reason",
        ),
    ] {
        let error = of(&[("a", text)]).unwrap_err().to_string();
        assert!(error.contains(key), "{error}");
    }
}

#[test]
fn hosted_link_arguments_cannot_introduce_untracked_files() {
    let fixture = include_str!("../../tests/hosted-foreign/snek.toml");
    let with = |args: &str| {
        let text = fixture.replace("[foreign.hosted]", &format!("[foreign.hosted]\n{args}"));
        of(&[("fixture", &text)])
    };
    with("libraries = ['-lm', '-framework', 'Security']\nflags = ['-pthread']").unwrap();
    for args in [
        "libraries = ['-l../x']",
        "libraries = ['-framework']",
        "flags = ['-Llocal']",
        "flags = ['@response']",
        "flags = ['-Wl,-T,script']",
        "flags = ['archive.a']",
    ] {
        assert!(matches!(with(args), Err(Error::BadHosted(..))), "{args}");
    }
}
