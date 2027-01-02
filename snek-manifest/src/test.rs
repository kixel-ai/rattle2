use super::*;

#[test]
fn crate_patterns_are_strict_and_deterministic() {
    assert_eq!(
        CratePattern::parse("rattle/*").unwrap(),
        CratePattern::Glob {
            parent: "rattle".into(),
            prefix: "".into(),
            suffix: "".into()
        }
    );
    assert_eq!(
        CratePattern::parse("kodecs-*").unwrap(),
        CratePattern::Glob {
            parent: "".into(),
            prefix: "kodecs-".into(),
            suffix: "".into()
        }
    );
    for bad in ["", "../x", "a//b", "a/**", "a/*/*", ".tmp/*", "a/?"] {
        assert!(CratePattern::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn names_normalize_hyphens_and_refuse_invalid_identifiers() {
    assert_eq!(normalize_name("kodecs-h265"), Ok("kodecs_h265".into()));
    for bad in [
        "-foo", "foo-", "foo--bar", "1foo", "Foo", "_", "arena", "std",
    ] {
        assert!(normalize_name(bad).is_err(), "{bad}");
    }
    assert_eq!(check_package_name("kodecs-h265"), Ok("kodecs_h265".into()));
}

const ENTRY: &str = "[rs]\nexports = [\"c::f\", \"c::g\"]\n";

#[test]
fn release_feature_sets_are_distinct_and_ordered() {
    let text = r#"
        [release.crates.parked]
        release = false
        [release.crates.active]
        features = [["session", "default"], [], ["default"]]
    "#;
    let release = repository(text).unwrap().unwrap().release.unwrap();
    assert_eq!(release.crates["parked"].release, Some(false));
    assert_eq!(release.crates["parked"].features, None);
    assert_eq!(release.crates["active"].release, None);
    assert_eq!(
        release.crates["active"].features.as_ref().unwrap(),
        &[vec!["default", "session"], vec![], vec!["default"]]
    );
    for (sets, reason) in [
        ("[]", "at least one feature set"),
        (r#"[["x", "x"]]"#, "duplicate feature `x`"),
        (r#"[["x", "y"], ["y", "x"]]"#, "duplicate feature set"),
        ("[[], []]", "duplicate feature set"),
    ] {
        let err = repository(&format!("[release.crates.demo]\nfeatures = {sets}")).unwrap_err();
        assert!(err.to_string().contains(reason), "{err}");
    }
}

#[test]
fn a_key_of_another_name_is_refused_at_every_level() {
    for root in [
        "crates_dir = \"rattle\"",
        "mir_url = \"https://a\"",
        "[release]\npost_bump = []",
        "[release.crates.demo]\nfeature = []",
        "[release.crates.demo]\nfeatures = [\"default\"]",
        "[release.ffi]\ndemo = true",
        "[release.ffi.demo]\nmaven-group = \"dev.moq\"",
        "[release.ffi.demo]\ngo-repo = \"https://a/b\"",
    ] {
        assert!(toml::from_str::<Root>(root).is_err(), "{root}");
        assert!(repository(root).is_err(), "{root}");
    }
    for more in [
        "avx2_roots = []",
        "stand_ins = {}",
        "test_32bit = true",
        "zero = []",
        "zeroed = \"c::T\"",
        "unknown = 1",
        "[ffi]\nmay_panic = true",
        "[ffi]\nrefused_by_python = []",
        "[ffi]\nasync_functions = []",
        "[c]\nexports = {}\nimport = {}",
    ] {
        let text = format!("{ENTRY}{more}");
        assert!(toml::from_str::<Entry>(&text).is_err(), "{text}");
        assert!(repository(&text).is_err(), "{text}");
    }
    let text = format!(
        "{ENTRY}avx2 = \"leaves\"\navx2-roots = [\"c::f\"]\ntest-32bit = true\nzeroed = [\"c::T\"]\n[rs.stand-ins]\na = \"b\""
    );
    let rs = toml::from_str::<Entry>(&text).unwrap().rs.unwrap();
    assert_eq!((rs.avx2, rs.avx2_roots.len()), (Avx2::Leaves, 1));
    assert_eq!(rs.zeroed, ["c::T"]);
    assert!(rs.test_32bit && rs.stand_ins.contains_key("a"));
}

#[test]
fn a_library_says_where_it_is_published() {
    let text = "[release.ffi.demo]\nmaven_group = \"dev.moq\"\nmaven_url = \"https://m\"\nswift_repo = \"https://s\"\ngo_repo = \"https://g\"";
    let release = repository(text).unwrap().unwrap().release.unwrap();
    let demo = &release.ffi["demo"];
    let all = [
        &demo.maven_group,
        &demo.maven_url,
        &demo.swift_repo,
        &demo.go_repo,
    ];
    assert_eq!(
        all.map(|it| it.as_deref().unwrap()),
        ["dev.moq", "https://m", "https://s", "https://g"]
    );
}

/// Such a crate has no other key, and must not look like the root of a repository.
#[test]
fn a_model_only_crate_is_no_repository() {
    let text = "model-only = true";
    assert!(repository(text).unwrap().is_none());
    assert!(toml::from_str::<Entry>(text).unwrap().model_only);
    assert!(!toml::from_str::<Entry>(ENTRY).unwrap().model_only);
    for text in ["model_only = true", "model-only = 1"] {
        assert!(repository(text).is_err(), "{text}");
    }
}

/// Nor must one that only picks its backend.
#[test]
fn a_hosted_crate_is_no_repository() {
    let text = "hosted = true";
    assert!(repository(text).unwrap().is_none());
    assert!(toml::from_str::<Entry>(text).unwrap().hosted);
    assert!(!toml::from_str::<Entry>(ENTRY).unwrap().hosted);
    for text in [
        "hosted = 1",
        "hosted = \"true\"",
        "Hosted = true",
        "[hosted]",
    ] {
        assert!(repository(text).is_err(), "{text}");
    }
}

#[test]
fn ffi_names_only_what_it_can() {
    let check = |ffi: &str| {
        let text = format!("{ENTRY}[ffi]\n{ffi}");
        toml::from_str::<Entry>(&text).unwrap().check_ffi()
    };
    assert_eq!(
        check("refused = [\"c::f\"]\nrefused-by-python = [\"c::g\"]"),
        Ok(())
    );
    // Python has no async calls to lose.
    assert_eq!(
        check("refused-by-python = [\"c::g\"]\nasync-functions = [\"c::f\", \"c::g\"]"),
        Ok(())
    );
    for (ffi, why) in [
        ("refused = [\"c::h\"]", "doesn't export c::h"),
        ("refused-by-python = [\"c::h\"]", "doesn't export c::h"),
        (
            "refused = [\"c::f\"]\nrefused-by-python = [\"c::f\"]",
            "duplicate",
        ),
        ("async-functions = [\"c::h\"]", "no export at `c::h`"),
        ("async-functions = [\"c::f\", \"c::f\"]", "duplicate"),
        (
            "refused = [\"c::f\"]\nasync-functions = [\"c::f\"]",
            "is refused",
        ),
        ("poll = [\"a\", \"a\"]", "two distinct paths"),
        ("parts = { \"c::T\" = \"usize\" }", "invalid parts"),
    ] {
        let error = check(ffi).expect_err(ffi);
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn tools_are_optional_and_strict() {
    let root = |text: &str| toml::from_str::<Root>(text);
    assert!(root("").unwrap().tools.is_none());
    let hash = "a".repeat(64);
    let text = format!(
        "[tools]\nurl = \"https://a\"\n[tools.hosts.x86_64-windows]\nsha256 = \"{hash}\"\nurl = \"https://b\""
    );
    let tools = root(&text).unwrap().tools.unwrap();
    assert_eq!(tools.url.as_deref(), Some("https://a"));
    let hosts = tools.hosts.unwrap();
    let bundle = &hosts[&ToolHost::X64Windows];
    assert_eq!(bundle.sha256.to_string(), hash);
    assert_eq!(bundle.url.as_deref(), Some("https://b"));
    for refused in [
        // It would say nothing.
        "[tools]".to_owned(),
        "[tools]\nurls = \"https://a\"".to_owned(),
        format!("[tools.hosts.riscv64-linux]\nsha256 = \"{hash}\""),
        "[tools.hosts.x86_64-linux]\nurl = \"https://a\"".to_owned(),
        "[tools.hosts.x86_64-linux]\nsha256 = \"a\"".to_owned(),
        "[tools.hosts.x86_64-linux]".to_owned(),
    ] {
        assert!(root(&refused).is_err(), "{refused}");
        assert!(repository(&refused).is_err(), "{refused}");
    }
}

#[test]
fn a_type_has_a_name_that_every_language_can_have() {
    let read = |line: &str| {
        let text = format!("{ENTRY}[rs.types]\n{line}");
        toml::from_str::<Entry>(&text).map(|it| it.rs.unwrap().types)
    };
    let types = read("\"c::node::Op\" = \"NodeOp\"\n\"d::Op\" = \"Op_2\"").unwrap();
    assert_eq!(types["c::node::Op"], "NodeOp");
    assert_eq!(types["d::Op"], "Op_2");
    for name in [
        "", "_", "nodeOp", "type", "u32", "mir", "2Op", "Node Op", "Node::Op", "r#Op", "Öp", "Opé",
        "Op-2", "Self", "Option", "Vec", "Eq", "FnMut",
    ] {
        let error = read(&format!("\"c::Op\" = {name:?}")).expect_err(name);
        let start = format!("`[rs.types]` calls c::Op `{name}`");
        assert!(error.to_string().contains(&start), "{error}");
    }
    for path in ["Op", "", "::Op", "c::", "c::::Op"] {
        let error = read(&format!("{path:?} = \"NodeOp\"")).expect_err(path);
        assert!(error.to_string().contains("isn't the path"), "{error}");
    }
    let twice = "\"c::Op\" = \"A\"\n\"c::Op\" = \"B\"";
    assert!(read(twice).unwrap_err().to_string().contains("duplicate"));
    assert!(read("\"c::Op\" = { name = \"A\" }").is_err());
}

fn aliases(text: &str) -> Result<Aliases, String> {
    let entry = toml::from_str::<Entry>(&format!("aliases = {{ {text} }}"));
    entry
        .map(|it| it.aliases)
        .map_err(|it| it.message().to_owned())
}

#[test]
fn aliases_rewrite_whole_paths_once() {
    assert_eq!(Aliases::default().apply("raw::Type"), "raw::Type");
    let all = aliases("\"a::b\" = \"c::d\", \"c::d\" = \"e\"").unwrap();
    for (from, to) in [
        ("a::b::impl-T::new", "c::d::impl-T::new"),
        ("Option<a::b::T>", "Option<c::d::T>"),
        ("Result<a::b::T, c::d::T>", "Result<c::d::T, e::T>"),
        ("(a::b, a::b::é)", "(c::d, c::d::é)"),
        ("a::bc::T", "a::bc::T"),
        ("aa::b::T", "aa::b::T"),
        ("x::a::b::T", "x::a::b::T"),
    ] {
        assert_eq!(all.apply(from), to);
    }
}

#[test]
fn aliases_that_mean_nothing_or_two_things_are_refused() {
    for (text, why) in [
        ("\"\" = \"a\"", "invalid"),
        ("\"a\" = \"::b\"", "invalid"),
        ("\"a::\" = \"b\"", "invalid"),
        ("\"a\" = \"b c\"", "invalid"),
        ("\"a\" = \"a\"", "invalid"),
        ("\"a\" = \"x\", \"a::b\" = \"y\"", "overlapping"),
        (
            "\"a\" = \"x\", \"a0\" = \"y\", \"a::b\" = \"z\"",
            "overlapping",
        ),
        ("\"a\" = \"x\", \"b\" = \"x\"", "both have the alias"),
    ] {
        let error = aliases(text).unwrap_err();
        assert!(error.contains(why), "{text}: {error}");
    }
    let one = aliases("\"a\" = \"x\"").unwrap();
    assert_eq!(one.clone().join(one.clone()), Ok(one.clone()));
    for (more, why) in [
        ("\"a\" = \"y\"", "conflicting"),
        ("\"a::b\" = \"y\"", "overlapping"),
        ("\"b\" = \"x\"", "both have the alias"),
    ] {
        let error = one.clone().join(aliases(more).unwrap()).unwrap_err();
        assert!(error.contains(why), "{more}: {error}");
    }
}

/// `aliases` alone makes it a crate's file, not a repository's.
#[test]
fn a_crate_with_aliases_is_no_repository() {
    assert!(repository("aliases = { a = \"b\" }").unwrap().is_none());
    assert!(repository("aliases = { a = \"a\" }").is_err());
}

#[test]
fn only_nonempty_root_manifests_are_roots() {
    for text in ["", "# crate", "deps = []"] {
        assert!(repository(text).unwrap().is_none(), "{text}");
    }
    for text in [
        "targets = ['host']",
        "[upstream]",
        "[external]",
        "crates = ['libs/*']",
    ] {
        assert!(repository(text).unwrap().is_some(), "{text}");
    }
    for text in [
        "crates-dir = '../outside'",
        "crates = ['../outside/*']",
        "targets = []\ndeps = []",
    ] {
        assert!(repository(text).is_err(), "{text}");
    }
}

#[test]
fn pins_and_build_inputs_are_local_and_unambiguous() {
    let rev = "abcdef6789012345678901234567890123456789";
    let pin = |path: &str, rev: &str| {
        format!("[external.lib]\ngit = 'https://example.org/lib'\nrev = '{rev}'\npath = '{path}'")
    };
    repository(&pin("libs/lib", rev)).unwrap();
    for bad in ["main", &rev[..39], &rev.to_uppercase()] {
        assert!(repository(&pin("libs/lib", bad)).is_err());
    }
    for bad in [
        "",
        "../x",
        "nested/../x",
        "a//b",
        "/x",
        "C:/x",
        r"..\x",
        "./x",
    ] {
        assert!(repository(&pin(bad, rev)).is_err(), "{bad}");
        for field in ["drivers", "sources"] {
            let text = format!("[c]\nexports = {{}}\n{field} = ['{bad}']");
            assert!(toml::from_str::<Entry>(&text).is_err(), "{text}");
        }
        for field in ["image", "sources", "axioms"] {
            let text =
                "[foreign]\nimage = 'image'\nsources = ['sources']\naxioms = 'axioms'\nstack = 1"
                    .replace(&format!("'{field}'"), &format!("'{bad}'"));
            assert!(toml::from_str::<Entry>(&text).is_err(), "{text}");
        }
    }
    let text = format!("{ENTRY}[rs.types]\n'a::A' = 'Same'\n'b::B' = 'Same'");
    assert!(
        toml::from_str::<Entry>(&text)
            .unwrap_err()
            .to_string()
            .contains("Same")
    );
}

#[test]
fn aliases_leave_hyphenated_mir_identifiers_whole() {
    let all = aliases("T = 'U', foo = 'bar', extern = 'other'").unwrap();
    assert_eq!(
        all.apply("impl-T::extern-foo<T, foo>"),
        "impl-T::extern-foo<U, bar>"
    );
}

#[test]
fn glob_ends_cannot_overlap() {
    for parent in ["", "rattle/"] {
        let pattern = CratePattern::parse(&format!("{parent}foo*foo")).unwrap();
        for child in ["foo", "fooo", "foofoo", "fooXfoo"] {
            assert_eq!(
                pattern.matches(&format!("{parent}{child}")),
                child.len() >= 6
            );
        }
    }
}

#[test]
fn legacy_roots_translate_skips_once_and_reject_mixed_keys() {
    for (key, pattern, skip) in [
        ("", "rattle/*", "rattle/old"),
        ("crates-dir = '.'", "*", "old"),
        ("crates_dir = 'other'", "other/*", "other/old"),
    ] {
        let mut table = format!("{key}\nskipped = ['old']").parse().unwrap();
        adapt_crates(&mut table).unwrap();
        adapt_crates(&mut table).unwrap();
        let root: Root = table.try_into().unwrap();
        assert_eq!(root.crates, [pattern]);
        assert_eq!(root.skipped, [skip.to_owned()].into());
    }
    for other in ["crates = ['x/*']", "crates_dir = 'x'"] {
        let mut table = format!("crates-dir = 'x'\n{other}").parse().unwrap();
        assert!(adapt_crates(&mut table).unwrap_err().contains("both"));
    }
}
