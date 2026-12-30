//! What the package has that no call of the replays shows, over `rattle/lent`.

use super::*;
use crate::ir::Api;

/// The Go of that crate once `change` has changed its API.
fn text(change: impl FnOnce(&mut Api)) -> Result<String> {
    let folder = std::path::Path::new("../rattle/lent");
    let mut library = crate::read(folder, crate::Caller::C).expect("a library");
    change(&mut library.api);
    Ok(files(&library)?.swap_remove(0).1)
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
        // Of any other, nothing would be marked.
        bytes.no_foreign_callback = true;
        method(api, "push").no_foreign_callback = true;
    })
    .expect("Go has it");
    let has = |it: &str| text.contains(it);
    assert!(has("#cgo noescape go_lent_Page_push\n"));
    assert!(has("#cgo nocallback go_lent_Page_bytes\n"));
    assert!(!has("#cgo noescape go_lent_Page_bytes\n"), "noescape");
    assert!(has("(c.o0, other.lender, 4)"), "{text}");
}

/// Go panics if a call that is marked `nocallback` calls back, and only heeds `noescape` beside that.
#[test]
fn only_what_never_calls_back_is_marked() {
    let marks = |is_leaf: bool, form: Form| {
        let text = text(|api| {
            without_callbacks(api);
            method(api, "push").no_foreign_callback = is_leaf;
            let page = api.objects.iter_mut().find(|it| it.path[1] == "Page");
            page.expect("a page").form = form;
        })
        .expect("Go has it");
        let marks = ["nocallback", "noescape"].map(|mark| {
            ["push", "free"].map(|it| text.contains(&format!("#cgo {mark} go_lent_Page_{it}\n")))
        });
        assert_eq!(marks[0], marks[1], "{text}");
        marks[0]
    };
    assert_eq!(marks(true, Form::Hidden), [true, false]);
    assert_eq!(marks(false, Form::Hidden), [false, false]);
    let plain = || Form::Struct(Vec::new());
    assert_eq!(marks(true, plain()), [true, true]);
    assert_eq!(marks(false, plain()), [false, true]);
}

#[test]
fn one_name_for_two() {
    let error = text(|api| {
        without_callbacks(api);
        let mut again = method(api, "new").clone();
        *again.path.last_mut().expect("a name") = "New".into();
        api.objects[0].methods.push(again);
    });
    let error = error.expect_err("two are one");
    assert_eq!(
        error,
        "`lent::Page::New`: lent::Page::new and lent::Page::New would both be `NewPage` in Go"
    );
}

#[test]
fn a_kept_consume_enters_its_lender() {
    let library = crate::read(std::path::Path::new("../rattle/kept"), crate::Caller::C).unwrap();
    let generated = files(&library).unwrap();
    let source = &generated[0].1;
    let (_, sum) = source.split_once("func Sum(").expect("Sum");
    let body = sum.split_once("\n}\n").expect("Sum body").0;
    assert!(
        body.contains("if keeps := reader.h.keeps_(); keeps != nil && keeps.enter_() == nil"),
        "{body}"
    );
    assert!(body.contains("defer keeps.leave_()"), "{body}");
    assert!(
        !source.contains("#cgo nocallback go_kept_sum\n"),
        "a call that consumes a kept borrow cannot be marked nocallback"
    );
}

/// Only a library with such functions has what they share, and that takes two names.
#[test]
fn calls_with_a_context() {
    let paths = |name: &str| {
        let folder = format!("../rattle/{name}");
        let library = crate::read(std::path::Path::new(&folder), crate::Caller::C).unwrap();
        let files = files(&library).unwrap();
        files.into_iter().map(|it| it.0).collect::<Vec<_>>()
    };
    assert!(paths("kept").contains(&"go/kept/snek_tasks.go".to_string()));
    assert!(!paths("slab").iter().any(|it| it.ends_with("snek_tasks.go")));

    let error = text(|api| {
        without_callbacks(api);
        let mut close = api.functions[0].clone();
        close.path = vec!["lent".into(), "close".into()];
        api.functions.push(close);
    });
    let error = error.expect_err("two are one");
    assert!(error.contains("would both be `Close` in Go"), "{error}");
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
