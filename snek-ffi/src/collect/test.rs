//! What has no C form and is refused by name, and which facts the glue takes away. The replay checks what crosses.

use super::*;
use crate::ir::Loan;
use std::rc::Rc;

/// A type that C only has a handle of, with these marks.
fn opaque(name: &str, marks: &str) -> Named {
    let has = |mark: &str| marks.split(' ').any(|it| it == mark);
    let is_borrowing = has("borrows");
    Named {
        path: format!("c::{name}"),
        name: name.into(),
        docs: Vec::new(),
        variant_docs: Vec::new(),
        lifetimes: is_borrowing.then(|| "'a".to_string()).into_iter().collect(),
        kind: Rc::new(Kind::Opaque(None)),
        is_enum: false,
        numbers: Vec::new(),
        is_copy: has("copy"),
        is_send: !has("unsent"),
        is_sync: !has("unsent") && !has("unsync"),
        dense: None,
    }
}

fn types() -> Vec<Named> {
    vec![
        opaque("Page", ""),
        opaque("Cell", "unsync"),
        opaque("Local", "unsent"),
        opaque("Tail", "borrows"),
        opaque("Word", "borrows copy"),
        opaque("Mark", "copy"),
    ]
}

#[test]
fn a_struct_without_fields() {
    let mut empty = opaque("Empty", "copy");
    empty.kind = Rc::new(Kind::Value(api::Value {
        variants: vec![(String::new(), Form::Unit, Vec::new())],
        order: None,
        traits: api::Traits {
            clone: true,
            debug: true,
            partial_eq: true,
            eq: true,
        },
    }));
    let made = api::Api {
        functions: Vec::new(),
        types: vec![empty],
        conversions: Vec::new(),
    };
    let refused = convert("c", &made, &HashMap::new()).err();
    assert!(
        refused.is_some_and(|it| it.contains("`Empty` has no fields")),
        "C has no such struct"
    );
}

/// The C form of one function, `on TYPE RECEIVER; NAME: TYPE, ...; RESULT`, whose MIR never waits.
fn collected(receiver: &str, params: &[&str], result: &str) -> Result<Function> {
    let read = |text: &str| Surface::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"));
    let receiver = (!receiver.is_empty()).then(|| read(receiver));
    let owner = receiver.as_ref().map(|it| match it {
        Surface::Reference { target, .. } => (**target).clone(),
        it => it.clone(),
    });
    let made = api::Api {
        functions: vec![api::Function {
            path: "c::f".into(),
            name: "f".into(),
            docs: Vec::new(),
            owner,
            receiver,
            parameters: (params.iter().enumerate())
                .map(|(n, it)| (format!("p{n}"), read(it)))
                .collect(),
            result: read(result),
            is_total: true,
        }],
        types: types(),
        conversions: Vec::new(),
    };
    let yes = Leaf {
        no_foreign_callback: true,
        no_block: true,
    };
    let api = convert("c", &made, &HashMap::from([("c::f", yes)]))?;
    let mut all = api.all().map(|(_, it)| it.clone());
    all.next().ok_or("no function".into())
}

#[track_caller]
fn refuses(receiver: &str, params: &[&str], result: &str, why: &str) {
    match collected(receiver, params, result) {
        Ok(it) => panic!("{it:?}"),
        Err(error) => assert!(error.contains(why), "{error}"),
    }
}

#[test]
fn what_c_has_no_form_of() {
    refuses("", &["()"], "()", "C has no `()` to pass");
    refuses("", &["Vec<()>"], "()", "C has no value for a `()` in it");
    refuses(
        "",
        &["Vec<&[u8]>"],
        "()",
        "it has a reference inside another type",
    );
    refuses(
        "",
        &["Option<&mut Vec<u8>>"],
        "()",
        "C has no optional `&mut` of a value",
    );
    refuses(
        "",
        &["Vec<Local>"],
        "()",
        "it has Local, which isn't `Send`, inside another type",
    );
    refuses(
        "",
        &["&[Page]"],
        "()",
        "it borrows what holds Page, which isn't `Copy`",
    );
    refuses(
        "",
        &["Vec<Tail<'_>>"],
        "()",
        "it has Tail, which borrows, inside another type",
    );
    refuses(
        "",
        &["&mut (dyn FnMut(Page) + Unconditional + Drop)"],
        "()",
        "its callback takes or gives",
    );
    refuses(
        "",
        &["Missing"],
        "()",
        "Missing isn't one of the crate's types",
    );
    refuses("", &["Tail"], "()", "`Tail` hides its lifetime");
}

#[test]
fn borrows_that_no_handle_can_keep() {
    refuses(
        "&'a Page",
        &[],
        "(Tail<'a>, u8)",
        "its result has a type that borrows inside another",
    );
    refuses(
        "&'a Page",
        &[],
        "Vec<Tail<'a>>",
        "its result has a type that borrows inside another",
    );
    refuses(
        "&'a mut Page",
        &[],
        "Tail<'a>",
        "its result borrows from `self`, which it has as a `&mut`",
    );
    refuses(
        "&'a Cell",
        &[],
        "Tail<'a>",
        "its result borrows from `self`, which isn't `Send` and `Sync`",
    );
    refuses(
        "",
        &["Tail<'a>"],
        "Tail<'a>",
        "its result borrows from `p0`, which isn't a reference",
    );
}

#[test]
fn what_an_option_of_a_borrow_holds() {
    for result in [
        "Tail<'a>",
        "Option<Tail<'a>>",
        "Word<'a>",
        "Option<Word<'a>>",
    ] {
        let it = collected("&'a Page", &["u32"], result).unwrap_or_else(|error| panic!("{error}"));
        let lenders = vec![Arg::Receiver];
        let strict = false;
        assert!(it.holds && it.loans == [Loan { lenders, strict }], "{it:?}");
    }
}

/// The glue may run a `Drop` that the walk of the function's own MIR never sees, and that may wait.
#[test]
fn what_the_glue_drops() {
    let facts = |receiver: &str, params: &[&str], result: &str| {
        let it = collected(receiver, params, result).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(it.no_block, it.no_foreign_callback);
        it.no_block
    };
    assert!(facts("&Page", &["u32"], "u32"));
    assert!(facts("Page", &["Page", "Vec<Mark>"], "Page"));
    assert!(facts("&Cell", &[], "()"));
    assert!(facts("&Tail<'_>", &["&Word<'_>"], "()"));
    // Other threads may have left values for this one to drop.
    assert!(!facts("&Local", &[], "()"));
    assert!(!facts("", &["u32"], "Local"));
    assert!(!facts("", &["&Local"], "()"));
    assert!(!facts("", &["Option<Local>"], "()"));
    // The page may drop with the last that borrows it.
    assert!(!facts("Tail<'_>", &[], "()"));
    assert!(!facts("", &["Tail<'_>"], "()"));
    assert!(facts("", &["Vec<Word<'_>>"], "()"));
}

#[test]
fn a_result_of_either() {
    let lenders = |receiver: &str, params: &[&str], result: &str| {
        let it = collected(receiver, params, result).unwrap_or_else(|error| panic!("{error}"));
        it.loans[0].lenders.clone()
    };
    let both = [Arg::Receiver, Arg::Param(0)];
    assert_eq!(lenders("&'a Page", &["&'a [u8]"], "&'a [u8]"), both);
    // One without a name is of `self`.
    assert_eq!(lenders("&Page", &["&[u8]"], "&[u8]"), both[..1]);
    assert_eq!(lenders("&Page", &["&'a [u8]"], "&'a [u8]"), both[1..]);
    // Or else of the only argument that has one.
    assert_eq!(lenders("", &["&[u8]"], "&[u8]"), both[1..]);
    assert_eq!(lenders("", &["&[u8]"], "&'static [u8]"), [Arg::Static]);
}
