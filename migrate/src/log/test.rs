use super::*;

#[test]
fn a_problem_has_its_place_and_goals() {
    let log = "\
    0.0 s  a.rti
error: no place
error: `f` has goals that its tactic doesn't prove
 --> /crates/a/src/b/c.rt:4:1
  |
4 | pub fn f(x: u64) -> u32 { x as u32 }
  | ^
    goal cast-result, line 4 : args.x < (2 ^ 32)
      -- a comment
error: it is in the library
 --> library/core/src/lib.rt:1:1
    goal other, line 9 : 1 < 2
error: lost
 --> /crates/a/src/lib.rt:7:3
note: the value is at /crates/a/src/lib.rt:6:2
error: lost
 --> /crates/a/src/lib.rt:7:3
note: the value is at /crates/a/src/lib.rt:6:2
error: in a dependency
 --> /crates/ab/src/lib.rt:7:3
error: the theorem step of a.theorem failed
";
    let place = |file: &str, line, column| Place {
        file: file.into(),
        line,
        column,
    };
    let expected = [
        Problem {
            message: "`f` has goals that its tactic doesn't prove".to_owned(),
            place: place("b/c.rt", 4, 1),
            value: None,
            goals: vec![("cast-result".to_owned(), 4, "args.x < (2 ^ 32)".to_owned())],
        },
        Problem {
            message: "lost".to_owned(),
            place: place("lib.rt", 7, 3),
            value: Some(place("lib.rt", 6, 2)),
            goals: Vec::new(),
        },
    ];
    assert_eq!(problems(log, "a"), expected);
}

#[test]
fn a_column_counts_characters() {
    let place = |line, column| Place {
        file: "lib.rt".into(),
        line,
        column,
    };
    assert_eq!(position("a\n≡ b\n", &place(2, 3)), Some(6));
    assert_eq!(position("a\n", &place(9, 1)), None);
    assert_eq!(position("a\n", &place(0, 1)), None);
}
