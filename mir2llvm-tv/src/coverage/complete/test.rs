use super::*;

const LISTS: &str = r#"
shadow-exempt = ["rattle/qmux"]
[excluded]
"rattle/jni" = "no rule"
["mir2llvm/tests/small.mir"]
["rattle/rs"]
["rattle/c"]
c = true
["rattle/js".wasm32]
web = true
"#;

fn crates() -> BTreeMap<String, Section> {
    [
        ("rattle/qmux", Section::Rs),
        ("rattle/jni", Section::C),
        ("rattle/rs", Section::Rs),
        ("rattle/c", Section::C),
        ("rattle/js", Section::Js),
    ]
    .map(|(path, own)| (path.to_owned(), own))
    .into()
}

#[track_caller]
fn refuses(text: &str, crates: &BTreeMap<String, Section>, why: &str) {
    let (wrong, ..) = compare(text, crates).unwrap();
    assert!(
        wrong.len() == 1 && wrong[0].contains(why),
        "{why}: {wrong:?}"
    );
}

#[test]
fn each_crate_is_in_one_place() {
    let (wrong, excluded, counts) = compare(LISTS, &crates()).unwrap();
    assert_eq!(wrong, Vec::<String>::new());
    assert_eq!(excluded["rattle/jni"], "no rule");
    let expected = Counts {
        covered: 3,
        excluded: 1,
        shadow: 1,
    };
    assert_eq!(counts, expected);
}

#[test]
fn an_uncovered_crate_fails() {
    for section in [Section::Rs, Section::C, Section::Js] {
        let mut more = crates();
        more.insert("rattle/new".into(), section);
        refuses(LISTS, &more, "rattle/new has");
        // Nor can it be put with the ports.
        let text = LISTS.replace("\"rattle/qmux\"", "\"rattle/qmux\", \"rattle/new\"");
        refuses(&text, &more, "takes no new entry");
    }
}

#[test]
fn an_entry_that_nothing_needs_fails() {
    for path in ["qmux", "jni", "rs", "c", "js"] {
        let path = format!("rattle/{path}");
        let mut fewer = crates();
        fewer.remove(&path);
        refuses(LISTS, &fewer, &format!("{path} has no [rs], [c] or [js]"));
    }
}

#[test]
fn an_entry_has_to_check_what_the_crate_has() {
    let twice = LISTS.replace(
        "\"rattle/jni\"",
        "\"rattle/rs\" = \"no rule\"\n\"rattle/jni\"",
    );
    refuses(&twice, &crates(), "is in a table and excluded");
    let without = LISTS.replace("\"no rule\"", "\" \"");
    refuses(&without, &crates(), "without a reason");
    refuses(
        &LISTS.replace("c = true", ""),
        &crates(),
        "rattle/c: `c = true`",
    );
    let other = LISTS.replace("[\"rattle/rs\"]", "[\"rattle/rs\"]\nc = true");
    refuses(&other, &crates(), "rattle/rs: `c = true`");
    refuses(
        &LISTS.replace("web = true", ""),
        &crates(),
        "rattle/js: a [js]",
    );
}

#[test]
fn a_manifest_has_one_section() {
    assert_eq!(section("a", "deps = []"), Ok(None));
    assert_eq!(section("a", "[js]\n[js.exports]"), Ok(Some(Section::Js)));
    let two = section("a", "[rs]\nexports = []\n[c.exports]").unwrap_err();
    assert!(two.contains("only checks one"), "{two}");
    // A misspelled section isn't a crate without exports.
    let unknown = section("a", "[cc.exports]").unwrap_err();
    assert!(unknown.contains("unknown field `cc`"), "{unknown}");
    assert!(section("a", "[rs").is_err());
}

#[test]
fn an_exclusion_needs_its_reason() {
    let stale = |walked| {
        stale(
            "rattle/jni",
            mir2llvm::NativeTarget::LinuxX64.into(),
            "no rule",
            walked,
        )
    };
    assert_eq!(stale(Err("line 5: no rule for it".into())), None);
    assert!(stale(Ok(())).unwrap().contains("cover it"));
    assert!(
        stale(Err("no package".into()))
            .unwrap()
            .contains("no package")
    );
}

/// The real list is no longer than it was, and all of `rattle` is in the file.
#[test]
fn the_repository_is_complete() {
    let root = Path::new("..");
    let text = std::fs::read_to_string("coverage.toml").unwrap();
    let mut crates = BTreeMap::new();
    scan(root, "rattle", &mut crates).unwrap();
    assert!(crates.contains_key("rattle/native_relay/shard"));
    let (wrong, _, counts) = compare(&text, &crates).unwrap();
    assert_eq!(wrong, Vec::<String>::new());
    // A port that left the file has to leave the code too, or it could come back.
    assert_eq!(counts.shadow, FROZEN.len());
    // Without its table, any covered crate is one that nothing validates.
    let without = text.replace("[\"rattle/kept_c\"]", "[\"mir2llvm/tests/kept_c.mir\"]");
    refuses(&without, &crates, "rattle/kept_c has C exports");
}
