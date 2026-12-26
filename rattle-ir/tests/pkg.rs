//! That a package is read whole or not at all.

use rattle_ir::interface::Type;
use rattle_ir::pkg::{self, Package, SCHEMA_VERSION};
use rattle_ir::{parse, proof};
use serde_json::{Value, json};
use std::path::Path;

fn package_of(name: &str) -> Vec<u8> {
    proof::json(&Path::new("../rattle").join(name)).expect("its package")
}

fn value_of(name: &str) -> Value {
    serde_json::from_slice(&package_of(name)).expect("it's JSON")
}

#[track_caller]
fn refused(it: &Value, why: &str) {
    let error = Package::read(it.to_string().as_bytes()).expect_err(why);
    assert!(error.contains(why), "{error}");
}

#[test]
fn another_version_is_refused_whatever_it_has() {
    for version in [0, SCHEMA_VERSION + 1] {
        let why = format!("this package has the schema version {version}, and this only reads 1");
        refused(&json!({ "schema_version": version }), &why);
        let mut whole = value_of("slab");
        whole["schema_version"] = version.into();
        refused(&whole, &why);
        let error = pkg::program(whole.to_string().as_bytes()).expect_err("its MIR");
        assert!(error.contains(&why), "{error}");
    }
    refused(&json!({}), "missing field `schema_version`");
    refused(&json!({ "schema_version": "1" }), "isn't a package");
    refused(&json!({ "schema_version": null }), "isn't a package");
}

#[test]
fn json_that_is_cut_or_goes_on_is_refused() {
    let whole = package_of("slab");
    Package::read(&whole).expect("the whole of it");
    for len in [
        0,
        1,
        whole.len() / 3,
        whole.len() / 2,
        whole.trim_ascii_end().len() - 1,
    ] {
        Package::read(&whole[..len]).expect_err("only a part");
    }
    Package::read(&[&whole[..], b"{}"].concat()).expect_err("another after it");
    let program = Package::read(br#"{"program":[],"schema_version":1}"#);
    assert!(program.expect_err("only MIR").contains("missing field"));
}

/// The objects in this whose keys the schema has, and not the crate, by a path to each.
fn records(it: &Value, path: &str, found: &mut Vec<String>) {
    match it {
        Value::Object(all) => {
            let names = [
                "/interface/functions",
                "/interface/imports",
                "/interface/types",
                "/targets",
            ];
            // An enum has one key, which says what the value is.
            let is_record = all.len() > 1 && !names.contains(&path);
            if is_record {
                found.push(path.to_owned());
            }
            for (key, it) in all {
                let key = key.replace('~', "~0").replace('/', "~1");
                records(it, &format!("{path}/{key}"), found);
            }
        }
        Value::Array(all) => {
            for (index, it) in all.iter().enumerate() {
                records(it, &format!("{path}/{index}"), found);
            }
        }
        _ => {}
    }
}

/// Leaving out that a function may not end, or that a type has a ghost field, would let safe Rust break what was proven.
#[test]
fn no_field_can_be_left_out_or_added() {
    let whole = value_of("boundary");
    let parts = ["schema_version", "targets"].map(|it| (it.to_owned(), whole[it].clone()));
    let mut small: serde_json::Map<String, Value> = parts.into_iter().collect();
    // One of each kind, as the whole is too much to read once for each field.
    let of = |section: &str, name: &str| json!({ name: whole["interface"][section][name] });
    let mut types = of("types", "boundary::crossing::Small");
    types["boundary::cases::Column"] =
        whole["interface"]["types"]["boundary::cases::Column"].clone();
    let mut kinds = Vec::new();
    let mut program = Vec::new();
    for it in whole["program"].as_array().expect("its items") {
        let kind = it.as_object().and_then(|it| it.keys().next()).cloned();
        if !kinds.contains(&kind) {
            kinds.push(kind);
            program.push(it.clone());
        }
    }
    assert!(kinds.len() > 3, "{kinds:?}");
    small.insert("program".into(), program.into());
    small.insert(
        "interface".into(),
        json!({
            "functions": of("functions", "boundary::owned::impl-Journal::push"),
            "impls": [whole["interface"]["impls"][0]],
            "imports": {},
            "name": "boundary",
            "types": types,
        }),
    );
    let small = Value::Object(small);
    Package::read(small.to_string().as_bytes()).expect("a package");

    let mut found = Vec::new();
    records(&small, "", &mut found);
    let mut names = Vec::new();
    for path in &found {
        let own = small.pointer(path).and_then(Value::as_object);
        for name in own.expect("an object").keys() {
            let mut cut = small.clone();
            let from = cut.pointer_mut(path).and_then(Value::as_object_mut);
            from.expect("an object").remove(name);
            refused(&cut, &format!("missing field `{name}`"));
            names.push(name.clone());
        }
        let mut more = small.clone();
        more.pointer_mut(path).expect("an object")["unheard_of"] = json!(true);
        refused(&more, "unknown field `unheard_of`");
    }
    for name in [
        "is_total",
        "is_unsafe",
        "clauses",
        "ghosts",
        "has_owns",
        "exposed",
        "derives",
        "reprs",
        "is_public",
    ] {
        assert!(names.iter().any(|it| it == name), "nothing left out {name}");
    }
}

/// All that is wrong with a package is in one error. What only a body has waits until something reaches it.
#[test]
fn each_damaged_item_is_in_one_error() {
    let function = |name: &str, change: &dyn Fn(&mut Value)| {
        let mut own = json!({
            "body": [{ "return": 0 }],
            "entry": null,
            "generics": { "parameters": 0, "terms": [] },
            "hint": [],
            "name": name,
            "parameters": ["u8"],
            "result": "u8",
            "variables": [],
        });
        change(&mut own);
        json!({ "function": own })
    };
    let definition = |name: &str, tag: &str, orders: Value| {
        json!({ "type": {
            "align": 1,
            "discriminants": [],
            "generics": { "parameters": 0, "terms": [] },
            "hides_niche": false,
            "name": name,
            "orders": orders,
            "tag": tag,
            "valid": null,
            "variants": [["u8", "u8"]],
        } })
    };
    let good = || function("c::good", &|_| {});
    let waits = || function("c::waits", &|it| it["variables"] = json!(["u7"]));
    let program = |items: Vec<Value>| {
        let json = json!({ "schema_version": SCHEMA_VERSION, "program": items });
        pkg::program(json.to_string().as_bytes())
    };
    let whole = program(vec![
        good(),
        waits(),
        definition("c::T", "u8", json!([[1, 0]])),
    ]);
    let whole = whole.expect("nothing is damaged");
    let body = whole.functions["c::waits"].body.clone();
    assert_eq!(body, Err("no translation for `u7`".into()));

    let error = program(vec![
        good(),
        function("c::parameter", &|it| it["parameters"] = json!(["u7"])),
        waits(),
        definition("c::tag", "f32", json!([])),
        good(),
        function("c::result", &|it| it["result"] = json!("u9")),
        definition("c::order", "u8", json!([[0, 0]])),
        function("c::hint", &|it| it["hint"] = json!(["warm"])),
    ]);
    assert_eq!(
        error
            .expect_err("six are damaged")
            .lines()
            .collect::<Vec<_>>(),
        [
            "c::parameter: no translation for `u7`",
            "c::tag: the tag `f32` isn't an integer",
            "c::good is there twice",
            "c::result: no translation for `u9`",
            "c::order: an order doesn't have each field once",
            "c::hint: no rule for the hint `warm`",
        ]
    );
}

/// It is only for diagnostics, so an older reader may miss some of it. That goes for nothing else.
#[test]
fn only_metadata_has_keys_that_nobody_knows() {
    let plain = value_of("spike");
    let read = |it: &Value| Package::read(it.to_string().as_bytes());
    let before = read(&plain).expect("a package without any");
    let mut items = plain["program"].as_array().expect("its items").iter();
    let index = items.position(|it| it.get("function").is_some());
    let function = format!("/program/{}/function", index.expect("a function"));
    for metadata in [
        json!({}),
        json!({ "unheard_of": { "spike::f": [1, null, { "deeper": true }] } }),
    ] {
        let mut whole = plain.clone();
        whole["metadata"] = metadata;
        let own = read(&whole).expect("a package with some");
        assert_eq!(format!("{own:?}"), format!("{before:?}"));
        let program = pkg::program(whole.to_string().as_bytes()).expect("its MIR");
        assert_eq!(format!("{program:?}"), format!("{:?}", before.program));

        whole["schema_version"] = json!(2);
        refused(&whole, "this package has the schema version 2");
        whole["schema_version"] = json!(1);
        for path in ["", "/interface", &function] {
            let mut more = whole.clone();
            let at = more.pointer_mut(path).expect("an object");
            at["unheard_of"] = json!(true);
            refused(&more, "unknown field `unheard_of`");
        }
    }
    for wrong in [json!(null), json!([]), json!("text")] {
        let mut whole = plain.clone();
        whole["metadata"] = wrong;
        refused(&whole, "isn't a package");
    }
    // Only there: not on what is in the interface or the MIR.
    let mut inside = plain.clone();
    inside["interface"]["metadata"] = json!({});
    refused(&inside, "unknown field `metadata`");
}

/// What `snek inspect mir` prints is what a translator has.
#[test]
fn the_text_of_a_package_is_the_same_program() {
    // The first has no translation for some of its functions, and says where in the text each is.
    for name in ["spike", "slab", "c_abi_models"] {
        let json = package_of(name);
        let from_json = pkg::program(&json).expect("its MIR");
        let text = pkg::text(&json, &[]).expect("its text");
        let from_text = parse::parse(&text).expect("MIR");
        assert!(
            from_text.functions.keys().eq(from_json.functions.keys()),
            "{name}"
        );
        for (path, own) in &from_json.functions {
            let mut other = from_text.functions[path].clone();
            if let (Err(ours), Err(theirs)) = (&own.body, &other.body) {
                // The other lines are where it is in the text.
                let own = theirs.lines().next().expect("a line");
                assert!(own.ends_with(ours.as_str()), "{path}: {ours}, {theirs}");
                other.body = Err(ours.clone());
            }
            assert_eq!(&other, own, "{name}: {path}");
        }
        assert_eq!(from_text.definitions, from_json.definitions, "{name}");
        assert_eq!(from_text.impls, from_json.impls, "{name}");
        assert_eq!(from_text.statics, from_json.statics, "{name}");
        assert_eq!(from_text.thread_locals, from_json.thread_locals, "{name}");
    }
}

/// MIR has the public fields before the private ones, and so does the interface, or a field would have the name of another.
#[test]
fn fields_are_in_the_order_of_mir() {
    let own = Package::read(&package_of("moq_jitter")).expect("a package");
    let fields = &own.interface.types["jitter_clock::fit::Leads"].fields;
    let fields: Vec<_> = fields
        .iter()
        .map(|it| (it.name.as_str(), it.is_public))
        .collect();
    assert_eq!(fields, [("median", true), ("recent", false)]);
}

/// They are how safe Rust makes a value with an invariant, so a crate without them can't be used.
#[test]
fn conversions_are_there() {
    let own = Package::read(&package_of("boundary")).expect("a package");
    let of = |name: &str| {
        let is_it = |ty: &Type| ty.path() == Some("boundary::cases::Column");
        let mut all = own
            .interface
            .impls
            .iter()
            .filter(|it| it.trait_name == name);
        all.any(|it| is_it(&it.ty) || it.arguments.iter().any(is_it))
    };
    assert!(of("From") && of("TryFrom"));
}
