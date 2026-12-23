use super::*;
use crate::edit::apply;

/// `text` without its first node of this kind that has `part`.
fn without(text: &str, kind: SyntaxKind, part: &str, keeps_comments: bool) -> String {
    let source = Source::parse(text).unwrap();
    let mut nodes = source.file().root.descendants();
    let node = nodes
        .find(|it| it.kind() == kind && it.text().to_string().contains(part))
        .unwrap();
    let ranges = removal(&source, source.file(), &node, keeps_comments);
    apply(
        text,
        ranges
            .into_iter()
            .map(|it| Edit::delete(it).tidy())
            .collect(),
    )
    .unwrap()
}

#[test]
fn an_item_goes_with_its_comments() {
    let text =
        "// Head.\n\nuse a;\n\n// One.\n/// Two.\n#[x] // why\nfn f() {} // after\n\nfn g() {}\n";
    assert_eq!(
        without(text, SyntaxKind::FN, "f()", false),
        "// Head.\n\nuse a;\n\nfn g() {}\n"
    );
    let kept = "// Head.\n\nuse a;\n\n// One.\n/// Two.\nfn g() {}\n";
    assert_eq!(
        without(text, SyntaxKind::FN, "f()", true).replace("\n\nfn g", "\nfn g"),
        kept
    );
}

#[test]
fn a_doc_comment_is_for_what_follows() {
    let text = "fn f() {} /// Of g.\nfn g() {}\n";
    assert_eq!(
        without(text, SyntaxKind::FN, "f()", false),
        "/// Of g.\nfn g() {}\n"
    );
    assert_eq!(without(text, SyntaxKind::FN, "g()", false), "fn f() {}\n");
}

#[test]
fn a_statement_goes_with_the_comments_above_it() {
    let text = "fn f() {\n    a(); // of a\n    // of b\n    // too\n    b();\n    c();\n}\n";
    let kept = "fn f() {\n    a(); // of a\n    c();\n}\n";
    assert_eq!(without(text, SyntaxKind::EXPR_STMT, "b()", false), kept);
}

#[test]
fn a_part_of_a_list_goes_with_its_comma() {
    let text = "fn f(a: A, b: B) { g(x, y); match z {\n    1 => 2, // one\n    3 => 4,\n} }\n";
    assert!(without(text, SyntaxKind::PARAM, "a:", false).starts_with("fn f(b: B) {"));
    assert!(without(text, SyntaxKind::PARAM, "b:", false).starts_with("fn f(a: A) {"));
    assert!(without(text, SyntaxKind::MATCH_ARM, "2", false).contains("match z {\n    3 => 4,\n}"));
    let text =
        "struct S {\n    a: A, // one\n    // Two.\n    b: B, // two\n    c: C, // three\n}\n";
    let kept = "struct S {\n    a: A, // one\n    c: C, // three\n}\n";
    assert_eq!(without(text, SyntaxKind::RECORD_FIELD, "b:", false), kept);
}

#[test]
fn a_notice_stays() {
    let text = "// Copyright 2020 X.\n// More.\nfn f() {}\nfn g() {}\n";
    assert_eq!(
        without(text, SyntaxKind::FN, "f()", false),
        "// Copyright 2020 X.\nfn g() {}\n"
    );
}
