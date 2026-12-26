//! What the parser says of text with mistakes, and that it says all of it at once.

use rattle_ir::parse::{name, parse};
use rattle_ir::syntax::Program;

/// The first line of each error, without the lines for the item and the source.
fn places(error: &str) -> Vec<&str> {
    let own = |it: &&str| !it.starts_with("  ");
    error.lines().filter(own).collect()
}

#[track_caller]
fn refused(mir: &str, expected: &[&str]) -> String {
    let error = parse(mir).expect_err(mir);
    assert_eq!(places(&error), expected, "{mir}\n{error}");
    error
}

#[track_caller]
fn read(mir: &str) -> Program {
    parse(mir).unwrap_or_else(|it| panic!("{mir}\n{it}"))
}

#[test]
fn a_comment_goes_on_to_the_end_of_its_line() {
    let plain = read("fn \"c://f\"(_0: usize) -> usize {\n return _0 }\ntype c::T { variant(u8) }");
    let commented = read(
        "// fn c::g( \"has no end, and { neither\n\
         fn \"c://f\"(_0: usize) -> usize { // }\n\
         //\n\
         return _0//}\n\
         } // the end\n\
         type c::T { variant(u8) } //",
    );
    assert_eq!(commented.functions, plain.functions);
    assert_eq!(commented.definitions, plain.definitions);
    assert!(plain.functions.contains_key("c://f"));
    // Only two of them start one.
    refused(
        "fn c::f(/ _0: usize) -> usize { return _0 }",
        &["line 1:9: expected `_` and a number, not `/`"],
    );
    assert!(read("// nothing else").functions.is_empty());
}

#[test]
fn a_text_that_ends_early_has_a_place() {
    for (mir, expected) in [
        ("fn", "line 1:3: unexpected end of input, expected a name"),
        ("fn c::f", "line 1:8: unexpected end of input, expected `(`"),
        (
            "fn c::f(_0: usize",
            "line 1:18: unexpected end of input, expected `,`",
        ),
        (
            "fn c::f(_0:",
            "line 1:12: unexpected end of input, expected a type",
        ),
        (
            "fn c::f() -> usize {\n  return\n\n // no more\n",
            "line 4:12: unexpected end of input, expected a number",
        ),
        // A column counts characters, and not bytes.
        (
            "type \"é::T\" {",
            "line 1:14: unexpected end of input, expected `}`",
        ),
    ] {
        refused(mir, &[expected]);
    }
    let error = refused(
        "type c::T { }\nfn c::f(_0: usize",
        &["line 2:18: unexpected end of input, expected `,`"],
    );
    let whole = "line 2:18: unexpected end of input, expected `,`
  in fn c::f
  | fn c::f(_0: usize
  |                  ^";
    assert_eq!(error, whole);
    let error = name(" // none").expect_err("no name");
    assert!(
        error.starts_with("line 1:9: unexpected end of input"),
        "{error}"
    );
}

#[test]
fn an_error_shows_its_item_and_its_source() {
    let error = refused(
        "type c::T { }\n\timpl c::I {\n\ttrait c::J constant other\n}",
        &["line 3:22: `other` isn't a kind of constant"],
    );
    let whole = "line 3:22: `other` isn't a kind of constant
  in impl c::I
  | \ttrait c::J constant other
  | \t                    ^";
    assert_eq!(error, whole);
    // Of a long line only what is around the place.
    let long = format!(
        "fn c::f({}) -> usize {{ return _0 }}",
        "_0: usize, ".repeat(500) + "_1: u7"
    );
    let error = refused(&long, &["line 1:5513: no translation for `u7`"]);
    let shown: Vec<&str> = error.lines().skip(2).collect();
    let [source, mark] = shown[..] else {
        panic!("{error}");
    };
    assert!(source.len() < 130, "{error}");
    assert_eq!(&source[mark.len() - 1..][..2], "u7", "{error}");
}

/// Each kind of item, one with each kind of mistake, and good ones between them.
#[test]
fn all_items_with_a_mistake_are_in_one_error() {
    let error = refused(
        "fn c::good(_0: usize) -> usize { return _0 }
fn c::header(_0 usize) -> usize { return _0 }
fn c::signature(_0: u7) -> usize { cond _0 { return _0 } else { return _0 } }
type c::order { variant(u8, u8) order [0, 0] }
fn c::good(_0: usize) -> usize { return _0 }
nonsense c::x { fn }
static c::initial: u8 { initial other c::x }
thread_local c::local: { }
impl c::I { trait c::J part 1 }
missing c::none
fn c::body(_0: usize) -> usize { store _0 }
fn c::last(_0: usize) -> usize { return _0 }
type c::T { } }",
        &[
            "line 2:17: expected `:`, not `usize`",
            "line 3:21: no translation for `u7`",
            "line 4:44: the order doesn't have each field once",
            "line 5:4: this item is defined twice",
            "line 6:1: `nonsense` isn't an item",
            "line 7:33: `other` isn't a constant",
            "line 8:24: no translation for `{`",
            "line 9:29: expected `t` and a number, not `1`",
            "line 11:40: expected `*`, not `_0`",
            "line 13:15: `}` isn't an item",
        ],
    );
    for item in [
        "in fn c::header\n",
        "in fn c::signature\n",
        "in type c::order\n",
        "in fn c::good\n",
        "in static c::initial\n",
        "in thread_local c::local\n",
        "in impl c::I\n",
        "in fn c::body\n",
    ] {
        assert!(error.contains(item), "{item}{error}");
    }
}

#[test]
fn the_next_item_is_found_without_a_brace() {
    // The rest is inside of the first one, so only the start of a line says what is an item.
    refused(
        "type c::A { variant(u8)\nfn c::f(_0: u7) -> u8 { return _0 }\n\nfn c::g(_0: u8) -> u8 { return _0 }\n  type c::B { variant(u9) }",
        &[
            "line 2:1: expected `}`, not `fn`",
            "line 2:13: no translation for `u7`",
            "line 5:23: no translation for `u9`",
        ],
    );
    // These words can be names, too.
    refused(
        "fn fn(_0: u7) -> u8 { return _0 } type type { tag } fn static(_0: u8) -> u8 { return _0 }",
        &[
            "line 1:11: no translation for `u7`",
            "line 1:51: the tag isn't an integer",
        ],
    );
    refused(
        "fn \"c::f(_0: u8) -> u8 { return _0 }\nfn c::g(_0: u7) -> u8 { return _0 }",
        &[
            "line 1:4: a name has no end",
            "line 2:13: no translation for `u7`",
        ],
    );
}

/// Only what is in a body waits until something reaches it.
#[test]
fn a_refused_body_is_no_mistake_of_the_text() {
    let program = read("fn c::f(_0: u8) -> u8 {\n  let _1: u7\n  return _0\n}\ntype c::T { }");
    assert!(program.definitions.contains_key("c::T"));
    let error = program.functions["c::f"].body.clone().expect_err("no u7");
    let whole = "line 2:11: no translation for `u7`
  in fn c::f
  |   let _1: u7
  |           ^";
    assert_eq!(error, whole);
    // What one signature refused doesn't make the next body's mistake one that waits.
    refused(
        "fn c::f(_0: u7) -> u8 { return _0 }\nfn c::g(_0: u8) -> u8 { store _0 }",
        &[
            "line 1:13: no translation for `u7`",
            "line 2:31: expected `*`, not `_0`",
        ],
    );
}

/// It gives a program or an error, whatever a text lacks or has twice.
#[test]
fn no_text_is_too_damaged_to_read() {
    const TEXT: &str = include_str!("../../rattle-typed/src/instead.mir");
    read(TEXT);
    let text: String = TEXT.lines().take(60).collect::<Vec<_>>().join("\n");
    let ends = |it: &(usize, char)| !it.1.is_ascii_alphanumeric();
    let ends: Vec<usize> = text.char_indices().filter(ends).map(|it| it.0).collect();
    assert!(ends.len() > 300, "{}", ends.len());
    for (index, &at) in ends.iter().enumerate() {
        let (first, rest) = text.split_at(at);
        let after = &rest[rest.chars().next().map_or(0, char::len_utf8)..];
        let other = ["\"", "{", "}", "é", "0"][index % 5];
        for damaged in [
            first.to_owned(),
            rest.to_owned(),
            format!("{first}{after}"),
            format!("{first}{other}{after}"),
        ] {
            if let Err(error) = parse(&damaged) {
                let has_place = |it: &&str| it.starts_with("line ");
                assert!(places(&error).iter().all(has_place), "{error}");
            }
        }
    }
}
