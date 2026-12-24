//! That a list which is no longer of the recorded cases is refused, and that Miri runs just those of the list.

use super::{List, hash, lines, made};

const CASES: &str = "00\nff\n0102\n";
const ANSWERS: &str = "1\n2\n3\n";
/// Of a second table.
const MORE: [&str; 2] = ["aa\nbbbb\n", "44\n5\n"];
/// As `choose.py` writes it.
const LIST: &str = "# A comment.\ncommand just miri-cases a b\nrecorded HASH\ncases 5\n0 aa 0 0\n2 bb 6 4\n4 cc 14 9\n";

/// What is wrong with this list for the files of `tables`, which is its message.
fn problem(list: &str, tables: &[[&'static str; 2]]) -> Option<String> {
    let starts = [[0, 0], [3, 2], [6, 4], [11, 6], [14, 9]].map(Vec::from);
    let count: usize = tables.iter().map(|it| it[0].lines().count()).sum();
    List::new(list)
        .check(
            &hash(tables.as_flattened()),
            starts.get(..count).unwrap_or(&starts),
        )
        .err()
}

#[test]
fn miri_runs_the_list_and_others_all() {
    let expected = [
        ["00", "1"],
        ["ff", "2"],
        ["0102", "3"],
        ["aa", "44"],
        ["bbbb", "5"],
    ];
    let is_run = |it: &usize| !cfg!(miri) || it.is_multiple_of(2);
    let tables = [[CASES, ANSWERS], MORE];
    let list = LIST.replace("HASH", &hash(tables.as_flattened()));
    let expected: Vec<_> = (0..5).filter(is_run).map(|it| expected[it]).collect();
    assert_eq!(lines(&list, &tables, |it| ("", it[0])), expected);

    let list = "command c\nrecorded cbf29ce484222325\ncases 5\n0 aa\n2 bb\n4 cc\n";
    let expected: Vec<_> = (0..5).filter(is_run).collect();
    assert_eq!(made(list, 0..5, |it| *it), expected);
}

#[test]
fn a_list_of_other_answers_is_stale() {
    let list = LIST.replace("HASH", &hash(&[CASES, ANSWERS, MORE[0], MORE[1]]));
    assert_eq!(problem(&list, &[[CASES, ANSWERS], MORE]), None);
    for tables in [
        &[[CASES, "1\n2\n4\n"], MORE][..],
        &[["00\nfe\n0102\n", ANSWERS], MORE],
        &[[CASES, ANSWERS]],
        // The same text, but another file has the end of it.
        &[["00\nff\n0102\n1\n", "2\n3\n"], MORE],
    ] {
        let problem = problem(&list, tables).expect("it is stale");
        assert!(problem.contains("changed"), "{problem}");
        assert!(problem.ends_with("run `just miri-cases a b`"), "{problem}");
    }
}

#[test]
fn an_edited_list_is_refused() {
    let tables = [[CASES, ANSWERS], MORE];
    let list = LIST.replace("HASH", &hash(tables.as_flattened()));
    let head = list.split("0 aa").next().expect("what is before the cases");
    // None, another start, one that isn't there, out of order, and twice.
    for wrong in [
        "",
        "2 bb 6 5\n",
        "2 bb 6\n",
        "5 cc 14 9\n",
        "2 bb 6 4\n0 aa 0 0\n",
        "0 aa 0 0\n0 aa 0 0\n",
    ] {
        let problem = problem(&format!("{head}{wrong}"), &tables);
        let is_seen = problem.is_some_and(|it| it.contains("as it was written"));
        assert!(is_seen, "{wrong:?}");
    }
}
