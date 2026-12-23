use super::*;

/// The names in each view, as the file has them.
fn seen(text: &str) -> Vec<(Place, String)> {
    let source = Source::parse(text).unwrap();
    let mut all = Vec::new();
    for view in &source.views[1..] {
        let is_name =
            |it: &SyntaxNode| matches!(it.kind(), SyntaxKind::PATH_EXPR | SyntaxKind::PATH_TYPE);
        for node in view.nodes().filter(is_name) {
            all.push((view.place, text[view.range_of(&node).unwrap()].to_owned()));
        }
    }
    all
}

fn names(place: Place, text: &str) -> String {
    let all: Vec<String> = seen(text)
        .into_iter()
        .filter(|it| it.0 == place)
        .map(|it| it.1)
        .collect();
    all.join(" ")
}

#[test]
fn arguments_are_expressions() {
    assert_eq!(
        names(Place::Call, "fn f() { assert!(a == b.c(), \"{}\", d); }"),
        "a b d"
    );
    assert_eq!(names(Place::Call, "fn f() { vec![x; n] }"), "x n");
    assert_eq!(names(Place::Call, "fn f() { outer!(inner!(x)) }"), "x");
    assert_eq!(
        names(Place::Call, "fn f() { matches!(x, Some(y) if y > z) }"),
        "x y z"
    );
    assert_eq!(names(Place::Call, "fn f() { stringify!(x) }"), "");
}

#[test]
fn a_call_may_hold_items() {
    assert_eq!(
        names(Place::Call, "thread_local! { static A: T = const { B }; }"),
        "T B"
    );
}

#[test]
fn a_text_with_its_own_syntax_is_read_in_parts() {
    let text = "facts! { // Doc.\n fresh: List<Id> = 28, |k| k == K::Literal; pub struct S: (16) { a, b: T = 0; } }";
    assert_eq!(
        names(Place::Call, text),
        "fresh List<Id> Id k K::Literal a b T"
    );
}

#[test]
fn rules_are_read_as_one_turn() {
    let text = "macro_rules! m {
        ($($name:ident: $ty:ty),* ; $v:vis $l:lifetime $b:block) => {
            $($v fn $name<$l>(x: &$l $ty) -> $crate::T { $name::go($($name),*); $b })*
        };
        ($a:expr) => { m!($a, b) };
    }";
    assert_eq!(
        names(Place::Rules, text),
        "$ty $crate::T $name::go $name $a b"
    );
}

#[test]
fn a_comment_at_the_end_hides_nothing() {
    assert_eq!(names(Place::Call, "fn f() { g!(\n    a, // b\n) }"), "a");
}
