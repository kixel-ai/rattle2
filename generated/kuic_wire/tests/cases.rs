//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and with those of moq's
//! own `kuic`, which `just record kuic_wire` wrote.

const CASES: &str = include_str!("../../../rattle/kuic_wire/mir/cases.txt");
const RECORDED: &str = include_str!("../../../rattle/kuic_wire/moq.txt");

/// In a block of its own, so that a sanitizer sees a read past the end.
fn bytes(case: &str) -> Box<[u8]> {
    (0..case.len() / 2)
        .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

#[track_caller]
fn agrees(function: fn(&[u8]) -> u64, answers: &str, column: usize) {
    assert!(CASES.lines().count() > 400);
    assert_eq!(CASES.lines().count(), answers.lines().count());
    assert_eq!(CASES.lines().count(), RECORDED.lines().count());
    let lines = CASES.lines().zip(answers.lines()).zip(RECORDED.lines());
    for (index, ((case, answer), recorded)) in lines.enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 16 != 0 || case.len() > 2 * 60) {
            continue;
        }
        let columns: Vec<&str> = recorded.split(' ').collect();
        assert_eq!(columns[0], case, "`just mir kuic_wire` has to run again");
        let ours = function(&bytes(case)).to_string();
        assert_eq!(ours, answer, "Rattle's interpreter: {case}");
        assert_eq!(ours, columns[column], "kuic: {case}");
    }
}

macro_rules! agree {
    ($($name:ident $column:literal)*) => {$(
        #[test]
        fn $name() {
            let answers = include_str!(concat!("../../../rattle/kuic_wire/mir/", stringify!($name), ".txt"));
            agrees(kuic_wire::$name, answers, $column);
        }
    )*};
}

agree! { frames_cases 1 writes_cases 2 packets_cases 3 parameters_cases 4 }

/// kuic has no function like it, so it is compared with Rattle's interpreter alone.
#[test]
fn leaf_cases() {
    let answers = include_str!("../../../rattle/kuic_wire/mir/leaf_cases.txt");
    assert_eq!(CASES.lines().count(), answers.lines().count());
    for (index, (case, answer)) in CASES.lines().zip(answers.lines()).enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 16 != 0 || case.len() > 2 * 60) {
            continue;
        }
        assert_eq!(
            kuic_wire::leaf_cases(&bytes(case)).to_string(),
            answer,
            "{case}"
        );
    }
}
