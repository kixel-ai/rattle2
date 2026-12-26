//! That a function which CPython can't call is refused for what is wrong with it.

use super::*;

const GOOD: &str = "parameter py \"Python<'_>\" \"cpython_raw::Python\"
    parameter it \"&Object\" \"cpython_raw::Object\"
    result \"i32\"";

fn symbol(path: &str, signature: &str, takes: &[Want]) -> Result<String> {
    let text = format!("public_fn c::f {{\n{signature}\n}}\npublic_fn c::hidden {{\n{GOOD}\n}}");
    let interface = rattle_fixtures::interface("c", &text)?;
    let binding = Binding {
        exports: [("c::f".to_string(), "f".to_string())].into(),
        ..Binding::default()
    };
    let own = Writer {
        binding: &binding,
        interface: &interface,
        abi: Abi::Abi3,
        out: String::new(),
        count: 0,
        host: BTreeSet::new(),
    };
    Ok(own.symbol(path, takes, Want::I32)?.to_string())
}

#[track_caller]
fn refused(path: &str, signature: &str, why: &str) {
    let error = symbol(path, signature, &[Want::Python, Want::Object]).expect_err(why);
    let expected = format!("unsupported CPython callback signature for {path}: {why}");
    assert_eq!(error, expected);
}

#[test]
fn each_reason_has_its_own_error() {
    let takes = [Want::Python, Want::Object];
    assert_eq!(symbol("c::f", GOOD, &takes).as_deref(), Ok("f"));
    refused(
        "c::other",
        GOOD,
        "the crate's interface has no such public function",
    );
    refused("c::hidden", GOOD, "`[c.exports]` has no symbol for it");
    let and = |line: &str| format!("{line}\n{GOOD}");
    refused("c::f", &and("unsafe"), "it is `unsafe`");
    refused(
        "c::f",
        &and("on \"c::T\"\nreceiver \"&self\""),
        "it has the receiver `self: &T`",
    );
    refused(
        "c::f",
        &and("generic \"T\"\ngeneric \"N\""),
        "it has the generic parameters <T, N>",
    );
    refused(
        "c::f",
        &and("parameter more \"i32\""),
        "expected 2 parameters, and it has 3",
    );
    refused(
        "c::f",
        "result \"i32\"",
        "expected 2 parameters, and it has 0",
    );
    refused(
        "c::f",
        &GOOD.replace("\"&Object\"", "\"&mut Object\""),
        "parameter #1 `it`: expected `&Object`, not `&mut Object`",
    );
    refused(
        "c::f",
        &GOOD.replace("\"Python<'_>\" \"cpython_raw::Python\"", "\"u8\""),
        "parameter #0 `py`: expected `Python<'_>`, not `u8`",
    );
    refused(
        "c::f",
        &GOOD.replace("i32", "isize"),
        "the result: expected `i32`, not `isize`",
    );
    refused(
        "c::f",
        &and("clause \"requires\""),
        "it has a `requires`, which CPython doesn't keep",
    );
    symbol("c::f", &and("clause \"ensures\""), &takes).expect("only a promise");
}

/// CPython only calls these with an instance that has a value.
#[test]
fn what_drops_an_instance_may_ask_for_a_value() {
    let signature = "parameter py \"Python<'_>\" \"cpython_raw::Python\"
        parameter it \"&mut Slot<c::T>\" \"core::slot::Slot\" \"c::T\"
        result \"i32\"
        clause \"requires\"";
    symbol("c::f", signature, &[Want::Python, Want::Room]).expect("its one `requires`");
}
