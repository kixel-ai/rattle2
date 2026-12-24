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
        "its result borrows from `self`, which isn't `Sync`",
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
        let (lender, strict) = (Some(Arg::Receiver), false);
        assert!(it.holds && it.loans == [Loan { lender, strict }], "{it:?}");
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
    // The page may drop with the last that borrows it.
    assert!(!facts("Tail<'_>", &[], "()"));
    assert!(!facts("", &["Tail<'_>"], "()"));
    assert!(facts("", &["Vec<Word<'_>>"], "()"));
}

#[test]
fn what_a_result_borrows() {
    let lender = |receiver: &str, params: &[&str], result: &str| {
        let it = collected(receiver, params, result).unwrap_or_else(|error| panic!("{error}"));
        it.loans[0].lender
    };
    let [own, param] = [Arg::Receiver, Arg::Param(0)].map(Some);
    // One without a name is of `self`.
    assert_eq!(lender("&Page", &["&[u8]"], "&[u8]"), own);
    assert_eq!(lender("&Page", &["&'a [u8]"], "&'a [u8]"), param);
    // Or else of the only argument that has one.
    assert_eq!(lender("", &["&[u8]"], "&[u8]"), param);
    assert_eq!(lender("", &["&[u8]"], "&'static [u8]"), Some(Arg::Static));
    assert_eq!(lender("", &["&[u8]"], "Vec<u8>"), None);
    // What only one call at a time uses can lend a part of it.
    assert_eq!(lender("&Cell", &[], "&[u8]"), own);
    assert_eq!(lender("&mut Page", &[], "&mut [u8]"), own);
}

/// No crate of ours needs these shapes, so the runtime has nothing for them.
#[test]
fn borrows_that_no_crate_needs() {
    let both = "its result borrows from both `self` and `p0`";
    for result in [
        "&'a [u8]",
        "&'a Page",
        "Option<&'a str>",
        "Tail<'a>",
        "Result<u8, &'a [u8]>",
    ] {
        refuses("&'a Page", &["&'a [u8]"], result, both);
    }
    // Each of several may be of another.
    collected("", &["&'a Page", "&'b Page"], "(&'a [u8], &'b [u8])")
        .unwrap_or_else(|error| panic!("{error}"));
    for (receiver, result) in [
        ("&'b Tail<'a>", "&'b Tail<'a>"),
        ("&'a Page", "&'a Tail<'a>"),
        ("&'a Page", "Option<&'a Word<'a>>"),
    ] {
        refuses(receiver, &[], result, ", which borrows itself");
    }
    refuses(
        "&'a Tail<'a>",
        &[],
        "Tail<'a>",
        "its result borrows from `self`, which borrows itself",
    );
    refuses("&Page", &[], "&Cell", "it borrows Cell, which isn't `Sync`");
    for result in ["&mut Page", "Option<&mut Page>"] {
        refuses("&mut Page", &[], result, "it borrows Page as a `&mut`");
    }
    collected("&mut Page", &[], "(&mut Mark, &mut [Mark])")
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn a_value_that_stays_on_one_thread() {
    let made = api::Api {
        functions: Vec::new(),
        types: vec![opaque("Local", "unsent")],
        conversions: Vec::new(),
    };
    let refused = convert("c", &made, &HashMap::new()).err();
    assert!(
        refused.is_some_and(|it| it.contains("the type Local: it isn't `Send`")),
        "no thread of its own"
    );
}
