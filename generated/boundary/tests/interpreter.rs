//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

/// On each case, in a block of its own so that a sanitizer sees a read past the end.
#[track_caller]
fn agrees(answers: &str, function: fn(&[u8]) -> u64) {
    agrees_in_part(answers, function, 0, 1);
}

/// On every `parts`-th case that runs here, from this one.
#[track_caller]
fn agrees_in_part(answers: &str, function: fn(&[u8]) -> u64, part: usize, parts: usize) {
    let cases = include_str!("../../../rattle/boundary/mir/cases.txt");
    assert_eq!(cases.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    let both = cases.lines().zip(answers.lines());
    // Miri would take hours for the long ones.
    let run = both.filter(|(case, _)| !cfg!(miri) || case.len() <= 2 * 12);
    for (case, answer) in run.skip(part).step_by(parts) {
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

macro_rules! vectors_agree {
    ($($part:ident)*) => {
        const PARTS: &[&str] = &[$(stringify!($part)),*];
        $(
            #[test]
            fn $part() {
                let answers = include_str!("../../../rattle/boundary/mir/vectors.txt");
                let part = PARTS.iter().position(|it| *it == stringify!($part)).expect("a part");
                agrees_in_part(answers, boundary::vectors, part, PARTS.len());
            }
        )*
    };
}

/// Each case has every operation on every vector, which takes Miri long, so nextest runs these at once.
mod vectors {
    use super::agrees_in_part;

    vectors_agree! { a b c d e f g h }
}
