//! Small programs, each with one thing that takes a fact away. A yes in place of any no here may be a deadlock.

use super::{Leaf, Walk};
use rattle_ir::parse;
use rattle_ir::types::Types;
use std::collections::BTreeMap;

const NO: Leaf = Leaf::NO;
const YES: Leaf = Leaf::YES;
/// It may wait, but runs nothing foreign.
const OWN: Leaf = Leaf {
    no_foreign_callback: true,
    no_block: false,
};

/// What `c::f` never does, with `more` as the rest of the program.
fn leaf(statement: &str, more: &str) -> Leaf {
    let mir = format!(
        "fn c::f(_0: u32, _1: non_null) -> u32 {{ term t0 = u32 let _2: u32 {statement} return _2 }}\n{more}"
    );
    let program = parse::parse(&mir).unwrap_or_else(|error| panic!("{mir}: {error}"));
    let stand_ins = BTreeMap::from([("clock".to_string(), "stand_ins::clock".to_string())]);
    Walk::new(&mut Types::new(&program), &stand_ins).leaf("c::f")
}

/// A function that `c::f` can call, with this in it.
fn other(path: &str, statement: &str) -> String {
    format!("fn {path}(_0: u32) -> u32 {{ let _1: u32 {statement} return _0 }}")
}

const CALL: &str = "_2 = call c::g(_0)";

#[test]
fn arithmetic() {
    assert_eq!(leaf("_2 = add.wrapping u32 _0, _0", ""), YES);
    assert_eq!(leaf(CALL, &other("c::g", "_1 = _0")), YES);
}

#[test]
fn a_loop() {
    assert_eq!(leaf("block { loop { exit 1 } }", ""), OWN);
    assert_eq!(leaf(CALL, &other("c::g", "block { loop { exit 1 } }")), OWN);
}

#[test]
fn a_call_of_itself() {
    // Nothing is known of the call that is still walked, which may be of another function between.
    assert_eq!(leaf("_2 = call c::f(_0, _1)", ""), NO);
    let between =
        "fn c::g(_0: u32) -> u32 { let _1: non_null let _2: u32 _2 = call c::f(_0, _1) return _2 }";
    assert_eq!(leaf(CALL, between), NO);
}

#[test]
fn a_futex() {
    assert_eq!(leaf("_2 = intrinsic wait(_1, 1:u32, 0:u64)", ""), OWN);
    assert_eq!(leaf("_2 = intrinsic wake(_1)", ""), OWN);
    assert_eq!(leaf("_2 = intrinsic system_call.report(_0, _0)", ""), OWN);
}

#[test]
fn a_function_pointer() {
    assert_eq!(leaf("_2 = call indirect _1(_0)", ""), NO);
}

#[test]
fn a_method() {
    let make = |witness: &str| {
        format!(
            r#"fn c::f(_0: u32) -> u32 {{ term t0 = u32 term t1 = {witness} let _1: u32 _1 = call method t1.c::Named.0(_0) return _1 }}
            impl "c::other" {{ trait c::Named method c::g }}
            {}"#,
            other("c::g", "_1 = _0")
        )
    };
    let walk = |mir: &str| {
        let program = parse::parse(mir).unwrap_or_else(|error| panic!("{mir}: {error}"));
        Walk::new(&mut Types::new(&program), &BTreeMap::new()).leaf("c::f")
    };
    assert_eq!(walk(&make(r#"impl "c::other""#)), YES);
    // A `dyn` has its methods in a table that only a running program has.
    let dynamic = make(r#"impl "c::other""#).replace(
        "_1 = call method t1.c::Named.0(_0)",
        "_1 = call method table(_0).c::Named.0(_0)",
    );
    assert_eq!(walk(&dynamic), NO);
    let opened = make(r#"impl "c::other""#).replace(
        "_1 = call method t1.c::Named.0(_0)",
        "with_witness _0 : c::Named as t2 { _1 = call method t2.c::Named.0(_0) }",
    );
    assert_eq!(walk(&opened), NO);
}

#[test]
fn a_stand_in() {
    let call = "_2 = call clock::now(_0)";
    // The proof is of Rattle's own, and Rust runs another in its place.
    assert_eq!(leaf(call, &other("clock::now", "_1 = _0")), NO);
    assert_eq!(leaf(call, ""), NO);
    // One of a like name isn't it.
    assert_eq!(
        leaf(
            "_2 = call clocks::now(_0)",
            &other("clocks::now", "_1 = _0")
        ),
        YES
    );
}

#[test]
fn what_the_program_lacks() {
    assert_eq!(leaf(CALL, ""), NO);
}

#[test]
fn the_heap() {
    let allocate = r#""heap::alloc::impl-Allocator-for-Heap::allocate""#;
    assert_eq!(leaf(&format!("_2 = call {allocate}(_0)"), ""), OWN);
}
