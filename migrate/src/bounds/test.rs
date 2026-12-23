use super::*;
use crate::strip::test::Folder;

/// What Rattle prints about `before.rt`.
#[test]
fn parameters_get_the_bounds_that_rattle_asks_for() {
    let folder = Folder::new("bounds", &[("fix/src/lib.rt", include_str!("before.rt"))]);
    let outcome = run(&folder.path().join("fix"), include_str!("log.txt")).unwrap();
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
    let outcome = run(&folder.path().join("fix/src"), log).unwrap();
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
            "2 functions with the name `same` return an `impl Trait`"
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
    assert_eq!(run(&own, &log("dep")).unwrap(), Outcome::default());
    assert_eq!(run(&own, &log("own")).unwrap().changes, 1);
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
    run(&own, &(problem("I") + &problem("J"))).unwrap();
    run(&own, &problem("J")).unwrap();
    let expected = text.replace("{}", "where I::IntoIter: Drop, J::IntoIter: Drop {}");
    assert_eq!(folder.all("own/src")[0].1, expected);
}
