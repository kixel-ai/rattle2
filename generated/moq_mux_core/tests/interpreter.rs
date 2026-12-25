//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq-mux, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_mux_core/mir/cases.txt");

macro_rules! agree {
    ($($name:ident)*) => {
        $(
            #[test]
            fn $name() {
                record::each_set(moq_mux_core::allow_avx2, || {
                    record::replay(CASES, stringify!($name), moq_mux_core::$name);
                });
            }
        )*

        #[test]
        fn no_other_function_has_cases() {
            record::has_only(CASES, &[$(stringify!($name)),*]);
        }
    };
}

agree! { annexb_cases av1_cases fmp4_cases times_cases }
