use super::{Paths, files};
use crate::Library;
use serde_json::{Value, json};

/// What the hand-written `waits` is refused for with an enum `Way` that has the method `len`, and a variant with this field.
fn with_field(name: &str) -> String {
    let mut api: Value = serde_json::from_str(include_str!("../../waits/api.json")).unwrap();
    let mut method = api["records"][0]["methods"][0].clone();
    method["path"] = json!(["waits", "Way", "len"]);
    api["enums"] = json!([{
        "path": ["waits", "Way"],
        "variants": [{ "name": "Far", "discriminant": 0, "tuple": false, "fields": [{ "name": name, "ty": "Bool" }] }],
        "methods": [method],
        "traits": api["records"][0]["traits"],
    }]);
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

#[test]
fn a_field_that_a_method_would_hide_is_refused() {
    assert_eq!(with_field("size"), "");
    let error = with_field("len");
    assert!(
        error.contains("waits::Way and its variant Far both have a len"),
        "{error}"
    );
}
