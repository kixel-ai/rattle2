//! That the MIR of a whole program is read whole or not at all, and only with shims that its functions call.

use rattle_ir::pkg::{self, HOSTED_VERSION, Package};
use serde_json::{Value, json};

fn whole() -> Value {
    let path = "../mir2llvm/tests/shims/example.json";
    let json = std::fs::read(path).expect("what `rattle/hosted.sh` wrote");
    serde_json::from_slice(&json).expect("it's JSON")
}

#[track_caller]
fn refused(it: &Value, why: &str) {
    let error = pkg::hosted(it.to_string().as_bytes()).expect_err(why);
    assert!(error.contains(why), "{error}");
}

#[test]
fn each_shim_is_there() {
    let program = pkg::hosted(whole().to_string().as_bytes()).expect("a program");
    assert_eq!(program.provenance.kind, pkg::MirKind::UnprovedMir);
    assert_eq!(program.shims.len(), 21);
    let own = &program.shims["hosted_example::spill"];
    assert!(
        own.symbol
            .starts_with("rattle_shim_hosted_5fexample_3a_3aspill_")
    );
    let slices = own.slices.iter().enumerate().filter(|it| *it.1);
    assert_eq!(
        (own.slices.len(), slices.map(|it| it.0).collect()),
        (9, vec![5])
    );
    // A drop takes the address of its handle.
    let dropped = &program.shims["hosted_example::Text::impl-Drop::drop"];
    assert_eq!(dropped.slices, [false]);
}

/// A program without a proof can't pass for a crate with one, and the other way around.
#[test]
fn neither_is_the_other() {
    let json = whole().to_string();
    for error in [
        pkg::program(json.as_bytes()).expect_err("not a package"),
        Package::read(json.as_bytes())
            .map(|_| ())
            .expect_err("not a package"),
    ] {
        assert!(error.contains("missing field `schema_version`"), "{error}");
    }
    let mut both = whole();
    both["schema_version"] = 1.into();
    refused(&both, "unknown field `schema_version`");
    refused(
        &json!({ "schema_version": 1, "program": [] }),
        "missing field `hosted_version`",
    );
    refused(
        &json!({ "hosted_version": HOSTED_VERSION + 1 }),
        "this program has the hosted version 3, and this only reads 2",
    );
    let mut without = whole();
    without.as_object_mut().expect("an object").remove("shims");
    refused(&without, "missing field `shims`");
}

#[test]
fn a_shim_that_no_function_calls_so_is_refused() {
    let shim = |change: &dyn Fn(&mut Value), why: &str| {
        let mut whole = whole();
        let shims = whole["shims"].as_array_mut().expect("its shims");
        let own = shims
            .iter_mut()
            .find(|it| it["function"] == "hosted_example::spill");
        change(own.expect("the shim"));
        refused(&whole, why);
    };
    shim(
        &|it| it["function"] = "hosted_example::other".into(),
        "isn't in the program",
    );
    shim(
        &|it| it["function"] = "hosted_example::mix".into(),
        "another number of parameters",
    );
    shim(
        &|it| it["adapter"] = "#1".into(),
        "does something else than call it",
    );
    shim(
        &|it| it["symbol"] = "abort".into(),
        "`abort` isn't the name of a shim",
    );
    shim(
        &|it| it["symbol"] = "rattle_shim_a\" b".into(),
        "isn't the name of a shim",
    );
    shim(
        &|it| it["slices"] = json!([]),
        "another number of parameters",
    );
    shim(&|it| it["more"] = 1.into(), "unknown field `more`");

    let function = |change: &dyn Fn(&mut Value), why: &str| {
        let mut whole = whole();
        let items = whole["program"].as_array_mut().expect("its items");
        let found = items.iter_mut().find_map(|it| {
            let own = it.get_mut("function")?;
            (own["name"] == "hosted_example::spill").then_some(own)
        });
        change(found.expect("the function"));
        refused(&whole, why);
    };
    let more = json!({ "return": 0 });
    let body = |it: &mut Value| {
        it["body"]
            .as_array_mut()
            .expect("a body")
            .push(more.clone())
    };
    function(&body, "does more than call it");
    // The same arguments in another order.
    let swap = |it: &mut Value| {
        let given = it["body"][0]["call"][2].as_array_mut().expect("arguments");
        given.swap(0, 1);
    };
    function(&swap, "does something else than call it");

    let mut twice = whole();
    let first = twice["shims"][0].clone();
    twice["shims"]
        .as_array_mut()
        .expect("its shims")
        .push(first);
    refused(&twice, "two functions have the shim");
}
