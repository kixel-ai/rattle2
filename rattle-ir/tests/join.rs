//! What two programs that share crates are together, or why nothing is.

use rattle_ir::parse::parse;

const LEFT: &str = "
    fn a::same(_0: u32) -> u32 { return _0 }
    fn a::left(_0: u32) -> u32 { return _0 }
    fn a::vector(_0: u32) -> u32 { _0 = an unknown statement return _0 }
    fn \"global::extern-allocate\"(_0: usize) -> usize { _0 = call left_1::allocate(_0) return _0 }
    type A::Both { variant(u8) }
    static A::ONE: u32 { initial 1:u32 }";

/// What `LEFT` and this have together, or why there is no such program.
fn joined(right: &str) -> Result<Vec<String>, String> {
    let mut left = parse(LEFT).expect("a program");
    left.join(parse(right).expect("a program"))?;
    let functions = left.functions.into_keys();
    Ok(functions.chain(left.definitions.into_keys()).collect())
}

#[test]
fn has_the_items_of_both() {
    let right = "
        fn a::same(_0: u32) -> u32 { return _0 }
        fn b::right(_0: u32) -> u32 { return _0 }
        type A::Both { variant(u8) }
        type B::Right { variant(u8) }
        static A::ONE: u32 { initial 1:u32 }";
    let all = [
        "a::left",
        "a::same",
        "a::vector",
        "b::right",
        "global::extern-allocate",
        "A::Both",
        "B::Right",
    ];
    assert_eq!(joined(right), Ok(all.map(str::to_string).to_vec()));
}

#[test]
fn refuses_an_item_that_differs() {
    for (right, name) in [
        (
            "fn a::same(_0: u32) -> u32 { _0 = 1:u32 return _0 }",
            "a::same",
        ),
        ("fn a::same(_0: u64) -> u64 { return _0 }", "a::same"),
        // One that has a translation in just one of them.
        ("fn a::vector(_0: u32) -> u32 { return _0 }", "a::vector"),
        ("type A::Both { variant(u16) }", "A::Both"),
        ("static A::ONE: u32 { initial 2:u32 }", "A::ONE"),
    ] {
        let error = format!("{name} isn't the same in both programs");
        assert_eq!(joined(right), Err(error), "{right}");
    }
}

/// Each program calls its own crate for memory, and neither can tell what it says of a body that it can't read.
#[test]
fn takes_the_first_of_two_that_nothing_tells_apart() {
    for right in [
        "fn \"global::extern-allocate\"(_0: usize) -> usize { _0 = call right_2::allocate(_0) return _0 }",
        "\n\n fn a::vector(_0: u32) -> u32 { _0 = an unknown statement return _0 }",
    ] {
        assert_eq!(joined(right).map(|it| it.len()), Ok(5), "{right}");
    }
}

/// Which public items two interfaces have together, or why they aren't of one program.
fn joined_interfaces(right: &str) -> Result<(usize, usize, usize), String> {
    let left = "crate a\npublic_fn a::f {\nresult \"u32\"\n}\npublic_type a::T {\nsend\n}\npublic_impl a \"From<u8>\" for \"T\"\n";
    let read = |text: &str| rattle_fixtures::interface("a", text).expect("an interface");
    let mut left = read(left);
    left.join(read(right))?;
    Ok((left.functions.len(), left.types.len(), left.impls.len()))
}

#[test]
fn public_items_join_as_the_program_does() {
    let same = "public_fn a::f {\nresult \"u32\"\n}\npublic_type a::T {\nsend\n}\npublic_impl a \"From<u8>\" for \"T\"\n";
    assert_eq!(joined_interfaces(same), Ok((1, 1, 1)));
    let more = "public_fn b::f {\n}\npublic_type b::T {\n}\npublic_impl b \"From<u8>\" for \"T\"\n";
    assert_eq!(joined_interfaces(more), Ok((2, 2, 2)));
    for (right, name) in [
        ("public_fn a::f {\nresult \"u8\"\n}\n", "a::f"),
        ("public_type a::T {\nsync\n}\n", "a::T"),
        ("crate a \"x86_64\"\n", "a"),
    ] {
        let error = format!("{name} isn't the same in both programs");
        assert_eq!(joined_interfaces(right), Err(error), "{right}");
    }
}
