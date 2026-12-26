//! How types are laid out and named, where no crate of ours shows it.

use rattle_ir::layout::Width;
use rattle_ir::parse::parse;
use rattle_ir::syntax::{Int, Program};
use rattle_ir::types::{Type, Types};

fn program(mir: &str) -> Program {
    parse(mir).unwrap_or_else(|error| panic!("{mir}: {error}"))
}

const NOTHING: &str = "fn c::f() -> u32 { return 0:u32 }";

#[test]
fn a_vector_that_is_no_power_of_two_or_too_large() {
    let program = program(NOTHING);
    let mut types = Types::new(&program);
    let lane = types.intern(Type::Int(Int::U64));
    for count in [0, 3, 1 << 61, 1 << 63] {
        let id = types.intern(Type::Simd(lane, count));
        for width in [Width::Bits32, Width::Bits64] {
            let error = types.layout(id, width).expect_err("no such vector");
            assert!(error.contains("no layout for the vector"), "{error}");
        }
    }
    let id = types.intern(Type::Simd(lane, 4));
    let layout = types.layout(id, Width::Bits64).expect("a vector");
    assert_eq!((layout.size, layout.align), (32, 32));
}

/// The tag fills the room before a field of up to 16 bytes, but has no more than 8 itself, on each target of ours.
#[test]
fn a_tag_as_wide_as_the_room_before_a_field() {
    for (field, tag, size) in [("u8", 1, 2), ("u32", 4, 8), ("u64", 8, 16), ("u128", 8, 32)] {
        let mir = format!("type c::T {{ variant({field}) variant({field}) }} {NOTHING}");
        let program = program(&mir);
        let mut types = Types::new(&program);
        let id = types.intern(Type::Named("c::T".into(), Vec::new()));
        for width in [Width::Bits32, Width::Bits64] {
            let layout = types.layout(id, width).expect("a layout");
            assert_eq!((layout.tag, layout.size), ((0, tag), size), "{field}");
        }
    }
}

#[test]
fn refuses_a_tag_of_16_bytes() {
    for (tag, variants, discriminants) in [
        ("u128", "variant()", "[5]"),
        ("i128", "variant()", "[-5]"),
        ("u128", "variant() variant()", "[5, 9]"),
    ] {
        let mir = format!(
            "type test::Tag128 {{ {variants} discriminants {discriminants} tag {tag} }} {NOTHING}"
        );
        let program = program(&mir);
        let mut types = Types::new(&program);
        let id = types.intern(Type::Named("test::Tag128".into(), Vec::new()));
        let error = types
            .layout(id, Width::Bits64)
            .expect_err("16-byte enum tags are unsupported");
        assert_eq!(error, "the type test::Tag128 has a tag of 16 bytes");
    }
}

#[test]
fn only_a_whole_word_is_another_in_rattle() {
    let program = program(NOTHING);
    let mut types = Types::new(&program);
    for (path, expected) in [
        ("foo::disize", "foo::disize"),
        ("foo::usize_of::isizes", "foo::usize_of::isizes"),
        ("c::impl-Step-for-usize", "c::impl-Step-for-u64"),
        ("usize::é::isize", "u64::é::i64"),
        ("<isize>", "<i64>"),
    ] {
        for make in [Type::Named, Type::Witness] {
            let id = types.intern(make(path.into(), Vec::new()));
            let same = types.in_rattle(id);
            assert_eq!(*types.get(same), make(expected.into(), Vec::new()));
        }
    }
}
