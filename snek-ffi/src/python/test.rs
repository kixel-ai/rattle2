use super::{Paths, files};
use crate::Library;
use serde_json::{Value, json};

/// What the hand-written `waits` is refused for with the item at `at` renamed to `name`.
fn renamed(at: &str, name: &str) -> String {
    let mut api: Value = serde_json::from_str(include_str!("../../waits/api.json")).unwrap();
    let path = api.pointer_mut(at).unwrap().as_array_mut().unwrap();
    *path.last_mut().unwrap() = json!(name);
    let library = Library {
        name: "waits".into(),
        may_panic: false,
        api: serde_json::from_value(api).unwrap(),
        sources: Default::default(),
    };
    let paths = Paths {
        runtime: String::new(),
        crates: String::new(),
    };
    files(&library, &paths).err().unwrap_or_default()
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

#[test]
fn a_library_of_crates_has_local_modules_and_class_aliases() {
    let mut api: Value = serde_json::from_str(include_str!("../../waits/api.json")).unwrap();
    api["crates"] = json!(["waits", "other"]);
    let library = Library {
        name: "waits".into(),
        may_panic: false,
        api: serde_json::from_value(api).unwrap(),
        sources: Default::default(),
    };
    let paths = Paths {
        runtime: String::new(),
        crates: String::new(),
    };
    let made = files(&library, &paths).expect("multi-crate Python package");
    let waits = made
        .iter()
        .find(|(path, _)| path == "waits/waits/__init__.py")
        .map(|(_, text)| text)
        .expect("crate-local module");
    assert!(waits.contains("from .._native import waits_Gate as Gate"));
    assert!(waits.contains("from .._native import waits_live as live"));
    assert!(
        made.iter()
            .any(|(path, _)| path == "waits/other/__init__.pyi")
    );
}
