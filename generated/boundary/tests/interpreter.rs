//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &str, function: fn(&[u8]) -> u64) {
    // Miri would take hours for the long ones.
    agrees_on(answers, function, |_, case| {
        !cfg!(miri) || case.len() <= 2 * 12
    });
}

/// On the cases that this picks by their place and text.
#[track_caller]
fn agrees_on(answers: &str, function: fn(&[u8]) -> u64, is_run: fn(usize, &str) -> bool) {
    let cases = include_str!("../../../rattle/boundary/mir/cases.txt");
    assert_eq!(cases.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        if !is_run(index, case) {
            continue;
        }
        let bytes: Box<[u8]> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{case}");
    }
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

/// Each case does every operation on vectors of every type, which takes Miri 6 seconds. These seven of the 39 that it could
/// run reach all the code that those do, with registers and without, by `rustc -Cinstrument-coverage`.
#[test]
fn vectors() {
    let answers = include_str!("../../../rattle/boundary/mir/vectors.txt");
    agrees_on(answers, boundary::vectors, |index, _| {
        !cfg!(miri) || [0, 2, 3, 9, 11, 16, 159].contains(&index)
    });
}
