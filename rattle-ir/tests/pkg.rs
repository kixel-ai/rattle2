//! That a package is read whole or not at all.

use rattle_ir::interface::Type;
use rattle_ir::pkg::{self, Package, SCHEMA_VERSION};
use rattle_ir::{parse, proof};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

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
    for version in (0..SCHEMA_VERSION).chain([SCHEMA_VERSION + 1]) {
        let why = format!(
            "this package has the schema version {version}, and this only reads {SCHEMA_VERSION}"
        );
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
    // A newer schema with unknown fields or changed structure still reports the schema version mismatch.
    let future = json!({
        "interface": { "new_field": true },
        "program": [],
        "schema_version": SCHEMA_VERSION + 1,
        "targets": {},
        "verdicts": []
    });
    let future_why = format!(
        "this package has the schema version {}, and this only reads {SCHEMA_VERSION}",
        SCHEMA_VERSION + 1
    );
    refused(&future, &future_why);
    let error = pkg::text(future.to_string().as_bytes(), &[]).expect_err("future version text");
    assert!(error.contains(&future_why), "{error}");
    // Trailing data on a wrong-version package still fails closed.
    let trailing = format!("{}{{}}", json!({ "schema_version": SCHEMA_VERSION + 1 }));
    let error = Package::read(trailing.as_bytes()).expect_err("trailing on wrong version");
    assert!(error.contains("isn't a package"), "{error}");
    // `pkg::text` rejects partial Whole/Bare hybrids and explicit null fields.
    for (bad, why) in [
        (
            json!({ "schema_version": SCHEMA_VERSION, "program": [], "targets": {} }),
            "unknown field `targets`",
        ),
        (
            json!({ "schema_version": SCHEMA_VERSION, "program": [], "metadata": {} }),
            "unknown field `metadata`",
        ),
        (
            json!({ "schema_version": SCHEMA_VERSION, "program": [], "interface": null }),
            "isn't a package",
        ),
    ] {
        let error = pkg::text(bad.to_string().as_bytes(), &[]).expect_err(why);
        assert!(error.contains(why), "{error}");
    }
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
    let program = Package::read(
        json!({"program":[], "schema_version":SCHEMA_VERSION})
            .to_string()
            .as_bytes(),
    );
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
    types["boundary::crossing::Acked"] =
        whole["interface"]["types"]["boundary::crossing::Acked"].clone();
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
            "declared": {},
            "drop_trait": whole["interface"]["drop_trait"],
            "fn_trait": whole["interface"]["fn_trait"],
            "fn_mut_trait": whole["interface"]["fn_mut_trait"],
            "needs_64bit": [],
            "private_owns": [],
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
        "private_owns",
        "equality",
        "is_eq",
        "method_path",
        "exposed",
        "derives",
        "reprs",
        "is_public",
    ] {
        assert!(names.iter().any(|it| it == name), "nothing left out {name}");
    }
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
        pkg::program(whole.to_string().as_bytes()).expect_err("a full package");

        whole["schema_version"] = json!(1);
        refused(&whole, "this package has the schema version 1");
        whole["schema_version"] = json!(SCHEMA_VERSION);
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
        let from_json = Package::read(&json).expect("a package").program;
        let text = pkg::text(&json, &[]).expect("its text");
        let from_text = parse::parse(&text).expect("MIR");
        assert!(
            from_text.functions.keys().eq(from_json.functions.keys()),
            "{name}"
        );
        for (path, own) in &from_json.functions {
            let mut other = from_text.functions[path].clone();
            if let (Err(ours), Err(theirs)) = (&own.body, &other.body) {
                assert!(theirs.ends_with(ours.as_str()), "{path}: {ours}, {theirs}");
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
    for it in &own.interface.impls {
        let function = own.program.functions.get(&it.method_path);
        assert!(function.is_some(), "no MIR for {}", it.method_path);
        assert_eq!(it.error.is_some(), it.trait_name == "TryFrom");
    }
}

#[test]
fn sha_vectors_keep_both_operands_and_lane_counts_in_text() {
    let package = json!({"schema_version": SCHEMA_VERSION, "program": [{"function": {
        "name": "compress", "parameters": ["t0", "t1"], "variables": ["t2"], "result": "t1",
        "entry": null, "hint": [],
        "generics": {"parameters": 0, "terms": [
            {"fixed_simd": ["u32", 16]}, {"fixed_simd": ["u32", 8]}, {"fixed_simd": ["u32", 4]}
        ]},
        "body": [{"vector": [2, {"sha256_schedule": 0}]},
                 {"vector": [1, {"sha256_rounds": [1, 2]}]}, {"return": 1}]
    }}]})
    .to_string();
    let program = pkg::program(package.as_bytes()).expect("MIR");
    let text = pkg::text(package.as_bytes(), &[]).expect("text");
    let parsed = parse::parse(&text).expect("parsed");
    assert!(program.functions["compress"].body.is_ok(), "{text}");
    assert_eq!(parsed.functions, program.functions);
}

/// Each variant has its own number, and none is taken from its place.
#[test]
fn discriminants_are_one_for_each_variant() {
    let with = |discriminants: Value| {
        json!({"schema_version": SCHEMA_VERSION, "program": [{"type": {
            "name": "c::E", "align": 1, "discriminants": discriminants, "hides_niche": false,
            "generics": {"parameters": 0, "terms": []}, "orders": [], "tag": null, "valid": null,
            "variants": [[], []]
        }}]})
        .to_string()
    };
    pkg::program(with(json!([0, 7])).as_bytes()).expect("a number for each");
    for (discriminants, count) in [(json!([]), 0), (json!([0]), 1), (json!([0, 1, 2]), 3)] {
        let error = pkg::program(with(discriminants).as_bytes()).expect_err("another count");
        let message = format!("there are {count} discriminants for 2 variants");
        assert!(error.contains(&message), "{error}");
    }
}

/// Rattle folds these to numbers before MIR, so only the interface still says that they were a width.
#[test]
fn widths_are_recorded_before_they_are_folded() {
    let own = Package::read(&package_of("loudness")).expect("a package");
    let recorded: BTreeSet<&str> = own.interface.needs_64bit.iter().map(|it| &**it).collect();
    let expected = [
        "loudness::width: ::BITS in a macro",
        "loudness::width: <usize>::BITS",
        "loudness::width: Word::BITS",
        "loudness::width: size_of in a macro",
        "loudness::width: size_of::<NonNull<u8>>",
        "loudness::width: size_of::<[usize; 4]>",
        "loudness::width: size_of::<fn()>",
        "loudness::width: t::BITS in a macro",
        "loudness::width: usize::BITS",
        "loudness: isize::BITS",
    ];
    assert_eq!(recorded, BTreeSet::from(expected));
    let narrow = Package::read(&package_of("slab")).expect("a package");
    assert!(narrow.interface.needs_64bit.is_empty());
}

/// A type that may have a function pointer has only invariant lifetimes, and MIR has a private reference as the same address.
#[test]
fn lifetimes_vary_only_as_the_logic_allows() {
    use rattle_ir::interface::Variance::{self, Contravariant, Covariant, Invariant};
    let own = Package::read(&package_of("loudness")).expect("a package");
    let expected: &[(&str, &[Variance])] = &[
        ("Slice", &[Covariant]),
        ("Listed", &[Covariant]),
        ("Shown", &[Covariant]),
        ("Outer", &[Covariant]),
        ("Lent", &[Covariant, Invariant]),
        ("Owner", &[Covariant]),
        ("Taker", &[Contravariant]),
        ("OwnerIn", &[Covariant]),
        ("TakerIn", &[Contravariant]),
        ("Celled", &[Invariant]),
        ("Hidden", &[Invariant]),
        ("Code", &[Invariant]),
        ("HiddenCode", &[Invariant]),
        ("Gives", &[Invariant]),
        ("CodeIn", &[Invariant]),
        ("CodeListed", &[Invariant]),
        ("Hashed", &[Invariant]),
        ("Nested", &[Invariant]),
    ];
    for (name, variances) in expected {
        let it = &own.interface.types[&format!("loudness::vary::{name}")];
        assert_eq!(it.variances, *variances, "{name}");
    }
    let count = |it: &&String| it.starts_with("loudness::vary::");
    let count = own.interface.types.keys().filter(count).count();
    assert_eq!(count, expected.len());
    let reader = Package::read(&package_of("boundary")).expect("a package");
    let reader = &reader.interface.types["boundary::owned::Reader"];
    assert_eq!(reader.variances, [Covariant]);
}

/// `main` doesn't reach this one.
#[test]
fn an_unreached_conversion_is_in_the_package() {
    let own = Package::read(&package_of("loudness")).expect("a package");
    let [it] = &own.interface.impls[..] else {
        panic!("{:?}", own.interface.impls);
    };
    assert_eq!(it.module, "loudness::vary");
    assert!(own.program.functions.contains_key(&it.method_path));
}

#[test]
fn variances_are_one_for_each_lifetime() {
    let with = |variances: Value| {
        let mut whole: Value = serde_json::from_slice(&package_of("boundary")).expect("JSON");
        whole["interface"]["types"]["boundary::owned::Reader"]["variances"] = variances;
        Package::read(&serde_json::to_vec(&whole).expect("JSON")).map(|_| ())
    };
    with(json!(["covariant"])).expect("one for its lifetime");
    for (variances, count) in [(json!([]), 0), (json!(["covariant", "invariant"]), 2)] {
        let error = with(variances).expect_err("another count");
        let message = format!("Reader has {count} variances for 1 lifetimes");
        assert!(error.contains(&message), "{error}");
    }
    with(json!(["bivariant"])).expect_err("no such variance");
}

/// MIR may have only the address of what an export borrows, so nothing but the interface names its type. The wrappers need each
/// type's layout, and refuse one that isn't here.
#[test]
fn each_type_of_the_interface_has_a_definition() {
    let mut count = 0;
    let mut left = vec![PathBuf::from("../rattle")];
    while let Some(folder) = left.pop() {
        // A crate can be in the folder of another.
        for it in std::fs::read_dir(&folder).expect("a folder") {
            let it = it.expect("an entry");
            if it.file_type().expect("its type").is_dir() {
                left.push(it.path());
            }
        }
        if !folder.join("mir/rpkg.sha256").exists() {
            continue;
        }
        let own = proof::package(&folder).expect("its package");
        for path in own.interface.types.keys() {
            let is_there = own.program.definitions.contains_key(path);
            assert!(is_there, "{}: no definition of {path}", folder.display());
            count += 1;
        }
    }
    assert!(count > 100, "only {count}");
}

/// The type of `letter_number` names an impl, whose method has the width of `usize` and calls another crate. No export gets there.
#[test]
fn what_only_an_unread_type_names_asks_for_nothing() {
    let own = Package::read(&package_of("boundary")).expect("a package");
    for path in [
        "boundary::unread::impl-Wire-for-Word::first",
        "codec::inverted",
        "core::num::bits::impl-usize::to_le_bytes",
    ] {
        assert!(own.program.functions.contains_key(path), "no {path}");
    }
    let needs = &own.interface.needs_64bit;
    assert!(needs.is_empty(), "{needs:?}");
    let declared = &own.interface.declared;
    assert!(declared.contains_key("codec::find"));
    assert!(!declared.contains_key("codec::inverted"));
}

/// `kuic_connection` only calls these, and a Rust function stands in for each.
#[test]
fn what_a_used_crate_promises_is_there() {
    let own = Package::read(&package_of("kuic_connection")).expect("a package");
    let stood_in = |path: &&String| path.starts_with("kuic_provider::");
    let called: Vec<&String> = own.program.functions.keys().filter(stood_in).collect();
    assert!(!called.is_empty());
    for path in called
        .into_iter()
        .filter(|it| !it.contains("::impl-") || !it.contains("-for-"))
    {
        let it = own.interface.declared.get(path);
        let it = it.unwrap_or_else(|| panic!("no declaration of {path}"));
        assert!(
            it.source.iter().any(|line| line.contains("pub ")),
            "{path}: {it:?}"
        );
        assert!(!own.interface.functions.contains_key(path));
    }
    let all = own.interface.declared.iter();
    let mut own = all.filter(|(path, _)| path.starts_with("kuic_provider::"));
    assert!(own.any(|(_, it)| it.source.iter().any(|line| line.contains("ensures"))));
}

#[test]
fn comparisons_are_roots_even_when_no_export_calls_them() {
    let package = Package::read(&package_of("boundary")).expect("boundary");
    for name in ["boundary::direct::Stride", "parcel::post::Stamp"] {
        let method = package.interface.types[name]
            .equality
            .as_ref()
            .expect("comparison");
        assert!(method.is_eq);
        assert!(
            package.program.functions.contains_key(&method.method_path),
            "{name}"
        );
    }
}

#[test]
fn eligible_manual_comparison_and_ineligible_generic_impl() {
    let package = Package::read(&package_of("moq_priority")).expect("priority");
    let manual = &package.interface.types["moq_priority::priority::Priority"];
    assert!(manual.has_own("PartialEq"));
    let eq = manual.equality.as_ref().expect("monomorphic comparison");
    assert!(package.program.functions.contains_key(&eq.method_path));

    let package = Package::read(&package_of("kuic_base")).expect("kuic_base");
    let generic = &package.interface.types["rangemap::runs::Runs"];
    assert!(generic.has_own("PartialEq"));
    assert!(!generic.generics.is_empty());
    assert!(generic.equality.is_none());

    let package = Package::read(&package_of("boundary")).expect("boundary");
    let loose = &package.interface.types["boundary::loose::Loose"];
    assert!(loose.implements.iter().any(|it| it == "PartialEq"));
    assert!(loose.equality.is_none(), "LoosePartialEq promises no laws");
}
