//! How types are laid out and named, where no crate of ours shows it.

use rattle_ir::layout::{Abi, Width};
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
fn eight_byte_tags_and_scalars_can_be_four_aligned() {
    let mir = format!(
        "
        type c::Auto {{ variant(u64) variant(f64) }}
        type c::Fixed {{ variant(u8) variant(u32) tag u64 }}
        type c::Large {{ variant(u8) variant(u32) discriminants [1, 4294967296] }}
        type c::Fields {{ variant(u8, u64, f64, i64, u128, i128) }} {NOTHING}"
    );
    let program = program(&mir);
    let mut types = Types::new(&program);
    let mut layout = |name: &str, abi| {
        let id = types.intern(Type::Named(format!("c::{name}"), Vec::new()));
        types.layout(id, abi).unwrap()
    };
    for (abi, align, size) in [
        (Abi::Narrow4, 4, 12),
        (Abi::Narrow8, 8, 16),
        (Abi::Wide, 8, 16),
    ] {
        let auto = layout("Auto", abi);
        assert_eq!((auto.tag, auto.align, auto.size), ((0, align), align, size));
        for name in ["Fixed", "Large"] {
            let tagged = layout(name, abi);
            assert_eq!(
                (tagged.tag, tagged.align, tagged.size),
                ((0, 8), align, size)
            );
            assert_eq!(tagged.offsets, [[8], [8]]);
        }
        let fields = layout("Fields", abi);
        assert_eq!(fields.align, 16);
        assert_eq!(fields.offsets[0], [0, align, align + 8, align + 16, 32, 48]);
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
        ("foo-usize", "foo-usize"),
        ("foo::usize_of::isizes", "foo::usize_of::isizes"),
        ("c::impl-Step-for-usize", "c::impl-Step-for-u64"),
        ("usize::é::isize", "usize::é::isize"),
        ("<isize>", "<isize>"),
    ] {
        for make in [Type::Named, Type::Witness] {
            let id = types.intern(make(path.into(), Vec::new()));
            let same = types.in_rattle(id);
            assert_eq!(*types.get(same), make(expected.into(), Vec::new()));
        }
    }
}

#[test]
fn refuses_invalid_layout_repr_and_discriminants() {
    for (mir, message) in [
        (
            "type c::Z { variant() align 9223372036854775808 } fn c::f() -> u32 { return 0:u32 }",
            "alignment",
        ),
        (
            "type c::Tag { variant() variant() discriminants [0, 256] tag u8 } fn c::f() -> u32 { return 0:u32 }",
            "discriminant",
        ),
        (
            "type c::Zero { variant() valid 0 0 } fn c::f() -> u32 { return 0:u32 }",
            "repr.valid",
        ),
        (
            "type c::Three { variant(u8, u8, u8) valid 0 1 } fn c::f() -> u32 { return 0:u32 }",
            "repr.valid",
        ),
        (
            "type c::Wide { variant(u8) align 16 valid 0 1 } fn c::f() -> u32 { return 0:u32 }",
            "repr.valid",
        ),
    ] {
        let program = program(mir);
        let mut types = Types::new(&program);
        let id = types.intern(Type::Named(
            mir.split_whitespace().nth(1).unwrap().into(),
            Vec::new(),
        ));
        let error = types.layout(id, Width::Bits64).expect_err("invalid layout");
        assert!(error.contains(message), "{error}");
    }
}
