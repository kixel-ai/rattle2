use super::*;
use crate::strip::test::Folder;

/// What Rattle prints about `before.rt`.
#[test]
fn parameters_get_the_bounds_that_rattle_asks_for() {
    let folder = Folder::new("bounds", &[("src/lib.rt", include_str!("before.rt"))]);
    let outcome = run(folder.path(), include_str!("log.txt")).unwrap();
    assert_eq!(folder.all("src")[0].1, include_str!("after.rt"));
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
