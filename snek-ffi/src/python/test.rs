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
        api: serde_json::from_value(api).unwrap(),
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
