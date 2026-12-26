//! Which operands a statement reads, and what the parser says of a word that it doesn't know.

use rattle_ir::parse::parse;
use rattle_ir::syntax::{Operand, Statement, operands};
use rattle_typed::flow::flow;

/// A witness can be the table that an address leads to, and that address is read like any other.
#[test]
fn an_address_of_a_table_is_read() {
    for (statement, read) in [
        (
            "_9 = call c::g<table(_1), t0, table(_2).0>(_3)",
            vec![1, 2, 3],
        ),
        (
            "_9 = call method table(_1).c::Step.0<table(_2)>(_3)",
            vec![1, 2, 3],
        ),
        ("_9 = function_pointer c::g<table(_1)>", vec![1]),
        ("_9 = size_from table(_1).0", vec![1]),
        ("_9 = align_from table(_1).0", vec![1]),
        ("_9 = is_same table(_1), table(_2)", vec![1, 2]),
        ("_9 = read_constant table(_1).c::Step.0", vec![1]),
        ("_9 = size_from t0", vec![]),
    ] {
        let mir = format!(
            "fn c::f(_0: raw_pointer, _1: raw_pointer, _2: raw_pointer, _3: raw_pointer) -> usize {{
                term t0 = u8 let _4: usize let _5: usize let _6: usize let _7: usize let _8: usize let _9: usize
                {statement} return _9 }}"
        );
        let program = parse(&mir).unwrap_or_else(|error| panic!("{mir}: {error}"));
        let function = &program.functions["c::f"];
        let body = function.body.as_ref().expect("a body");
        let own = operands(&body[0]);
        let locals: Vec<usize> = own
            .iter()
            .map(|it| match it {
                Operand::Copy(local) => *local,
                it => panic!("{it:?} is no local"),
            })
            .collect();
        assert_eq!(locals, read, "{statement}");
        // Each is of the variable that its parameter starts in.
        let flow = flow(function, body).expect("a flow");
        for it in own {
            let Operand::Copy(local) = *it else { continue };
            assert_eq!(flow.read(it), Ok(flow.parameters[local]), "{statement}");
        }
        assert!(matches!(body[1], Statement::Return(_)));
    }
}

#[test]
fn an_unknown_operator_on_vectors_is_named() {
    let mir = "fn c::f(_0: u32) -> u32 { term t0 = simd [u32; 4] let _1: t0 _1 = vector rotate _0 return _0 }";
    let program = parse(mir).expect("the rest is there");
    let error = program.functions["c::f"].body.clone().expect_err("no rule");
    assert!(error.contains("vector rotate"), "{error}");
}

/// Nothing gets to what is after a `return`, but its locals become variables too.
#[test]
fn a_local_that_no_function_has() {
    for ends in [
        "",
        "return _0",
        "abort x",
        "unreachable",
        "block { exit 0 }",
    ] {
        for statement in [
            "return _7",
            "_1 = _7",
            "_7 = _0",
            "store *(_7: u32) = _0",
            "_1 = call c::g(_0, _7)",
            "_7 = call c::g(_0)",
            "with_storage _7: u32 { }",
            "loop { _7 = _0 }",
            "cond _7 { }",
        ] {
            let mir =
                format!("fn c::f(_0: u32) -> u32 {{ let _1: u32 {ends} {statement} return _0 }}");
            let program = parse(&mir).unwrap_or_else(|error| panic!("{mir}: {error}"));
            let function = &program.functions["c::f"];
            let body = function.body.as_ref().expect("a body");
            let error = flow(function, body).err();
            assert_eq!(error.as_deref(), Some("there is no local _7"), "{mir}");
        }
    }
}
