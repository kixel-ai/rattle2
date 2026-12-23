use super::*;
use crate::strip::test::Folder;

/// What Rattle prints about `before.rt`.
#[test]
fn parameters_get_the_bounds_that_rattle_asks_for() {
    let folder = Folder::new("bounds", &[("fix/src/lib.rt", include_str!("before.rt"))]);
    let outcome = run(&folder.path().join("fix"), &[], include_str!("log.txt")).unwrap();
    assert_eq!(folder.all("fix/src")[0].1, include_str!("after.rt"));
    let left: Vec<_> = outcome
        .left
        .iter()
        .map(|it| it.rsplit_once("lib.rt:").unwrap().1)
        .collect();
    let [assignment, unclear] = left.as_slice() else {
        panic!("{left:?}")
    };
    assert_eq!(
        *assignment,
        "12: this assignment would lose a value that can't be dropped: it may be about any of T, U"
    );
    assert!(
        unclear.starts_with("26: ") && unclear.ends_with("it may be about any of A, B"),
        "{unclear}"
    );
}

/// What Rattle prints about `origins/`.
#[test]
fn a_value_gets_its_bound_where_it_comes_from() {
    let folder = Folder::new(
        "origins",
        &[
            ("fix/src/lib.rt", include_str!("origins/lib_before.rt")),
            ("fix/src/other.rt", include_str!("origins/other_before.rt")),
        ],
    );
    let log = include_str!("origins/log.txt");
    let outcome = run(&folder.path().join("fix/src"), &[], log).unwrap();
    let expected = [
        ("lib.rt", include_str!("origins/lib_after.rt")),
        ("other.rt", include_str!("origins/other_after.rt")),
    ];
    assert_eq!(
        folder.all("fix/src"),
        expected.map(|(path, text)| (path.to_owned(), text.to_owned()))
    );
    let left = outcome.left.iter();
    let left: Vec<_> = left.map(|it| it.rsplit_once(": ").unwrap().1).collect();
    assert_eq!(
        left,
        [
            "it may be about any `impl IntoIterator` there",
            "it has more than one function `same`"
        ]
    );
}

#[test]
fn a_dependency_with_the_same_file_stays() {
    let text = "pub fn passed<T>(t: T) {\n    taken(t)\n}\n";
    let folder = Folder::new("dependency", &[("own/src/lib.rt", text)]);
    let log = |name: &str| {
        format!("error: `T` doesn't implement `Drop`\n --> /crates/{name}/src/lib.rt:2:5\n")
    };
    let own = folder.path().join("own");
    assert_eq!(run(&own, &[], &log("dep")).unwrap(), Outcome::default());
    assert_eq!(run(&own, &[], &log("own")).unwrap().changes, 1);
}

/// Each round adds one of two bounds that belong at the same place.
#[test]
fn two_bounds_at_one_place_take_two_rounds() {
    let text = "pub fn f<I: IntoIterator, J: IntoIterator>(i: I, j: J) {}\n";
    let folder = Folder::new("rounds", &[("own/src/lib.rt", text)]);
    let problem = |name: &str| {
        format!(
            "error: `{name}::IntoIter` doesn't implement `Drop`\n --> /crates/own/src/lib.rt:1:56\n"
        )
    };
    let own = folder.path().join("own");
    run(&own, &[], &(problem("I") + &problem("J"))).unwrap();
    run(&own, &[], &problem("J")).unwrap();
    let expected = text.replace("{}", "where I::IntoIter: Drop, J::IntoIter: Drop {}");
    assert_eq!(folder.all("own/src")[0].1, expected);
}

fn lost_in(line: usize, column: usize) -> String {
    format!(
        "error: a value that can't be dropped is lost here\n --> /crates/own/src/lib.rt:{line}:{column}\nnote: the value is at /crates/own/src/lib.rt:{line}:1\n"
    )
}

/// The reader of the log is a loop, so a bound that is there can't be added again.
#[test]
fn a_loop_over_two_iterators_gets_both_bounds_once() {
    let text =
        "pub fn f<J: Iterator>(a: impl IntoIterator, b: J) { for _ in a.into_iter().zip(b) {} }\n";
    let folder = Folder::new("zip", &[("own/src/lib.rt", text)]);
    let own = folder.path().join("own");
    let mut changes = Vec::new();
    for _ in 0..3 {
        let text = &folder.all("own/src")[0].1;
        let end = text.find("{}").unwrap() + 2;
        changes.push(run(&own, &[], &lost_in(1, end)).unwrap().changes);
    }
    assert_eq!(changes, [1, 1, 0]);
    let expected = text
        .replace("J: Iterator", "J: Iterator + Drop")
        .replace("impl IntoIterator", "impl IntoIterator<IntoIter: Drop>");
    assert_eq!(folder.all("own/src")[0].1, expected);
}

/// Rattle gives its place after its comments.
#[test]
fn a_function_may_have_comments_and_attributes() {
    let text = "/// Sums.\n// Why.\n#[inline]\npub fn f<I: IntoIterator>(all: I) {\n    for _ in all {}\n}\n";
    let folder = Folder::new("comments", &[("own/src/lib.rt", text)]);
    let log = lost_in(3, 1).replacen(":3:1", ":5:19", 1);
    run(&folder.path().join("own"), &[], &log).unwrap();
    let expected = text.replace("(all: I)", "(all: I) where I::IntoIter: Drop");
    assert_eq!(folder.all("own/src")[0].1, expected);
}

/// Rattle's name for what a function returns doesn't say whose function it is.
#[test]
fn a_name_that_a_dependency_has_too_is_left() {
    let own =
        "pub fn ones() -> impl Iterator<Item = u8> { a() }\npub fn f() { taken(dep::ones()) }\n";
    let dep = "pub fn ones() -> impl Iterator<Item = u8>\n    ensures { true }\n{ a() }\n";
    let folder = Folder::new("names", &[("own/src/lib.rt", own), ("dep/src/lib.rt", dep)]);
    let log = "error: `{the impl Trait of ones}` doesn't implement `Drop`\n --> /crates/own/src/lib.rt:2:14\n";
    let path = folder.path().join("dep");
    let outcome = run(&folder.path().join("own"), &[path.to_str().unwrap()], log).unwrap();
    assert_eq!(outcome.changes, 0);
    assert!(outcome.left[0].ends_with("a crate that it uses has a function `ones` too"));
}
