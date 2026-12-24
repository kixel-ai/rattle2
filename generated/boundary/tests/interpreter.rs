//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/boundary/mir/cases.txt");

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &str, function: fn(&[u8]) -> u64) {
    // Miri would take hours for the long ones.
    agrees_on(answers, function, |case| {
        !cfg!(miri) || case.len() <= 2 * 12
    });
}

/// On the cases that this picks.
#[track_caller]
fn agrees_on(answers: &str, function: fn(&[u8]) -> u64, is_run: fn(&str) -> bool) {
    assert_eq!(CASES.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    record::each_set(boundary::allow_avx2, || {
        for (case, answer) in CASES.lines().zip(answers.lines()) {
            if !is_run(case) {
                continue;
            }
            let bytes: Box<[u8]> = (0..case.len() / 2)
                .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
                .collect();
            assert_eq!(function(&bytes).to_string(), answer, "{case}");
        }
    });
}

macro_rules! agree {
    ($($name:ident)*) => {$(
        #[test]
        fn $name() {
            let answers = include_str!(concat!("../../../rattle/boundary/mir/", stringify!($name), ".txt"));
            agrees(answers, boundary::$name);
        }
    )*};
}

// The interpreter runs `rattle/clock` for `remaining_cases`, and this runs `kio`.
agree! { count_cases crossing_cases deposit_cases digit_cases levels mask_cases operators owned_cases parcels_cases remaining_cases reverse_cases values_cases zoo }

/// These reach all the code of `vectors` that the 39 cases of up to 12 bytes do, with registers and without, by
/// `rustc -Cinstrument-coverage`.
const FEW: [&str; 7] = [
    "",
    "ff",
    "7f80",
    "0101010101",
    "0303030303",
    "fefefefefe",
    "3437b3e764",
];

/// Each case does every operation on vectors of every type, which takes Miri 6 seconds, so it runs only `FEW`. It doesn't
/// see the lanes that the other 32 make, which the other targets do.
#[test]
fn vectors() {
    let is_there = |few: &&str| CASES.lines().any(|case| case == *few);
    assert!(FEW.iter().all(is_there));
    let answers = include_str!("../../../rattle/boundary/mir/vectors.txt");
    agrees_on(answers, boundary::vectors, |case| {
        !cfg!(miri) || FEW.contains(&case)
    });
}
