use super::*;

fn at(text: &str, part: &str) -> Range<usize> {
    let start = text.find(part).unwrap();
    start..start + part.len()
}

#[test]
fn an_edit_keeps_the_rest() {
    let text = "let a = 1; // one\nlet b = 2;\n";
    let edits = vec![
        Edit::replace(at(text, "2"), "3"),
        Edit::insert(0, "// new\n"),
    ];
    assert_eq!(
        apply(text, edits).unwrap(),
        "// new\nlet a = 1; // one\nlet b = 3;\n"
    );
}

#[test]
fn a_copy_has_the_edits_that_are_in_it() {
    let text = "f(g(x), y)";
    let copied = Edit {
        range: 0..text.len(),
        parts: vec![
            Part::Text("h(".into()),
            Part::Copy(at(text, "g(x)")),
            Part::Text(")".into()),
        ],
        is_tidy: false,
    };
    let edits = vec![
        copied,
        Edit::replace(at(text, "x"), "z"),
        Edit::replace(at(text, "y"), "w"),
    ];
    assert_eq!(apply(text, edits).unwrap(), "h(g(z))");
}

#[test]
fn deletions_that_overlap_are_one() {
    let edits = vec![
        Edit::delete(0..4),
        Edit::replace(1..2, "x"),
        Edit::delete(3..6),
    ];
    assert_eq!(apply("abcdefg", edits).unwrap(), "g");
}

#[test]
fn other_edits_that_overlap_are_an_error() {
    let edits = vec![Edit::replace(0..4, "x"), Edit::replace(3..6, "y")];
    assert_eq!(
        apply("abcdefg", edits),
        Err(Clash {
            first: 0..4,
            second: 3..6
        })
    );
}

#[test]
fn a_gap_is_closed() {
    let text = "mod a {\n    x;\n\n    y;\n\n    z;\n}\n";
    let line = |part| {
        let Range { start, end } = at(text, part);
        Edit::delete(start - 4..end + 1).tidy()
    };
    assert_eq!(
        apply(text, vec![line("x;")]).unwrap(),
        "mod a {\n    y;\n\n    z;\n}\n"
    );
    assert_eq!(
        apply(text, vec![line("y;")]).unwrap(),
        "mod a {\n    x;\n\n    z;\n}\n"
    );
    assert_eq!(
        apply(text, vec![line("z;")]).unwrap(),
        "mod a {\n    x;\n\n    y;\n}\n"
    );
    assert_eq!(
        apply(text, vec![line("y;"), line("z;")]).unwrap(),
        "mod a {\n    x;\n}\n"
    );
}
