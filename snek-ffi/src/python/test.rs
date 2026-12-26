use super::files;
use crate::Library;
use serde_json::{Value, json};

/// What a small library, as `rattle/waits` is, is refused for with the item at `at` renamed to `name`.
fn renamed(at: &str, name: &str) -> String {
    let mut api: Value = serde_json::from_str(include_str!("waits.json")).unwrap();
    let path = api.pointer_mut(at).unwrap().as_array_mut().unwrap();
    *path.last_mut().unwrap() = json!(name);
    let library = Library {
        name: "waits".into(),
        may_panic: false,
        api: serde_json::from_value(api).unwrap(),
        sources: Default::default(),
    };
    files(&library).err().unwrap_or_default()
}

/// The class of a borrow, `free` and the functions of a module are names that a crate's own item may have too.
#[test]
fn two_items_of_one_name_are_refused() {
    assert_eq!(renamed("/records/0/path", "Pass"), "");
    for (at, name, both) in [
        ("/records/0/path", "GateRef", "GateRef"),
        ("/records/0/path", "BorrowError", "BorrowError"),
        ("/objects/0/methods/1/path", "free", "Gate.free"),
        ("/functions/0/path", "Count", "Count"),
    ] {
        let error = renamed(at, name);
        assert_eq!(error, format!("Python: two items would both be `{both}`"));
    }
}

/// `moq` has no part of `moq_mux`, and what no module's name starts is of each.
#[test]
fn a_name_is_of_the_longest_module() {
    let all = ["moq", "moq_mux"].into_iter().collect();
    for (name, module) in [
        ("moq_mux_Frame", Some("moq_mux")),
        ("moq_Frame", Some("moq")),
        ("moq_muxer", Some("moq")),
        ("moqFrame", None),
        ("Bytes", None),
    ] {
        assert_eq!(super::module_of(&all, name), module, "{name}");
    }
}

/// Letting go of the GIL costs more than freeing a small message does. A value of a type that hides its fields may wait for another
/// thread as it drops, and so may one that has such a value.
#[test]
fn a_drop_keeps_the_gil_if_it_only_frees() {
    let own = |name: &str| json!({"path": ["a", name], "form": "Hidden", "sync": true, "lifetimes": 0, "methods": []});
    let with = |name: &str, form: Value| {
        let mut it = own(name);
        it["form"] = form;
        it
    };
    let mut borrows = with("Borrows", json!("String"));
    borrows["lifetimes"] = json!(1);
    let field = |ty: Value| json!({"name": "it", "ty": ty});
    let variant =
        |ty: Value| json!({"name": "It", "discriminant": 0, "fields": [field(ty)], "tuple": false});
    let api: crate::ir::Api = serde_json::from_value(json!({
        "crates": ["a"], "records": [], "enums": [], "functions": [],
        "objects": [
            with("Text", json!("String")),
            with("Texts", json!({"List": {"Object": 0}})),
            with("Tree", json!({"Enum": [variant(json!({"Option": {"Object": 4}})), variant(json!({"Object": 1}))]})),
            own("Lock"),
            with("Trees", json!({"List": {"Object": 2}})),
            with("Locks", json!({"Struct": [field(json!({"Option": {"Tuple": [{"Object": 0}, {"Object": 3}]}}))]})),
            borrows,
        ],
    }))
    .unwrap();
    let all: Vec<bool> = (0..api.objects.len()).map(|i| api.only_frees(i)).collect();
    assert_eq!(all, [true, true, true, false, true, false, false]);
}

/// Puts the item into this module of the library, and its functions.
fn inside(module: &str, item: &mut Value) {
    let path = item["path"].as_array_mut().unwrap();
    path.insert(1, json!(module));
    for it in item
        .get_mut("methods")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        inside(module, it);
    }
}

/// Each module has its own items by the names that its crate gives them, and what they share.
#[test]
fn a_library_of_crates_has_a_module_for_each() {
    let mut api: Value = serde_json::from_str(include_str!("waits.json")).unwrap();
    api["crates"] = json!(["waits", "other"]);
    for (kind, module) in [
        ("objects", "gates"),
        ("functions", "gates"),
        ("records", "other"),
        ("enums", "other"),
    ] {
        api[kind]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .for_each(|it| inside(module, it));
    }
    let library = Library {
        name: "both".into(),
        may_panic: false,
        api: serde_json::from_value(api).unwrap(),
        sources: Default::default(),
    };
    let made = files(&library).expect("a package");
    let text = |path: &str| made.iter().find(|it| it.0 == path).map(|it| it.1.as_str());
    for file in ["__init__.py", "__init__.pyi"] {
        let gates = text(&format!("both/gates/{file}")).expect("a module");
        for it in [
            "gates_Gate as Gate",
            "gates_live as live",
            "BorrowError as BorrowError",
        ] {
            assert!(gates.contains(&format!("from .. import {it}\n")), "{gates}");
        }
        assert!(!gates.contains("Ticket"), "{gates}");
        let other = text(&format!("both/other/{file}")).expect("a module");
        assert!(
            other.contains("from .. import other_Ticket as Ticket\n"),
            "{other}"
        );
    }
    assert!(text("both/waits/__init__.py").is_none());
}
