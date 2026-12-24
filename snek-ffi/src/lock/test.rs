//! What a change of a library breaks for its callers in C, and what it doesn't.

use super::*;
use crate::ir::{Access, Arg, Function, Int, Loan, Object, Param, Receiver, Traits, Type};

fn function(path: &[&str], params: &[Type], ok: Type) -> Function {
    Function {
        path: path.iter().map(|it| it.to_string()).collect(),
        docs: "Docs.".into(),
        receiver: None,
        params: (params.iter().enumerate())
            .map(|(n, ty)| Param {
                name: format!("p{n}"),
                ty: ty.clone(),
            })
            .collect(),
        ok,
        err: None,
        holds: false,
        total: true,
        no_foreign_callback: true,
        no_block: true,
        loans: vec![Loan::default()],
        access: Access::Call,
    }
}

/// A page with one method, and a function.
fn api() -> Api {
    let mut size = function(&["c", "Page", "size"], &[], Type::Int(Int::U64));
    size.receiver = Some(Receiver::Ref);
    let page = Object {
        path: vec!["c".into(), "Page".into()],
        docs: "Docs.".into(),
        sync: true,
        send: true,
        copy: false,
        lifetimes: 0,
        variants: Vec::new(),
        methods: vec![function(&["c", "Page", "new"], &[], Type::Object(0)), size],
        traits: Traits::default(),
    };
    Api {
        objects: vec![page],
        functions: vec![function(
            &["c", "sum"],
            &[Type::Int(Int::U32)],
            Type::Int(Int::U32),
        )],
        crates: vec!["c".into()],
        ..Api::default()
    }
}

/// What the change breaks, of a lock that went through its text.
fn breaks(change: impl FnOnce(&mut Api)) -> String {
    let text = Lock::new(&api(), "c").text().unwrap();
    let mut now = api();
    change(&mut now);
    let breaks = Lock::read(&text).unwrap().breaks(&Lock::new(&now, "c"));
    breaks.unwrap().join("\n")
}

#[test]
fn what_no_caller_sees() {
    assert_eq!(breaks(|_| {}), "");
    assert_eq!(breaks(|it| it.functions[0].docs = "Others.".into()), "");
    let more = function(&["c", "more"], &[], Type::Unit);
    assert_eq!(breaks(|it| it.functions.insert(0, more)), "");
    // No declaration has it, and a binding made anew reads it anew.
    assert_eq!(breaks(|it| it.functions[0].no_block = false), "");
}

#[test]
fn what_is_gone_or_changed() {
    assert!(breaks(|it| it.functions.clear()).contains("`c_sum` is gone"));
    let changed = breaks(|it| it.functions[0].params[0].ty = Type::Int(Int::U64));
    assert!(
        changed.contains("`c_sum` was")
            && changed.contains("uint32_t p0")
            && changed.contains("uint64_t p0"),
        "{changed}"
    );
    let failing = breaks(|it| {
        it.functions[0].err = Some(Type::Int(Int::U8));
        it.functions[0].loans.push(Loan::default());
    });
    assert!(failing.contains("`c_sum` was"), "{failing}");
}

#[test]
fn threads_that_a_handle_may_not_go_to() {
    assert_eq!(
        breaks(|it| it.objects[0].sync = false),
        "`c::Page` isn't `Sync` anymore"
    );
    let local = breaks(|it| {
        it.objects[0].sync = false;
        it.objects[0].send = false;
    });
    assert!(local.contains("`c::Page` isn't `Send` anymore"), "{local}");
}

/// The first function that returns a page which holds a borrow takes away the `_ref` functions of every page.
#[test]
fn a_new_function_that_changes_others() {
    let mut part = function(&["c", "Page", "part"], &[], Type::Object(0));
    part.receiver = Some(Receiver::Ref);
    let push = |part: Function| breaks(|it| it.objects[0].methods.push(part));
    assert_eq!(push(part.clone()), "");
    part.holds = true;
    part.loans[0].lenders.push(Arg::Receiver);
    let broken = push(part);
    assert!(broken.contains("`c_Page_as_ref` is gone"), "{broken}");
}

#[test]
fn other_rules() {
    let mut old = Lock::new(&api(), "c");
    old.rules = 0;
    let breaks = old.breaks(&Lock::new(&api(), "c")).unwrap();
    assert_eq!(
        breaks,
        ["the C ABI of everything: its rules were 0 and are 1"]
    );
}

#[test]
fn not_a_lock() {
    assert!(Lock::read("{}").is_err_and(|it| it.starts_with("api.json: ")));
}
