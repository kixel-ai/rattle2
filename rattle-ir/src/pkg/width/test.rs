use crate::interface::Interface;
use crate::layout::Abi;

#[test]
fn layout_queries_depend_on_the_property_and_the_target() {
    for (ty, definition, size, align) in [
        ("u64", "", [false, false], [true, false]),
        ("i64", "", [false, false], [true, false]),
        ("f64", "", [false, false], [true, false]),
        (
            "c::SliceRef",
            "type c::SliceRef { variant(u32, u32, u32) }",
            [false, false],
            [false, false],
        ),
        (
            "c::Owner",
            "type c::Owner { variant(non_null) }",
            [true, true],
            [true, true],
        ),
        (
            "c::Word",
            "type c::Word { variant(usize) }",
            [true, true],
            [true, true],
        ),
        (
            "c::Alias",
            "type c::Alias { variant(isize) }",
            [true, true],
            [true, true],
        ),
    ] {
        for (query, expected) in [
            ("size_of", size),
            ("align_of", align),
            ("size_of_val", size),
            ("align_of_val", align),
        ] {
            let arg = if query.ends_with("_val") { "_0" } else { "" };
            let mir = format!(
                "fn c::f<t0>(_0: non_null) -> usize {{ term t1 = {ty} let _1: usize _1 = call core::mem::{query}<t1>({arg}) return _1 }} {definition}"
            );
            let mut interface = Interface::default();
            let program = crate::parse::parse(&mir).unwrap();
            super::record(&program, &mut interface.needs_64bit);
            assert_eq!(
                [Abi::Narrow4, Abi::Narrow8].map(|abi| interface.width_error(abi).is_some()),
                expected,
                "{mir}"
            );
            assert!(interface.width_error(Abi::Wide).is_none());
        }
    }
}

#[test]
fn an_unresolved_argument_is_never_assumed_invariant() {
    let mut program = crate::parse::parse(
        "fn c::f<t0>() -> usize { let _0: usize _0 = call core::mem::size_of<t0>() return _0 }",
    )
    .unwrap();
    for parameters in [1, usize::MAX] {
        program
            .functions
            .get_mut("c::f")
            .unwrap()
            .generics
            .parameters = parameters;
        let mut interface = Interface::default();
        super::record(&program, &mut interface.needs_64bit);
        assert!(interface.width_error(Abi::Narrow8).is_some());
    }
}
