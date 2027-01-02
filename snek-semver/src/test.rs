use super::*;
use rattle_ir::interface::{self, Field, Form, Impl, Shape, Signature, Variant};
use rattle_ir::syntax::{Definition, Program, Repr};
use serde_json::Value;

/// Compare them for Rust callers.
fn diff_lists(
    old: &Package,
    new: &Package,
    old_exports: &[String],
    new_exports: &[String],
    old_refused: &[String],
    new_refused: &[String],
) -> Report {
    let of = |package, exports, refused| Exported {
        package,
        exports,
        refused,
        zeroed: &[],
    };
    diff_releases(
        Callers::Rust,
        of(old, old_exports, old_refused),
        of(new, new_exports, new_refused),
    )
}

fn package() -> Package {
    Package {
        program: Program::default(),
        interface: interface::Interface {
            name: "demo".into(),
            ..Default::default()
        },
    }
}
fn function(total: bool) -> Signature {
    Signature {
        clauses: vec![],
        docs: vec!["docs".into()],
        generics: vec![],
        is_total: total,
        is_unsafe: false,
        lifetimes: vec![],
        owner: None,
        parameters: vec![],
        receiver: None,
        result: Type::Unit,
        source: vec![],
    }
}
fn shape() -> Shape {
    Shape {
        derives: vec![],
        docs: vec![],
        drop: None,
        equality: None,
        is_derived_drop: false,
        is_non_exhaustive: false,
        c_order: vec![],
        exposed: vec![],
        fields: vec![],
        generics: vec![],
        ghosts: vec![],
        has_owns: false,
        implements: vec![],
        is_send: true,
        is_sync: true,
        lifetimes: vec![],
        reprs: vec![],
        variances: vec![],
        variants: None,
    }
}
#[test]
fn committed_package_self_diff_smoke() {
    let mut root = std::env::current_dir().expect("current directory");
    while !root.join("rattle/boundary/mir/rpkg.sha256").is_file() {
        let Some(parent) = root.parent() else { return };
        root = parent.to_owned();
    }
    let package =
        rattle_ir::proof::package(&root.join("rattle/boundary")).expect("committed package");
    let report = diff(&package, &package);
    assert_eq!(report.level, Level::None);
    assert!(report.breaks.is_empty() && report.additions.is_empty());
    let exports: Vec<_> = package
        .interface
        .functions
        .keys()
        .take(2)
        .cloned()
        .collect();
    let scoped = diff_lists(&package, &package, &exports, &exports, &[], &[]);
    assert_eq!(scoped.level, Level::None);
    assert!(scoped.breaks.is_empty() && scoped.additions.is_empty());
}

fn prior(json: &[u8], expected: u32) -> Package {
    let Baseline::Historical { version, package } = Baseline::read(json).expect("a baseline")
    else {
        panic!("expected a historical package")
    };
    assert_eq!(version, expected);
    *package
}

#[test]
fn v1_baseline_adapter_compares_with_current() {
    let mut root = std::env::current_dir().expect("current directory");
    while !root.join("rattle/boundary/mir/rpkg.sha256").is_file() {
        let Some(parent) = root.parent() else { return };
        root = parent.to_owned();
    }
    let bytes = rattle_ir::proof::json(&root.join("rattle/boundary")).expect("package");
    let current = Package::read(&bytes).expect("current package");
    let mut old: Value = serde_json::from_slice(&bytes).expect("package JSON");
    old.as_object_mut().unwrap().remove("provenance");
    old["schema_version"] = Value::from(1);
    let interface = old["interface"].as_object_mut().expect("interface");
    interface.remove("declared");
    interface.remove("drop_trait");
    interface.remove("fn_trait");
    interface.remove("fn_mut_trait");
    interface.remove("needs_64bit");
    for shape in interface["types"]
        .as_object_mut()
        .expect("types")
        .values_mut()
        .filter_map(Value::as_object_mut)
    {
        shape.remove("is_derived_drop");
        shape.remove("c_order");
        shape.remove("variances");
    }
    for item in interface["impls"].as_array_mut().expect("impls") {
        let item = item.as_object_mut().expect("impl");
        item.remove("method_path");
        item.remove("error");
    }
    for item in old["program"].as_array_mut().expect("program") {
        let Some(definition) = item.get_mut("type").and_then(Value::as_object_mut) else {
            continue;
        };
        let Some(discriminants) = definition.get("discriminants").and_then(Value::as_array) else {
            continue;
        };
        let implicit: Vec<_> = (0..discriminants.len()).map(Value::from).collect();
        if *discriminants == implicit {
            definition.insert("discriminants".into(), Value::Array(Vec::new()));
        }
    }
    let old = prior(&serde_json::to_vec(&old).expect("v1 JSON"), 1);
    let same = diff(&old, &current);
    assert!(same.breaks.is_empty(), "{same:?}");
    // What v1 took for invariant.
    let mut additions = same.additions.iter();
    assert!(additions.any(|it| it.path == "type boundary::owned::Reader"));
    assert!(additions.all(|it| it.reason.contains("was invariant and is ")));

    let mut changed = current.clone();
    let removed = changed
        .interface
        .functions
        .keys()
        .next()
        .cloned()
        .expect("a function");
    changed.interface.functions.remove(&removed);
    let report = diff(&old, &changed);
    assert!(
        report
            .breaks
            .iter()
            .any(|finding| finding.path == format!("function {removed}")),
        "{report:?}"
    );
}

#[test]
fn v1_baseline_keeps_explicit_discriminants_and_deep_bodies() {
    let depth = 500;
    let body = format!(
        r#"{}{{"return":0}}{}"#,
        r#"{"block":["#.repeat(depth),
        "]}".repeat(depth)
    );
    let json = format!(
        r#"{{"schema_version":1,"targets":{{}},"interface":{{"functions":{{}},"impls":[],"imports":{{}},"name":"demo","types":{{"demo::S":{{"derives":["Drop"],"docs":[],"drop":"demo::S::impl-Drop::drop","exposed":[],"fields":[],"generics":[],"ghosts":[],"has_owns":false,"implements":[],"is_send":true,"is_sync":true,"lifetimes":[],"reprs":[],"variants":null}}}}}},
            "program":[{{"function":{{"body":[{body}],"entry":null,"generics":{{"parameters":0,"terms":[]}},"hint":[],"name":"demo::f","parameters":["u32"],"result":"u32","variables":[]}}}},
            {{"type":{{"align":1,"discriminants":[4,9],"generics":{{"parameters":0,"terms":[]}},"hides_niche":false,"name":"demo::E","orders":[],"tag":null,"valid":null,"variants":[[],[]]}}}},
            {{"type":{{"align":1,"discriminants":[],"generics":{{"parameters":0,"terms":[]}},"hides_niche":false,"name":"demo::I","orders":[],"tag":null,"valid":null,"variants":[[],[]]}}}}]}}"#
    );
    let old = prior(json.as_bytes(), 1);
    let numbers = |name: &str| &old.program.definitions[name].repr.discriminants;
    assert_eq!(numbers("demo::E"), &[4, 9]);
    assert_eq!(numbers("demo::I"), &[0, 1]);
    assert!(old.program.functions["demo::f"].body.is_ok());
    assert!(old.interface.types["demo::S"].is_derived_drop);
    Baseline::read(
        json.replace(r#""schema_version":1"#, r#""schema_version":2"#)
            .as_bytes(),
    )
    .expect_err("v2 must have the v2 fields");
}

#[test]
fn v2_baseline_accepts_deep_bodies() {
    let mut root = std::env::current_dir().expect("current directory");
    while !root.join("rattle/boundary/mir/rpkg.sha256").is_file() {
        let Some(parent) = root.parent() else { return };
        root = parent.to_owned();
    }
    let bytes = rattle_ir::proof::json(&root.join("rattle/boundary")).expect("package");
    let mut old: Value = serde_json::from_slice(&bytes).expect("package JSON");
    old.as_object_mut().unwrap().remove("provenance");
    old["schema_version"] = Value::from(2);
    let interface = old["interface"].as_object_mut().expect("interface");
    for shape in interface["types"]
        .as_object_mut()
        .expect("types")
        .values_mut()
        .filter_map(Value::as_object_mut)
    {
        shape.remove("is_non_exhaustive");
    }
    let function = old["program"]
        .as_array_mut()
        .expect("program")
        .iter_mut()
        .find_map(|it| it.get_mut("function"))
        .expect("a function");
    let first = function["body"]
        .as_array()
        .expect("body")
        .first()
        .cloned()
        .expect("a body item");
    let deep = (0..500).fold(first, |body, _| serde_json::json!({"block": [body]}));
    function["body"] = Value::Array(vec![deep]);
    prior(&serde_json::to_vec(&old).expect("schema 2 JSON"), 2);
}

#[test]
fn v2_type_metadata_has_breaking_changes() {
    let report = |old: Shape, new: Shape| {
        let (mut a, mut b) = (package(), package());
        a.interface.types.insert("T".into(), old);
        b.interface.types.insert("T".into(), new);
        diff(&a, &b)
    };
    let breaks =
        |report: &Report, reason: &str| report.breaks.iter().any(|it| it.reason.contains(reason));

    let derived = Shape {
        derives: vec!["PartialEq".into()],
        implements: vec!["PartialEq".into()],
        ..shape()
    };
    let manual = Shape {
        derives: vec![],
        ..derived.clone()
    };
    assert!(breaks(
        &report(derived.clone(), manual.clone()),
        "derived PartialEq became manual"
    ));
    assert!(report(manual, derived).breaks.is_empty());

    let derived = Shape {
        drop: Some("T::impl-Drop::drop".into()),
        is_derived_drop: true,
        ..shape()
    };
    // The path of a written impl can be the same.
    let custom = Shape {
        is_derived_drop: false,
        ..derived.clone()
    };
    assert!(breaks(
        &report(derived.clone(), custom.clone()),
        "derived Drop became custom"
    ));
    assert!(report(custom, derived).breaks.is_empty());

    let private = |name: &str, ty: Type| Field {
        docs: vec![],
        is_public: false,
        name: name.into(),
        ty,
    };
    let c = |fields: Vec<Field>, order: [&str; 2]| Shape {
        reprs: vec!["C".into()],
        c_order: order.map(String::from).to_vec(),
        fields,
        ..shape()
    };
    let number = || Type::Scalar("u32".into());
    let old = c(
        vec![private("a", number()), private("b", number())],
        ["a", "b"],
    );
    let layout = "repr(C) field layout changed";
    let moved = c(
        vec![private("b", number()), private("a", number())],
        ["b", "a"],
    );
    assert!(breaks(&report(old.clone(), moved), layout));
    let retyped = c(
        vec![private("a", number()), private("b", Type::Unit)],
        ["a", "b"],
    );
    assert!(breaks(&report(old.clone(), retyped), layout));
    // MIR has the public fields first, so only the source order shows that one moved past a private one.
    let mut mixed = old.clone();
    mixed.fields[0].is_public = true;
    let past = Shape {
        c_order: vec!["b".into(), "a".into()],
        ..mixed.clone()
    };
    assert!(breaks(&report(mixed.clone(), past.clone()), layout));
    // A v1 baseline has no source order.
    let v1 = Shape {
        c_order: vec![],
        ..mixed
    };
    assert!(report(v1, past).breaks.is_empty());

    let public = |name: &str| Field {
        docs: vec![],
        is_public: true,
        name: name.into(),
        ty: number(),
    };
    let old = Shape {
        fields: vec![public("a")],
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        ..shape()
    };
    let new = Shape {
        fields: vec![public("a"), private("b", number())],
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        ..shape()
    };
    assert!(breaks(&report(old, new), "field b added"));

    let old = Shape {
        fields: vec![],
        derives: vec!["Copy".into()],
        ..shape()
    };
    let new = Shape {
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        ..old.clone()
    };
    assert!(report(old, new).breaks.is_empty());

    let named = Field {
        docs: vec![],
        is_public: true,
        name: "detail".into(),
        ty: Type::Named {
            arguments: vec![],
            lifetimes: vec![],
            path: "demo::Detail".into(),
        },
    };
    let old = Shape {
        fields: vec![public("value")],
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        ..shape()
    };
    let new = Shape {
        fields: vec![public("value"), named],
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        ..shape()
    };
    assert!(breaks(&report(old, new), "field detail added"));

    let data = Variant {
        docs: vec![],
        fields: vec![public("value")],
        form: Form::Tuple,
        ghosts: vec![],
        name: "Data".into(),
    };
    let unit = Variant {
        docs: vec![],
        fields: vec![],
        form: Form::Unit,
        ghosts: vec![],
        name: "Unit".into(),
    };
    let old = Shape {
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        variants: Some(vec![unit.clone()]),
        ..shape()
    };
    let new = Shape {
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        variants: Some(vec![unit.clone(), data]),
        ..shape()
    };
    assert!(breaks(&report(old, new), "variant Data added"));

    let string = Variant {
        docs: vec![],
        fields: vec![Field {
            docs: vec![],
            is_public: true,
            name: "message".into(),
            ty: Type::Named {
                arguments: vec![],
                lifetimes: vec![],
                path: "std::string::String".into(),
            },
        }],
        form: Form::Tuple,
        ghosts: vec![],
        name: "Message".into(),
    };
    let old = Shape {
        is_non_exhaustive: true,
        derives: vec!["Clone".into(), "Drop".into()],
        variants: Some(vec![unit.clone(), string]),
        ..shape()
    };
    let new = Shape {
        variants: Some(vec![
            unit,
            Variant {
                docs: vec![],
                fields: vec![],
                form: Form::Unit,
                ghosts: vec![],
                name: "Expired".into(),
            },
            Variant {
                docs: vec![],
                fields: vec![Field {
                    docs: vec![],
                    is_public: true,
                    name: "message".into(),
                    ty: Type::Named {
                        arguments: vec![],
                        lifetimes: vec![],
                        path: "std::string::String".into(),
                    },
                }],
                form: Form::Tuple,
                ghosts: vec![],
                name: "Message".into(),
            },
        ]),
        is_non_exhaustive: true,
        derives: vec!["Clone".into(), "Drop".into()],
        ..shape()
    };
    assert!(report(old, new).breaks.is_empty());
}

#[test]
fn foreign_callers_break_on_fields_of_non_exhaustive_types() {
    let field = |name: &str| Field {
        docs: vec![],
        is_public: true,
        name: name.into(),
        ty: Type::Scalar("u32".into()),
    };
    let old = Shape {
        fields: vec![field("a")],
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        ..shape()
    };
    let new = Shape {
        fields: vec![field("a"), field("b")],
        is_non_exhaustive: true,
        derives: vec!["Copy".into()],
        ..shape()
    };
    let (mut a, mut b) = (package(), package());
    a.interface.types.insert("T".into(), old);
    b.interface.types.insert("T".into(), new);
    let exports = ["T".to_string()];
    let of = |package| Exported {
        package,
        exports: &exports,
        refused: &[],
        zeroed: &[],
    };
    let report = diff_releases(Callers::Foreign(Arguments::Positional), of(&a), of(&b));
    assert!(report.breaks.iter().any(|it| it.reason.contains("field b")));
}

#[test]
fn non_exhaustive_rules_cover_types_variants_and_old_baselines() {
    let variant = |name: &str| Variant {
        docs: vec![],
        fields: vec![],
        form: Form::Unit,
        ghosts: vec![],
        name: name.into(),
    };
    let report = |old: Shape, new: Shape| {
        let (mut a, mut b) = (package(), package());
        a.interface.types.insert("T".into(), old);
        b.interface.types.insert("T".into(), new);
        diff(&a, &b)
    };
    let old = Shape {
        derives: vec!["Copy".into()],
        variants: Some(vec![variant("A")]),
        ..shape()
    };
    let gained = Shape {
        derives: vec!["Copy".into()],
        is_non_exhaustive: true,
        variants: Some(vec![variant("A")]),
        ..shape()
    };
    assert!(
        report(old.clone(), gained.clone())
            .breaks
            .iter()
            .any(|it| it.reason.contains("gained #[non_exhaustive]"))
    );
    assert!(
        report(gained.clone(), old.clone())
            .additions
            .iter()
            .any(|it| it.reason.contains("lost #[non_exhaustive]"))
    );

    let added_variant = Shape {
        derives: vec!["Copy".into()],
        is_non_exhaustive: true,
        variants: Some(vec![variant("A"), variant("B")]),
        ..shape()
    };
    let (mut rust_old, mut rust_new) = (package(), package());
    rust_old.interface.types.insert("T".into(), gained.clone());
    rust_new
        .interface
        .types
        .insert("T".into(), added_variant.clone());
    assert!(diff(&rust_old, &rust_new).breaks.is_empty());
    let exports = ["T".to_string()];
    let exported = |package| Exported {
        package,
        exports: &exports,
        refused: &[],
        zeroed: &[],
    };
    let foreign = diff_releases(
        Callers::Foreign(Arguments::Positional),
        exported(&rust_old),
        exported(&rust_new),
    );
    assert!(
        foreign
            .breaks
            .iter()
            .any(|it| it.reason.contains("variant B added"))
    );

    let public = |name: &str| Field {
        docs: vec![],
        is_public: true,
        name: name.into(),
        ty: Type::Scalar("u32".into()),
    };
    let old_value = Shape {
        fields: vec![public("value")],
        derives: vec!["Copy".into()],
        ..shape()
    };
    let gained_value = Shape {
        fields: old_value.fields.clone(),
        derives: old_value.derives.clone(),
        is_non_exhaustive: true,
        ..shape()
    };
    let mut old_package = package();
    let mut new_package = package();
    old_package
        .interface
        .types
        .insert("T".into(), old_value.clone());
    new_package.interface.types.insert("T".into(), gained_value);
    let exports = ["T".to_string()];
    let old = Exported {
        package: &old_package,
        exports: &exports,
        refused: &[],
        zeroed: &[],
    };
    let new = Exported {
        package: &new_package,
        exports: &exports,
        refused: &[],
        zeroed: &[],
    };
    for schema in [1, 2] {
        let report = diff_releases_baseline(Callers::Rust, old, new, Some(schema));
        assert!(report.breaks.is_empty(), "schema {schema}: {report:?}");
    }

    // A public, linear struct is opaque in rattle-lower and therefore does not change its Rust
    // construction surface when the defining crate adds this attribute.
    let linear = Shape {
        fields: vec![public("value")],
        ..shape()
    };
    let linear_gained = Shape {
        fields: linear.fields.clone(),
        is_non_exhaustive: true,
        ..shape()
    };
    assert!(report(linear, linear_gained).breaks.is_empty());
}

#[test]
fn a_lifetime_that_varies_less_is_breaking() {
    use Variance::{Contravariant, Covariant, Invariant};
    let level = |old, new| {
        let (mut a, mut b) = (package(), package());
        for (package, variance) in [(&mut a, old), (&mut b, new)] {
            let shape = Shape {
                lifetimes: vec!["'a".into(), "'b".into()],
                variances: vec![Covariant, variance],
                ..shape()
            };
            package.interface.types.insert("T".into(), shape);
        }
        let report = diff(&a, &b);
        let all: Vec<_> = report.breaks.iter().chain(&report.additions).collect();
        assert!(all.iter().all(|it| it.reason.contains("lifetime 'b was")));
        (report.breaks.len(), report.additions.len())
    };
    for it in [Covariant, Contravariant] {
        assert_eq!(level(Invariant, it), (0, 1));
        assert_eq!(level(it, Invariant), (1, 0));
        assert_eq!(level(it, it), (0, 0));
    }
    assert_eq!(level(Covariant, Contravariant), (1, 0));
    assert_eq!(level(Contravariant, Covariant), (1, 0));
}

/// The package that `mirtext` wrote for `boundary`, with other private fields in its MIR.
#[test]
fn what_a_borrow_can_change_is_breaking() {
    let mut root = std::env::current_dir().expect("current directory");
    while !root.join("rattle/boundary/mir/rpkg.sha256").is_file() {
        let Some(parent) = root.parent() else { return };
        root = parent.to_owned();
    }
    let journal = "boundary::owned::Journal";
    let package = rattle_ir::proof::package(&root.join("rattle/boundary")).expect("a package");
    let with = |of: &str| {
        let mut package = package.clone();
        let own = package.program.definitions[&format!("boundary::owned::{of}")].clone();
        package.program.definitions.insert(journal.into(), own);
        package
    };
    // A `Shelf` has a `Journal`.
    let both = |reason: &str| {
        [journal, "boundary::values::Shelf"].map(|it| Finding::new(format!("type {it}"), reason))
    };
    // A `Cell`, a `Mutex`, an `Rc` and a raw pointer.
    for of in ["Counter", "Vault", "Shared", "Address"] {
        let changed = with(of);
        let report = diff(&package, &changed);
        assert_eq!(report.level, Level::Breaking, "{of}");
        assert_eq!(report.breaks, both("lost RefUnwindSafe"), "{of}");
        let report = diff(&changed, &package);
        assert_eq!(report.level, Level::Additive, "{of}");
        assert_eq!(report.additions, both("gained RefUnwindSafe"), "{of}");
        assert_eq!(diff(&changed, &changed).level, Level::None, "{of}");
    }
    // A `&[u8]`, and a number beside the bytes.
    for of in ["Reader", "Loan"] {
        assert_eq!(diff(&package, &with(of)).level, Level::None, "{of}");
    }
    // Outside the exports, it is only a note.
    let exports = ["boundary::owned::impl-Counter::new".to_owned()];
    let report = compare(
        &package,
        &with("Counter"),
        Some(&ExportFilter::new(exports)),
    );
    assert_eq!(report.level, Level::None);
    assert!(!report.notes.is_empty());
}

#[test]
fn self_diff_is_none() {
    let p = package();
    let r = diff(&p, &p);
    assert_eq!(r.level, Level::None);
    assert!(r.breaks.is_empty());
    assert_eq!(r.unchecked.len(), 7);
}
#[test]
fn function_rules() {
    let mut a = package();
    let mut b = package();
    a.interface
        .functions
        .insert("demo::f".into(), function(true));
    b.interface
        .functions
        .insert("demo::f".into(), function(false));
    let r = diff(&a, &b);
    assert_eq!(r.level, Level::Breaking);
    assert!(r.breaks.iter().any(|x| x.reason.contains("totality")));
}
#[test]
fn clauses_are_directional_and_star_is_breaking() {
    let mut a = package();
    let mut b = package();
    let mut x = function(true);
    let mut y = function(true);
    x.clauses = vec!["requires".into(), "ensures".into()];
    y.clauses = vec!["requires*".into(), "ensures".into(), "where".into()];
    a.interface.functions.insert("f".into(), x);
    b.interface.functions.insert("f".into(), y);
    let r = diff(&a, &b);
    assert!(r.breaks.iter().any(|x| x.reason.contains("starred")));
    assert!(r.breaks.iter().any(|x| x.reason.contains("where")));
}
#[test]
fn type_fields_and_traits() {
    let mut a = package();
    let mut b = package();
    let mut old = shape();
    let mut new = shape();
    old.fields = vec![Field {
        docs: vec![],
        is_public: true,
        name: "x".into(),
        ty: Type::Unit,
    }];
    new.fields = vec![];
    old.implements = vec!["Clone".into()];
    a.interface.types.insert("T".into(), old);
    b.interface.types.insert("T".into(), new);
    let r = diff(&a, &b);
    assert!(r.breaks.iter().any(|x| x.reason.contains("field")));
    assert!(r.breaks.iter().any(|x| x.reason.contains("Clone")));
}

#[test]
fn adding_debug_is_additive_for_rust_callers() {
    let mut old = package();
    let mut new = package();
    new.interface.types.insert(
        "T".into(),
        Shape {
            derives: vec!["Debug".into()],
            ..shape()
        },
    );
    old.interface.types.insert("T".into(), shape());
    let report = diff(&old, &new);
    assert!(report.breaks.is_empty());
    assert_eq!(report.level, Level::None);
}

#[test]
fn opaque_debug_changes_do_not_break_rust_callers() {
    let private = || Field {
        docs: vec![],
        is_public: false,
        name: "hidden".into(),
        ty: Type::Scalar("u64".into()),
    };
    let opaque = |debug: bool| Shape {
        fields: vec![private()],
        derives: if debug {
            vec!["Debug".into()]
        } else {
            Vec::new()
        },
        implements: if debug {
            vec!["Debug".into()]
        } else {
            Vec::new()
        },
        ..shape()
    };
    let mut old = package();
    let mut new = package();
    old.interface.types.insert("T".into(), opaque(true));
    new.interface.types.insert("T".into(), opaque(false));
    let report = diff(&old, &new);
    assert_eq!(report.level, Level::None);

    for fields in [
        Vec::new(),
        vec![Field {
            docs: vec![],
            is_public: true,
            name: "pointer".into(),
            ty: Type::Pointer {
                is_mutable: false,
                target: Box::new(Type::Scalar("u8".into())),
            },
        }],
        vec![Field {
            docs: vec![],
            is_public: true,
            name: "character".into(),
            ty: Type::Scalar("char".into()),
        }],
    ] {
        let mut old = package();
        let mut new = package();
        let opaque = |debug: bool| Shape {
            fields: fields.clone(),
            derives: if debug {
                vec!["Debug".into()]
            } else {
                Vec::new()
            },
            implements: if debug {
                vec!["Debug".into()]
            } else {
                Vec::new()
            },
            ..shape()
        };
        old.interface.types.insert("T".into(), opaque(true));
        new.interface.types.insert("T".into(), opaque(false));
        assert_eq!(diff(&old, &new).level, Level::None);
    }

    let mut old = package();
    let mut new = package();
    old.interface.types.insert(
        "T".into(),
        Shape {
            derives: vec!["Copy".into(), "Debug".into()],
            implements: vec!["Debug".into()],
            fields: vec![Field {
                docs: vec![],
                is_public: true,
                name: "value".into(),
                ty: Type::Scalar("u64".into()),
            }],
            ..shape()
        },
    );
    new.interface.types.insert(
        "T".into(),
        Shape {
            derives: vec!["Copy".into()],
            fields: vec![Field {
                docs: vec![],
                is_public: true,
                name: "value".into(),
                ty: Type::Scalar("u64".into()),
            }],
            ..shape()
        },
    );
    let report = diff(&old, &new);
    assert!(report.breaks.iter().any(|it| it.reason.contains("Debug")));
}

#[test]
fn opaque_enum_debug_changes_do_not_break_rust_callers() {
    for (has_owns, exposed) in [(true, Vec::new()), (false, vec!["field".into()])] {
        let opaque = |debug: bool| Shape {
            derives: if debug {
                vec!["Debug".into()]
            } else {
                Vec::new()
            },
            implements: if debug {
                vec!["Debug".into()]
            } else {
                Vec::new()
            },
            has_owns,
            exposed: exposed.clone(),
            variants: Some(vec![Variant {
                docs: vec![],
                fields: vec![],
                form: Form::Unit,
                ghosts: vec![],
                name: "A".into(),
            }]),
            ..shape()
        };
        let mut old = package();
        let mut new = package();
        old.interface.types.insert("E".into(), opaque(true));
        new.interface.types.insert("E".into(), opaque(false));
        assert_eq!(diff(&old, &new).level, Level::None);
    }
}

#[test]
fn enum_discriminants_are_from_program() {
    let mut a = package();
    let mut b = package();
    a.interface.types.insert(
        "E".into(),
        Shape {
            variants: Some(vec![]),
            ..shape()
        },
    );
    b.interface.types.insert(
        "E".into(),
        Shape {
            variants: Some(vec![]),
            ..shape()
        },
    );
    let d = Definition {
        generics: Default::default(),
        variants: vec![],
        repr: Repr {
            discriminants: vec![1],
            ..Default::default()
        },
    };
    a.program.definitions.insert("E".into(), d.clone());
    let mut d2 = d;
    d2.repr.discriminants = vec![2];
    b.program.definitions.insert("E".into(), d2);
    let r = diff(&a, &b);
    assert!(r.breaks.iter().any(|x| x.reason.contains("discriminant")));
}
#[test]
fn scope_puts_internal_changes_in_notes() {
    let mut a = package();
    let mut b = package();
    a.interface
        .functions
        .insert("internal".into(), function(true));
    b.interface
        .functions
        .insert("internal".into(), function(false));
    let filter = ExportFilter::new(["public"]);
    let r = compare(&a, &b, Some(&filter));
    assert!(r.breaks.is_empty());
    assert!(!r.notes.is_empty());
}
#[test]
fn export_list_changes_are_reported() {
    let p = package();
    let r = diff_lists(
        &p,
        &p,
        &["old".into(), "refused".into()],
        &["new".into(), "refused".into()],
        &[],
        &["refused".into()],
    );
    assert!(r.breaks.iter().any(|x| x.reason.contains("removed")));
    assert!(r.breaks.iter().any(|x| x.reason.contains("refused")));
    assert!(r.additions.iter().any(|x| x.reason.contains("added")));
}

#[test]
fn focused_interface_rules_have_expected_levels() {
    let level = |old: Package, new: Package| diff(&old, &new).level;

    let mut old = package();
    let mut new = old.clone();
    let mut old_shape = shape();
    old_shape.fields = vec![Field {
        docs: vec!["old docs".into()],
        is_public: false,
        name: "private".into(),
        ty: Type::Unit,
    }];
    let mut new_shape = old_shape.clone();
    new_shape.docs = vec!["new docs".into()];
    new_shape.fields.push(Field {
        docs: vec![],
        is_public: false,
        name: "also_private".into(),
        ty: Type::Unit,
    });
    old.interface.types.insert("T".into(), old_shape);
    new.interface.types.insert("T".into(), new_shape);
    assert_eq!(level(old, new), Level::None);

    let mut old = package();
    let mut new = old.clone();
    let mut old_shape = shape();
    old_shape.fields = vec![Field {
        docs: vec![],
        is_public: true,
        name: "x".into(),
        ty: Type::Unit,
    }];
    let mut new_shape = old_shape.clone();
    new_shape.fields.push(Field {
        docs: vec![],
        is_public: false,
        name: "private".into(),
        ty: Type::Unit,
    });
    old.interface.types.insert("T".into(), old_shape);
    new.interface.types.insert("T".into(), new_shape);
    assert_eq!(level(old, new), Level::Breaking);

    let mut old = package();
    let mut new = old.clone();
    let mut old_shape = shape();
    old_shape.fields = vec![Field {
        docs: vec![],
        is_public: false,
        name: "x".into(),
        ty: Type::Unit,
    }];
    let mut new_shape = old_shape.clone();
    new_shape.fields[0].is_public = true;
    old.interface.types.insert("T".into(), old_shape);
    new.interface.types.insert("T".into(), new_shape);
    assert_eq!(level(old, new), Level::Additive);

    let mut old = package();
    let mut new = old.clone();
    old.interface
        .targets
        .insert("linux".into(), vec!["x86".into()]);
    new.interface.targets.insert("linux".into(), vec![]);
    assert_eq!(level(old, new), Level::Additive);
    let mut old = package();
    let mut new = old.clone();
    old.interface.targets.insert("linux".into(), vec![]);
    new.interface
        .targets
        .insert("linux".into(), vec!["x86".into()]);
    assert_eq!(level(old, new), Level::Breaking);

    let mut old = package();
    let mut new = old.clone();
    let variant_a = |name: &str| Variant {
        docs: vec![],
        fields: vec![],
        form: Form::Unit,
        ghosts: vec![],
        name: name.into(),
    };
    old.interface.types.insert(
        "E".into(),
        Shape {
            variants: Some(vec![variant_a("A"), variant_a("B")]),
            ..shape()
        },
    );
    new.interface.types.insert(
        "E".into(),
        Shape {
            variants: Some(vec![variant_a("B"), variant_a("A")]),
            ..shape()
        },
    );
    let definition = Definition {
        generics: Default::default(),
        variants: vec![],
        repr: Repr {
            discriminants: vec![1, 2],
            ..Default::default()
        },
    };
    old.program
        .definitions
        .insert("E".into(), definition.clone());
    new.program.definitions.insert("E".into(), definition);
    assert_eq!(level(old, new), Level::Breaking);

    let mut old = package();
    let mut new = old.clone();
    old.interface.types.insert("T".into(), shape());
    new.interface.types.insert(
        "T".into(),
        Shape {
            is_send: false,
            is_sync: false,
            has_owns: true,
            ..shape()
        },
    );
    assert_eq!(level(old, new), Level::Breaking);
    let mut old = package();
    let mut new = old.clone();
    old.interface.types.insert(
        "T".into(),
        Shape {
            is_send: false,
            is_sync: false,
            has_owns: true,
            ..shape()
        },
    );
    new.interface.types.insert("T".into(), shape());
    assert_eq!(level(old, new), Level::Additive);

    let mut old = package();
    let mut new = old.clone();
    old.interface.imports.insert("ffi".into(), function(true));
    assert_eq!(level(old, new.clone()), Level::Additive);
    new.interface.imports.insert("ffi".into(), function(false));
    assert_eq!(level(package(), new), Level::Breaking);

    let mut old = package();
    let new = old.clone();
    old.interface.impls.push(Impl {
        method_path: "from".into(),
        error: None,
        arguments: vec![named("T")],
        is_bounded: false,
        module: "m".into(),
        trait_name: "From".into(),
        ty: named("T"),
    });
    assert_eq!(level(old, new), Level::Breaking);
    let old = package();
    let mut new = package();
    new.interface.impls.push(Impl {
        method_path: "try_from".into(),
        error: Some(Type::Unit),
        arguments: vec![Type::Unit],
        is_bounded: false,
        module: "m".into(),
        trait_name: "TryFrom".into(),
        ty: Type::Unit,
    });
    assert_eq!(level(old, new), Level::Additive);

    let mut old = package();
    let mut new = old.clone();
    let c_field = |name: &str| Field {
        docs: vec![],
        is_public: true,
        name: name.into(),
        ty: Type::Unit,
    };
    old.interface.types.insert(
        "C".into(),
        Shape {
            fields: vec![c_field("a"), c_field("b")],
            reprs: vec!["C".into()],
            ..shape()
        },
    );
    new.interface.types.insert(
        "C".into(),
        Shape {
            fields: vec![c_field("b"), c_field("a")],
            reprs: vec!["C".into()],
            ..shape()
        },
    );
    assert_eq!(level(old, new), Level::Breaking);

    let mut old = package();
    let mut new = old.clone();
    let mut old_function = function(true);
    old_function.clauses = vec!["ensures".into(), "ensures".into()];
    let mut new_function = function(true);
    new_function.clauses = vec!["ensures".into()];
    old.interface.functions.insert("f".into(), old_function);
    new.interface.functions.insert("f".into(), new_function);
    assert_eq!(level(old, new), Level::Breaking);

    let mut old = package();
    let mut new = old.clone();
    let mut old_function = function(true);
    old_function.clauses = vec![];
    let mut new_function = function(true);
    new_function.clauses = vec!["ensures".into()];
    old.interface.functions.insert("f".into(), old_function);
    new.interface.functions.insert("f".into(), new_function);
    assert_eq!(level(old, new), Level::Additive);
}

#[test]
fn transparent_private_non_zst_field_changes_break_abi() {
    let mut old = package();
    let mut new = package();
    let field = |ty| Field {
        docs: vec![],
        is_public: false,
        name: "value".into(),
        ty,
    };
    old.interface.types.insert(
        "Wrapper".into(),
        Shape {
            reprs: vec!["transparent".into()],
            fields: vec![field(Type::Scalar("u32".into()))],
            ..shape()
        },
    );
    new.interface.types.insert(
        "Wrapper".into(),
        Shape {
            reprs: vec!["transparent".into()],
            fields: vec![field(Type::Scalar("u64".into()))],
            ..shape()
        },
    );
    let report = diff(&old, &new);
    assert!(
        report
            .breaks
            .iter()
            .any(|it| it.reason.contains("transparent"))
    );
}

#[test]
fn repr_c_private_fields_are_reached_through_export_filters() {
    let mut old = package();
    let mut new = package();
    let inner = |ty| Shape {
        reprs: vec!["C".into()],
        fields: vec![Field {
            docs: vec![],
            is_public: false,
            name: "private".into(),
            ty,
        }],
        ..shape()
    };
    old.interface.types.insert(
        "Outer".into(),
        Shape {
            reprs: vec!["C".into()],
            fields: vec![Field {
                docs: vec![],
                is_public: false,
                name: "inner".into(),
                ty: named("Inner"),
            }],
            ..shape()
        },
    );
    new.interface.types = old.interface.types.clone();
    old.interface
        .types
        .insert("Inner".into(), inner(Type::Scalar("u32".into())));
    new.interface
        .types
        .insert("Inner".into(), inner(Type::Scalar("u64".into())));
    old.interface.functions.insert(
        "export".into(),
        Signature {
            result: named("Outer"),
            ..function(true)
        },
    );
    new.interface.functions = old.interface.functions.clone();
    let report = compare(&old, &new, Some(&ExportFilter::new(["export"])));
    assert!(report.breaks.iter().any(|it| it.path == "type Inner"));
}

#[test]
fn drop_to_copy_is_not_a_lost_drop_break() {
    let mut old = package();
    let mut new = package();
    old.interface.types.insert(
        "T".into(),
        Shape {
            derives: vec!["Drop".into()],
            drop: Some("T::drop".into()),
            ..shape()
        },
    );
    new.interface.types.insert(
        "T".into(),
        Shape {
            derives: vec!["Copy".into()],
            ..shape()
        },
    );
    let report = diff(&old, &new);
    assert!(!report.breaks.iter().any(|it| it.reason == "lost Drop"));
}

#[test]
fn non_exhaustive_variant_with_custom_type_inside_stdlib_container_breaks() {
    let variant = |name: &str, ty: Option<Type>| Variant {
        docs: vec![],
        fields: ty
            .into_iter()
            .map(|ty| Field {
                docs: vec![],
                is_public: true,
                name: "value".into(),
                ty,
            })
            .collect(),
        form: Form::Tuple,
        ghosts: vec![],
        name: name.into(),
    };
    let mut old = package();
    let mut new = old.clone();
    let old_variants = vec![variant(
        "Message",
        Some(Type::Named {
            arguments: vec![],
            lifetimes: vec![],
            path: "std::string::String".into(),
        }),
    )];
    let new_variants = [
        old_variants[0].clone(),
        variant(
            "Rejected",
            Some(Type::Named {
                arguments: vec![Type::Named {
                    arguments: vec![],
                    lifetimes: vec![],
                    path: "demo::Token".into(),
                }],
                lifetimes: vec![],
                path: "alloc::vec::Vec".into(),
            }),
        ),
    ]
    .to_vec();
    old.interface.types.insert(
        "E".into(),
        Shape {
            is_non_exhaustive: true,
            variants: Some(old_variants),
            ..shape()
        },
    );
    new.interface.types.insert(
        "E".into(),
        Shape {
            is_non_exhaustive: true,
            variants: Some(new_variants),
            ..shape()
        },
    );
    assert_eq!(diff(&old, &new).level, Level::Breaking);
}

#[test]
fn each_change_of_a_stand_in_is_breaking() {
    let map = |all: &[(&str, &str)]| {
        all.iter()
            .map(|it| (it.0.to_owned(), it.1.to_owned()))
            .collect::<BTreeMap<_, _>>()
    };
    let old = map(&[("clock", "ours::clock"), ("tls", "ours::tls")]);
    assert_eq!(diff_stand_ins(&old, &old).level, Level::None);
    for (new, why) in [
        (map(&[("clock", "ours::clock")]), "no longer stands in"),
        (
            map(&[("clock", "ours::clock"), ("tls", "other::tls")]),
            "instead of `ours::tls`",
        ),
        (
            map(&[
                ("clock", "ours::clock"),
                ("tls", "ours::tls"),
                ("aead", "ours::aead"),
            ]),
            "only conditional",
        ),
    ] {
        let report = diff_stand_ins(&old, &new);
        assert_eq!(report.level, Level::Breaking);
        assert_eq!(report.breaks.len(), 1);
        assert!(report.breaks[0].reason.contains(why), "{report:?}");
    }
}

#[test]
fn scope_reaches_public_field_types_and_leaves_private_changes_unchecked() {
    let mut old = package();
    let mut new = old.clone();
    let mut old_t = shape();
    old_t.fields = vec![Field {
        docs: vec![],
        is_public: true,
        name: "value".into(),
        ty: Type::Unit,
    }];
    let mut new_t = old_t.clone();
    new_t.fields[0].ty = Type::Never;
    old.interface.types.insert("T".into(), old_t);
    new.interface.types.insert("T".into(), new_t);
    old.interface.functions.insert(
        "f".into(),
        Signature {
            result: Type::Named {
                arguments: vec![],
                lifetimes: vec![],
                path: "T".into(),
            },
            ..function(true)
        },
    );
    new.interface.functions = old.interface.functions.clone();
    let report = compare(&old, &new, Some(&ExportFilter::new(["f"])));
    assert!(report.breaks.iter().any(|f| f.path == "type T"));
}

#[test]
fn function_signature_and_clause_keywords_are_directional() {
    let with_function = |sig: Signature| {
        let mut package = package();
        package.interface.functions.insert("f".into(), sig);
        package
    };
    let mut old = package();
    let mut new = package();
    let mut old_sig = function(true);
    old_sig.parameters.push(rattle_ir::interface::Parameter {
        name: "x".into(),
        ty: Type::Unit,
    });
    old.interface.functions.insert("f".into(), old_sig.clone());
    let mut docs_only = old_sig.clone();
    docs_only.docs.push("new docs".into());
    docs_only.parameters[0].name = "renamed".into();
    new.interface.functions.insert("f".into(), docs_only);
    let report = diff(&old, &new);
    assert_eq!(report.level, Level::None);

    for (keyword, addition, removal) in [
        ("ensures", Level::Additive, Level::Breaking),
        ("total_if", Level::Additive, Level::Breaking),
        ("panics_only_if", Level::Additive, Level::Breaking),
        ("requires", Level::Breaking, Level::Additive),
        ("where", Level::Breaking, Level::Additive),
        ("unknown", Level::Breaking, Level::Additive),
    ] {
        let mut a = package();
        let mut b = package();
        let mut added = function(true);
        added.clauses = vec![keyword.into()];
        a.interface.functions.insert("f".into(), function(true));
        b.interface.functions.insert("f".into(), added);
        assert_eq!(diff(&a, &b).level, addition, "adding {keyword}");
        assert_eq!(diff(&b, &a).level, removal, "removing {keyword}");

        let mut starred = function(true);
        starred.clauses = vec![format!("{keyword}*")];
        let mut plain = function(true);
        plain.clauses = vec![keyword.into()];
        let a = with_function(plain);
        let b = with_function(starred);
        assert_eq!(diff(&a, &b).level, Level::Breaking, "starred {keyword}");
        assert_eq!(diff(&b, &a).level, Level::Breaking, "unstarred {keyword}");
    }

    let a = with_function(old_sig);
    let mut b = package();
    b.interface.functions.insert("f".into(), function(true));
    assert_eq!(diff(&a, &b).level, Level::Breaking);
    let mut total = function(false);
    let mut not_unsafe = function(true);
    total.is_total = true;
    not_unsafe.is_unsafe = true;
    assert_eq!(
        diff(&with_function(function(false)), &with_function(total)).level,
        Level::Additive
    );
    assert_eq!(
        diff(&with_function(not_unsafe), &with_function(function(true))).level,
        Level::Additive
    );
}

#[test]
fn another_error_of_a_conversion_is_breaking() {
    let of = |error: Option<Type>| {
        let mut package = package();
        package.interface.impls.push(Impl {
            method_path: "try_from".into(),
            error,
            arguments: vec![Type::Unit],
            is_bounded: false,
            module: "m".into(),
            trait_name: "TryFrom".into(),
            ty: Type::Unit,
        });
        package
    };
    let (unit, never) = (of(Some(Type::Unit)), of(Some(Type::Never)));
    let report = diff(&unit, &never);
    assert_eq!(report.breaks.len(), 1);
    assert!(report.breaks[0].reason.contains("error type changed"));
    assert!(diff(&unit, &unit).breaks.is_empty());
    // A v1 baseline has none.
    assert!(diff(&of(None), &unit).breaks.is_empty());
}

#[test]
fn conversion_bounds_are_breaking_when_tightened() {
    let conversion = |bounded| Impl {
        method_path: "from".into(),
        error: None,
        arguments: vec![Type::Unit],
        is_bounded: bounded,
        module: "m".into(),
        trait_name: "From".into(),
        ty: Type::Unit,
    };
    let mut old = package();
    let mut new = package();
    old.interface.impls.push(conversion(false));
    new.interface.impls.push(conversion(true));
    let report = diff(&old, &new);
    assert_eq!(report.level, Level::Breaking);
    assert!(report.breaks.iter().any(|f| f.reason.contains("tightened")));
}

#[test]
fn v1_conversion_baselines_report_tightening_and_relaxation() {
    let conversion = |bounded| Impl {
        method_path: String::new(),
        error: None,
        arguments: vec![named("T")],
        is_bounded: bounded,
        module: "m".into(),
        trait_name: "From".into(),
        ty: named("T"),
    };
    let mut old = package();
    let mut new = package();
    old.interface.impls.push(conversion(false));
    new.interface.impls.push(conversion(true));
    let old_exported = Exported {
        package: &old,
        exports: &["T".into()],
        refused: &[],
        zeroed: &[],
    };
    let new_exported = Exported {
        package: &new,
        exports: &["T".into()],
        refused: &[],
        zeroed: &[],
    };
    assert_eq!(
        diff_releases_baseline(Callers::Rust, old_exported, new_exported, Some(1)).level,
        Level::Breaking
    );
    old.interface.impls[0].is_bounded = true;
    new.interface.impls[0].is_bounded = false;
    let relaxed = diff_releases_baseline(
        Callers::Rust,
        Exported {
            package: &old,
            exports: &["T".into()],
            refused: &[],
            zeroed: &[],
        },
        Exported {
            package: &new,
            exports: &["T".into()],
            refused: &[],
            zeroed: &[],
        },
        Some(1),
    );
    assert_eq!(relaxed.level, Level::Additive);
    assert!(relaxed.additions[0].reason.contains("relaxed"));
}

fn named(path: &str) -> Type {
    Type::Named {
        arguments: vec![],
        lifetimes: vec![],
        path: path.into(),
    }
}

#[test]
fn what_a_method_is_of_and_what_it_converts_to_are_part_of_its_export() {
    let field = |ty| Field {
        name: "it".into(),
        docs: vec![],
        is_public: true,
        ty,
    };
    let of = |changed: &str| {
        let mut package = package();
        let mut method = function(true);
        method.owner = Some(interface::Owner {
            lifetimes: vec![],
            ty: named("demo::Counter"),
        });
        let functions = &mut package.interface.functions;
        functions.insert("demo::Counter::limit".into(), method);
        for path in ["Counter", "Raw", "Error", "Cause", "Other"] {
            let mut shape = shape();
            if path == "Error" {
                shape.fields = vec![field(named("demo::Cause"))];
            }
            if path != changed {
                shape.implements = vec!["Clone".into()];
            }
            package
                .interface
                .types
                .insert(format!("demo::{path}"), shape);
        }
        package.interface.impls.push(Impl {
            method_path: "demo::try_from".into(),
            error: Some(named("demo::Error")),
            arguments: vec![named("demo::Raw")],
            is_bounded: false,
            module: "demo".into(),
            trait_name: "TryFrom".into(),
            ty: named("demo::Counter"),
        });
        package
    };
    let exports = ["demo::Counter::limit".to_owned()];
    let old = of("");
    for path in ["Counter", "Raw", "Error", "Cause"] {
        let report = diff_lists(&old, &of(path), &exports, &exports, &[], &[]);
        let breaks: Vec<_> = report.breaks.iter().map(ToString::to_string).collect();
        assert_eq!(breaks, [format!("type demo::{path}: lost Clone")]);
    }
    let report = diff_lists(&old, &of("Other"), &exports, &exports, &[], &[]);
    assert_eq!(report.level, Level::None);
    assert_eq!(report.notes.len(), 1);

    // Each binding but JavaScript's has a method for a conversion, so only its callers miss nothing of one.
    let mut without = of("");
    without.interface.impls.clear();
    let raw = of("Raw");
    let foreign = Callers::Foreign(Arguments::Positional);
    for (callers, new, level) in [
        (foreign, &of("Counter"), Level::Breaking),
        (foreign, &raw, Level::Breaking),
        (foreign, &without, Level::Breaking),
        (Callers::JavaScript, &of("Counter"), Level::Breaking),
        (Callers::JavaScript, &raw, Level::None),
        (Callers::JavaScript, &without, Level::None),
    ] {
        let release = |package| Exported {
            package,
            exports: &exports,
            refused: &[],
            zeroed: &[],
        };
        let report = diff_releases(callers, release(&old), release(new));
        assert_eq!(report.level, level, "{callers:?}");
    }
}

#[test]
fn another_parameter_name_breaks_only_callers_that_say_it() {
    let of = |name: &str| {
        let mut package = package();
        let mut it = function(true);
        it.parameters.push(rattle_ir::interface::Parameter {
            name: name.into(),
            ty: Type::Unit,
        });
        for path in ["demo::f", "demo::internal"] {
            package.interface.functions.insert(path.into(), it.clone());
        }
        package
    };
    let exports = ["demo::f".to_owned()];
    let (old, new) = (of("before"), of("after"));
    let release = |package| Exported {
        package,
        exports: &exports,
        refused: &[],
        zeroed: &[],
    };
    let diff = |callers| diff_releases(callers, release(&old), release(&new));
    for callers in [Callers::Rust, Callers::Foreign(Arguments::Positional)] {
        assert_eq!(diff(callers).level, Level::None);
    }
    let breaks = diff(Callers::Foreign(Arguments::Named)).breaks;
    assert_eq!(breaks.len(), 1);
    assert_eq!(
        breaks[0].to_string(),
        "function demo::f: parameter before renamed to after"
    );
}

#[test]
fn a_bounded_conversion_that_may_have_more_bounds_is_breaking() {
    let with = |parameters: Option<usize>, result: rattle_ir::syntax::Ty| {
        let mut package = package();
        package.interface.impls.push(Impl {
            method_path: "demo::from".into(),
            error: None,
            arguments: vec![Type::Unit],
            is_bounded: true,
            module: "demo".into(),
            trait_name: "From".into(),
            ty: Type::Unit,
        });
        if let Some(parameters) = parameters {
            let function = rattle_ir::syntax::Function {
                hint: Default::default(),
                generics: rattle_ir::syntax::Generics {
                    parameters,
                    terms: vec![],
                },
                locals: vec![],
                parameters: 0,
                result,
                body: Ok(vec![]),
            };
            let functions = &mut package.program.functions;
            functions.insert("demo::from".into(), function);
        }
        package
    };
    let of = |parameters| with(parameters, rattle_ir::syntax::Ty::Unit);
    let (two, three) = (of(Some(2)), of(Some(3)));
    let report = diff(&two, &three);
    assert_eq!(report.level, Level::Breaking);
    assert!(report.breaks[0].reason.contains("more bounds"));
    let same = diff(&two, &two);
    assert_eq!((same.level, same.notes.len()), (Level::None, 0));
    // Another bound in the place of one or of two, or only another body: the package doesn't say.
    for other in [with(Some(2), rattle_ir::syntax::Ty::Bool), of(None), three] {
        let report = diff(&other, &two);
        assert_eq!(report.level, Level::Breaking);
        assert!(report.breaks[0].reason.contains("nothing says"));
    }
}

#[test]
fn a_function_that_python_lacked_is_gone_for_the_others() {
    let package = package();
    let exports = ["demo::f".to_owned()];
    let release = |refused| Exported {
        package: &package,
        exports: &exports,
        refused,
        zeroed: &[],
    };
    let all = release(&[]);
    let refused = release(&exports);
    let reasons = |old, new| -> Vec<String> {
        let diff = diff_releases(Callers::Rust, old, new);
        diff.breaks.into_iter().map(|it| it.reason).collect()
    };
    assert_eq!(reasons(all, refused), ["export was refused"]);
    let lifted = diff_releases(Callers::Rust, refused, all);
    assert_eq!(lifted.level, Level::Additive);
    assert_eq!(lifted.additions[0].reason, "export refusal was lifted");
}

#[test]
fn zeroed_constructors_are_public_api() {
    let package = package();
    let diff = |old: &[&str], new: &[&str]| {
        let [old, new] =
            [old, new].map(|all| all.iter().map(|it| it.to_string()).collect::<Vec<_>>());
        let release = |zeroed| Exported {
            package: &package,
            exports: &[],
            refused: &[],
            zeroed,
        };
        diff_releases(Callers::Rust, release(&old), release(&new))
    };
    assert_eq!(diff(&["c::T"], &["c::T"]).level, Level::None);
    let added = diff(&[], &["c::T"]);
    assert_eq!((added.level, added.additions.len()), (Level::Additive, 1));
    let what = added.additions[0].to_string();
    assert!(
        what.contains("c::T") && what.contains("zeroed_box"),
        "{what}"
    );
    let removed = diff(&["c::T", "c::U"], &["c::T"]);
    assert_eq!((removed.level, removed.breaks.len()), (Level::Breaking, 1));
    assert_eq!(removed.breaks[0].path, "type c::U");
}

#[test]
fn transparent_payload_can_neither_disappear_nor_appear() {
    let wrapper = |ty| {
        let mut p = package();
        p.interface.types.insert(
            "Wrapper".into(),
            Shape {
                reprs: vec!["transparent".into()],
                fields: vec![Field {
                    name: "value".into(),
                    docs: vec![],
                    is_public: false,
                    ty,
                }],
                ..shape()
            },
        );
        p
    };
    let value = wrapper(Type::Scalar("u32".into()));
    let empty = wrapper(Type::Unit);
    for report in [diff(&value, &empty), diff(&empty, &value)] {
        assert!(
            report
                .breaks
                .iter()
                .any(|it| it.reason.contains("transparent")),
            "{report:?}"
        );
    }
}

#[test]
fn rust_debug_and_non_exhaustive_use_the_same_value_surface() {
    let value = Shape {
        fields: vec![Field {
            name: "value".into(),
            docs: vec![],
            is_public: true,
            ty: Type::Scalar("u32".into()),
        }],
        derives: vec!["Copy".into()],
        ..shape()
    };
    for mut old in [
        Shape {
            derives: vec![],
            ..value.clone()
        },
        Shape {
            generics: vec!["T".into()],
            ..value.clone()
        },
        Shape {
            variants: Some(vec![Variant {
                name: "A".into(),
                docs: vec![],
                fields: vec![],
                form: Form::Unit,
                ghosts: vec!["valid".into()],
            }]),
            derives: vec!["Copy".into()],
            ..shape()
        },
        Shape {
            drop: Some("T::drop".into()),
            derives: vec![],
            ..value
        },
    ] {
        let mut a = package();
        let mut b = package();
        b.interface.types.insert(
            "T".into(),
            Shape {
                is_non_exhaustive: true,
                ..old.clone()
            },
        );
        old.implements.push("Debug".into());
        old.derives.push("Debug".into());
        a.interface.types.insert("T".into(), old);
        let report = diff(&a, &b);
        assert!(report.breaks.is_empty(), "{report:?}");
    }
}

#[test]
fn v4_has_equality_and_ownership_but_no_verdict() {
    let bytes = rattle_ir::proof::json(std::path::Path::new("../rattle/mir2rs_portability"))
        .expect("package");
    let current = Package::read(&bytes).unwrap();
    let mut old: Value = serde_json::from_slice(&bytes).unwrap();
    old["schema_version"] = 4.into();
    let why = Baseline::read(&serde_json::to_vec(&old).unwrap()).unwrap_err();
    assert!(why.contains("schema v4 has no MIR provenance"), "{why}");
    old.as_object_mut().unwrap().remove("provenance");
    let baseline = prior(&serde_json::to_vec(&old).unwrap(), 4);
    assert_eq!(
        baseline.program.provenance.kind,
        rattle_ir::pkg::MirKind::UnprovedMir
    );
    assert_eq!(
        baseline.interface.private_owns,
        current.interface.private_owns
    );
    assert!(
        baseline.interface.types["mir2rs_portability::equality::Scope"]
            .equality
            .is_some()
    );
    assert_eq!(diff(&baseline, &current).level, Level::None);
}

#[test]
fn v3_predates_comparisons_but_preserves_non_exhaustive() {
    let bytes = rattle_ir::proof::json(std::path::Path::new("../rattle/mir2rs_portability"))
        .expect("package");
    let mut old: Value = serde_json::from_slice(&bytes).expect("JSON");
    let current = Package::read(&bytes).expect("current");
    let scope = "mir2rs_portability::equality::Scope";
    let level = "mir2rs_portability::equality::Level";
    let query = "mir2rs_portability::equality::Query";
    old.as_object_mut().unwrap().remove("provenance");
    old["schema_version"] = 3.into();
    let interface = old["interface"].as_object_mut().unwrap();
    interface.remove("private_owns");
    for shape in interface["types"].as_object_mut().unwrap().values_mut() {
        shape.as_object_mut().unwrap().remove("equality");
    }
    interface["types"][scope]["is_non_exhaustive"] = true.into();
    let json = serde_json::to_vec(&old).unwrap();
    assert!(Package::read(&json).unwrap_err().contains("only reads"));
    let mut old = prior(&json, 3);
    assert_eq!(
        old.program.provenance.kind,
        rattle_ir::pkg::MirKind::UnprovedMir
    );
    assert!(old.interface.private_owns.is_empty());
    assert!(old.interface.types[scope].is_non_exhaustive);
    old.interface
        .types
        .get_mut(scope)
        .unwrap()
        .is_non_exhaustive = false;
    let gains = diff(&old, &current);
    assert_eq!(gains.level, Level::Additive, "{gains:?}");
    let gained = |path, name| {
        gains.additions.contains(&Finding::new(
            format!("type {path}"),
            format!("implemented {name}"),
        ))
    };
    assert!(gained(scope, "PartialEq") && gained(scope, "Eq"));
    assert!(gained(query, "PartialEq") && gained(query, "Eq"));
    assert!(gained(level, "PartialEq") && !gained(level, "Eq"));
    assert!(!gained(scope, "Hash"));
    let loss = diff(&current, &old);
    assert!(
        loss.breaks
            .contains(&Finding::new(format!("type {scope}"), "lost PartialEq"))
    );
    let foreign = compare_for(
        Callers::Foreign(Arguments::Positional),
        &old,
        &current,
        None,
        Some(3),
    );
    assert_eq!(foreign.level, Level::None, "{foreign:?}");

    let mut partial = current.clone();
    let shape = partial.interface.types.get_mut(scope).unwrap();
    shape.equality.as_mut().unwrap().is_eq = false;
    shape.implements.retain(|it| it != "Eq");
    shape.derives.retain(|it| it != "Eq");
    let report = diff(&current, &partial);
    assert_eq!(
        report.breaks,
        [
            Finding::new(format!("type {query}"), "lost Eq"),
            Finding::new(format!("type {scope}"), "lost Eq")
        ]
    );
}

#[test]
fn replacing_a_derive_can_change_equality_and_cost_an_opaque_handle_its_hash() {
    let old =
        rattle_ir::proof::package(std::path::Path::new("../rattle/boundary")).expect("boundary");
    let path = "boundary::crossing::Acked";
    let mut new = old.clone();
    let shape = new.interface.types.get_mut(path).unwrap();
    shape.derives.retain(|it| it != "PartialEq");
    let report = diff(&old, &new);
    assert_eq!(
        report.breaks,
        [
            Finding::new(format!("type {path}"), "derived PartialEq became manual"),
            Finding::new(format!("type {path}"), "lost Hash"),
            Finding::new("type boundary::crossing::Part", "lost Hash"),
        ],
        "{report:?}"
    );
}

#[test]
fn a_manual_comparison_is_translated_only_while_the_type_is_opaque() {
    let old = rattle_ir::proof::package(std::path::Path::new("../rattle/moq_priority"))
        .expect("priority");
    let path = "moq_priority::priority::Priority";
    let mut new = old.clone();
    let shape = new.interface.types.get_mut(path).unwrap();
    assert!(!shape.is_rust_value() && shape.has_own("PartialEq"));
    for field in &mut shape.fields {
        field.is_public = true;
    }
    assert!(shape.is_rust_value());
    let loss = diff(&old, &new);
    let gain = diff(&new, &old);
    for name in ["PartialEq", "Eq"] {
        let ty = format!("type {path}");
        assert!(
            loss.breaks
                .contains(&Finding::new(&ty, format!("lost {name}"))),
            "{loss:?}"
        );
        assert!(
            gain.additions
                .contains(&Finding::new(&ty, format!("implemented {name}"))),
            "{gain:?}"
        );
    }
}
