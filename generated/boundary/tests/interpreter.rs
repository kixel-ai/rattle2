//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/boundary/mir/cases.txt");

macro_rules! agree {
    ($($name:ident)*) => {
        $(
            #[test]
            fn $name() {
                record::each_set!(boundary, || {
                    record::replay(CASES, stringify!($name), boundary::$name);
                });
            }
        )*

        #[test]
        fn no_other_function_has_cases() {
            record::has_only(CASES, &[$(stringify!($name)),*]);
        }
    };
}

// The interpreter runs `rattle/clock` for `remaining_cases`, and this runs `kio`.
agree! { count_cases crossing_cases deposit_cases digit_cases direct_cases levels mask_cases operators owned_cases parcels_cases remaining_cases reverse_cases values_cases vectors zoo }
