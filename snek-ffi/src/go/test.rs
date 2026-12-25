//! What the package has that no call of the replays shows, over the library written by hand.

use super::*;
use crate::ir::Api;

/// The Go of that library once `change` has changed its API.
fn text(change: impl FnOnce(&mut Api)) -> Result<String> {
    let mut api: Api =
        serde_json::from_str(include_str!("../../replay/lent.json")).expect("an API");
    change(&mut api);
    let name = "lent".into();
    Ok(files(&crate::Library {
        name,
        may_panic: false,
        api,
        sources: Default::default(),
    })?
    .swap_remove(0)
    .1)
}

fn method<'a>(api: &'a mut Api, name: &str) -> &'a mut Function {
    let mut all = api.objects.iter_mut().flat_map(|it| &mut it.methods);
    all.find(|it| it.name() == name).expect(name)
}

fn without_callbacks(api: &mut Api) {
    let has = |it: &Function| (it.params.iter()).any(|it| matches!(it.ty.base(), Type::Closure(_)));
    api.functions.retain(|it| !has(it));
    for it in &mut api.objects {
        it.methods.retain(|it| !has(it));
    }
}

#[test]
fn a_callback() {
    let error = text(|_| {}).expect_err("Go has none");
    assert_eq!(
        error,
        "`lent::Tally::add`: Go has no binding for a callback yet"
    );
}

/// cgo may keep an argument on Go's stack, where a borrow of it that comes back must not lead.
#[test]
fn a_borrow_of_what_go_has() {
    let text = text(|api| {
        without_callbacks(api);
        let list = api
            .objects
            .iter()
            .position(|it| it.form.is_bytes())
            .expect("bytes");
        let lent = Type::Ref(Mutability::Not, Box::new(Type::Slice(list)));
        let bytes = method(api, "bytes");
        bytes.params = ["one", "other"]
            .map(|it| crate::ir::Param {
                name: it.into(),
                ty: lent.clone(),
            })
            .to_vec();
        bytes.loans = vec![Some(Arg::Param(1))];
    })
    .expect("Go has it");
    let has = |it: &str| text.contains(it);
    assert!(has("#cgo noescape go_lent_Page_push\n"));
    assert!(!has("#cgo noescape go_lent_Page_bytes\n"), "noescape");
    assert!(has("(c.o0, other.lender)"), "{text}");
}

#[test]
fn one_name_for_two() {
    let error = text(|api| {
        without_callbacks(api);
        let methods = &mut api.objects[0].methods;
        let mut again = methods[0].clone();
        *again.path.last_mut().expect("a name") = "New".into();
        methods.push(again);
    });
    let error = error.expect_err("two are one");
    assert_eq!(
        error,
        "`lent::Page::New`: lent::Page::new and lent::Page::New would both be `NewPage` in Go"
    );
}

/// A parameter hides nothing that a body uses, and a method no field.
#[test]
fn names() {
    assert_eq!(
        ["type", "int8", "frame_start", "int", "c", "out"].map(local),
        [
            "typeArg",
            "int8Arg",
            "frameStart",
            "intArg",
            "cArg",
            "outArg"
        ]
    );
    let text = text(|api| {
        without_callbacks(api);
        let new = method(api, "new").clone();
        let record = &mut api.records[0];
        record.opaque = None;
        record.fields = vec![Field {
            name: "size".into(),
            docs: String::new(),
            ty: Type::Bool,
        }];
        record.methods.push(Function {
            path: vec!["lent".into(), "Mark".into(), "size".into()],
            receiver: Some(Receiver::Ref),
            params: Vec::new(),
            ok: Type::Bool,
            loans: vec![None],
            ..new
        });
    })
    .expect("Go has it");
    assert!(
        text.contains("func (self Mark) Size_() (out bool)"),
        "{text}"
    );
}
