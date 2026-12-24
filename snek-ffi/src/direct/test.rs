use super::Direct;
use crate::ir::Api;
use serde_json::{Value, json};

/// What is refused of the hand-written `waits` with this change.
fn refused(change: impl FnOnce(&mut Value)) -> String {
    let mut api: Value = serde_json::from_str(include_str!("../../waits/api.json")).unwrap();
    change(&mut api);
    let api: Api = serde_json::from_value(api).unwrap();
    Direct { api: &api }.check().err().unwrap_or_default()
}

/// With this type for what `live` takes or returns, or an error of its own.
fn of_live(part: &str, ty: Value) -> String {
    refused(|api| {
        let live = &mut api["functions"][0];
        match part {
            "params" => live["params"] = json!([{ "name": "it", "ty": ty }]),
            part => live[part] = ty,
        }
    })
}

#[test]
fn it_takes_the_library_as_it_is() {
    assert_eq!(refused(|_| ()), "");
}

#[test]
fn each_type_that_it_lacks_is_refused_by_name() {
    for (ty, why) in [
        (json!("F64"), "a float"),
        (json!("U128"), "an integer of 128 bits"),
        (json!({ "Array": 16 }), "an array"),
        (json!({ "Option": { "Option": "Bool" } }), "an `Option`"),
        (json!({ "Tuple": ["F32"] }), "a float"),
    ] {
        for part in ["params", "ok"] {
            let error = of_live(part, ty.clone());
            let at = if part == "ok" { "result" } else { "it" };
            assert!(
                error.starts_with(&format!("waits::live's {at}: ")),
                "{error}"
            );
            assert!(error.contains(why), "{ty} as {part}: {error}");
        }
    }
    let error = of_live("params", json!({ "Ref": ["Mut", "Slice"] }));
    assert!(
        error.contains("a `&mut` of what isn't an object"),
        "{error}"
    );
    let error = of_live("err", json!("String"));
    assert!(
        error.contains("waits::live's error: it has no name"),
        "{error}"
    );
}

#[test]
fn each_object_that_it_lacks_is_refused_by_name() {
    let of = |key: &'static str, value: Value| refused(|api| api["objects"][1][key] = value);
    assert!(of("send", json!(false)).starts_with("waits::Guest: it isn't `Send`"));
    assert!(of("lifetimes", json!(1)).starts_with("waits::Guest: it has a lifetime"));
    let error = refused(|api| api["functions"][0]["holds"] = json!(true));
    assert!(
        error.contains("waits::live's result: it is an object that borrows"),
        "{error}"
    );
    for ty in [json!("Slice"), json!("Str"), json!({ "Object": 1 })] {
        let error = of_live("ok", json!({ "Ref": ["Not", ty] }));
        assert!(
            error.contains("waits::live's result: it is a borrow that no view can hold"),
            "{error}"
        );
    }
}
