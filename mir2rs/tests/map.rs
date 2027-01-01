//! Which statement of MIR each line of the Rust is from.

use mir2rs::Map;
use rattle_ir::marks;
use rattle_ir::parse::parse;
use std::collections::BTreeMap;

/// `twin` is `add` with another name, and `generic` has an instance for each of two types.
const MIR: &str = "\
fn c::add(_0: u32, _1: u32) -> u32 {
    let _2: u32
    _2 = add.wrapping u32 _0, _1
    return _2
}

fn c::twin(_0: u32, _1: u32) -> u32 {
    let _2: u32
    _2 = add.wrapping u32 _0, _1
    return _2
}

fn c::generic<t0>(_0: u32) -> u32 {
    let _1: bool
    let _2: u32
    _1 = lt u32 _0, 7:u32
    cond _1 {
        _2 = 41:u32
    } else {
        _2 = 42:u32
    }
    return _2
}

fn c::entry(_0: u32) -> u32 {
    term t0 = u8
    term t1 = u16
    let _1: u32
    let _2: u32
    let _3: u32
    let _4: u32
    let _5: unit
    _5 = 0:unit
    _5 = call c::effect(_5)
    _5 = _5
    _1 = call c::add(_0, 5:u32)
    _2 = call c::twin(_1, 6:u32)
    _3 = call c::generic<t0>(_2)
    _4 = call c::generic<t1>(_3)
    return _4
}

fn c::effect(_0: unit) -> unit {
    let _1: unit
    _1 = intrinsic spin_loop()
    return _1
}
";

/// The Rust of that, and its map.
fn translated() -> (String, Map) {
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).expect("a file");
    };
    write("snek.toml", "[rs]\nexports = [\"c::entry\"]\n");
    let interface = "public_fn c::entry {\nparameter it \"u32\"\nresult \"u32\"\n}\n";
    let package = rattle_fixtures::package("c", interface, MIR).expect("a package");
    let files = mir2rs::files(
        &rattle_lower::library::Library::for_testing(
            folder.path(),
            rattle_ir::pkg::UnverifiedPackage::for_testing(package),
            None,
        )
        .expect("valid test library"),
        mir2rs::Goal::Speed,
    );
    let files = files.expect("it has a translation");
    let text = |name: &str| {
        let file = files.iter().find(|it| it.0 == name);
        file.unwrap_or_else(|| panic!("no {name}")).1.clone()
    };
    let map = Map::parse(&text(mir2rs::MAP)).expect("mir2rs wrote it");
    (text("mir.rs"), map)
}

/// Whose statements the one line with this text is from.
fn at<'a>(rust: &str, map: &'a Map, text: &str) -> Vec<(&'a str, Option<usize>)> {
    let mut lines = rust.lines().enumerate().filter(|it| it.1.contains(text));
    let (index, _) = lines
        .next()
        .unwrap_or_else(|| panic!("no {text} in {rust}"));
    assert_eq!(lines.next(), None, "{text} is there twice");
    map.at(index + 1)
}

#[test]
fn a_line_is_from_the_statement_that_it_was_made_of() {
    let (rust, map) = translated();
    // Its statements are the comparison, the `cond`, one in each arm, and the `return`.
    let generic = |number| vec![("c::generic", Some(number))];
    assert_eq!(at(&rust, &map, "< 7"), generic(0));
    assert_eq!(at(&rust, &map, "if _1"), generic(1));
    assert_eq!(at(&rust, &map, "41"), generic(2));
    assert_eq!(at(&rust, &map, "42"), generic(3));
    // The head of a function is of no statement.
    assert_eq!(at(&rust, &map, "_entry("), [("c::entry", None)], "{rust}");
    assert_eq!(map.at(0), []);
    assert_eq!(map.at(rust.lines().count() + 1), []);
}

#[test]
fn compact_bodies_keep_effects_and_original_statement_numbers() {
    let (rust, map) = translated();
    for line in rust
        .lines()
        .skip_while(|line| !line.starts_with("pub unsafe fn "))
    {
        assert!(
            !line.is_empty() && line == line.trim_start() && !line.starts_with("///"),
            "{line:?}"
        );
    }
    assert!(
        !rust.contains("_5") && !rust.contains("let mut _1: ();"),
        "{rust}"
    );
    assert_eq!(at(&rust, &map, "_effect(());"), [("c::entry", Some(1))]);
    assert_eq!(at(&rust, &map, "_add(_0,"), [("c::entry", Some(3))]);
    assert_eq!(at(&rust, &map, "spin_loop();"), [("c::effect", Some(0))]);
    assert_eq!(at(&rust, &map, "return ();"), [("c::effect", Some(1))]);
}

#[test]
fn a_line_of_two_functions_that_are_one_names_both() {
    let (rust, map) = translated();
    let both = at(&rust, &map, "wrapping_add");
    assert_eq!(both, [("c::add", Some(0)), ("c::twin", Some(0))]);
}

#[test]
fn a_map_keeps_what_it_says_as_text() {
    let (_, map) = translated();
    let again = Map::parse(&map.text()).expect("it wrote that");
    assert_eq!(again.text(), map.text());
    let refused = Map::parse("7 c::f\n0 1 x\n").expect_err("x is no statement");
    assert!(refused.contains("7 c::f"), "{refused}");
    assert!(Map::parse("7 c::f\n").is_err(), "no line of statements");
}

/// `c::generic` as the compiler of `rattle/lines` writes it, if its first statement is at 10, and its arms at 20 and 30.
fn marked() -> String {
    let mark = |at: u64| format!("_9 = {}:usize\n", (1 << 63) + at);
    let text = MIR.replace("    _1 = lt", &format!("    {}    _1 = lt", mark(10)));
    let text = text.replace(
        "        _2 = 41",
        &format!("        {}        _2 = 41", mark(20)),
    );
    text.replace(
        "        _2 = 42",
        &format!("        {}        _2 = 42", mark(30)),
    )
}

fn marks(marked: &str, proven: &str) -> BTreeMap<String, Vec<Option<u64>>> {
    let read = |mir| parse(mir).expect("it's MIR");
    marks::marks(read(marked), &read(proven))
}

#[test]
fn a_statement_has_the_mark_before_it() {
    let marks = marks(&marked(), MIR);
    // The `cond` is of the statement of its comparison, and so is what comes after the arms.
    let own = [10, 10, 20, 30, 10].map(|it| Some((1 << 63) + it));
    assert_eq!(marks["c::generic"], own);
    assert_eq!(marks["c::add"], [None, None]);
}

#[test]
fn a_function_with_another_text_has_no_marks() {
    let marks = marks(&marked().replace("41:u32", "40:u32"), MIR);
    let left: Vec<_> = marks.keys().collect();
    assert_eq!(left, ["c::add", "c::effect", "c::entry", "c::twin"]);
}

#[test]
fn a_programs_own_large_constant_is_no_mark() {
    let mir = MIR.replace("41:u32", "14695981039346656037:u64");
    let own = marks(&mir, &mir);
    assert_eq!(own["c::generic"].len(), 5);
    // One that could be a mark leaves its function without any.
    let mir = mir.replace("42:u32", "9223372036854775813:usize");
    let marks = marks(&mir, &mir);
    assert!(!marks.contains_key("c::generic") && marks.contains_key("c::add"));
}
