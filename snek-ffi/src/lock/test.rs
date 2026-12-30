//! What a change of a library breaks for its callers in C, and what it doesn't.

use super::*;
use crate::ir::{
    Access, AsyncFunction, Closure, Form, Function, Int, Mutability, Object, Param, Receiver, Type,
};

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
        rebuilds: false,
        total: true,
        no_foreign_callback: true,
        no_block: true,
        loans: vec![None],
        access: Access::Call,
    }
}

/// A page with one method, and a function.
fn api() -> Api {
    let pages = Type::Ref(Mutability::Not, Box::new(Type::Slice(0)));
    let mut size = function(&["c", "Page", "size"], &[pages], Type::Int(Int::U64));
    size.receiver = Some(Receiver::Ref);
    let page = Object {
        path: vec!["c".into(), "Page".into()],
        docs: "Docs.".into(),
        form: Form::Hidden,
        sync: true,
        lifetimes: 0,
        methods: vec![function(&["c", "Page", "new"], &[], Type::Object(0)), size],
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
        it.functions[0].loans.push(None);
    });
    assert!(failing.contains("`c_sum` was"), "{failing}");
}

/// C declares each of these as before.
#[test]
fn what_c_does_not_show() {
    let maybe = |ty: Type| Type::Option(Box::new(ty));
    let made = breaks(|it| it.objects[0].methods[0].ok = maybe(Type::Object(0)));
    assert!(
        made.starts_with("`c::Page::new` had the types") && made.contains("c::Page\""),
        "{made}"
    );
}

/// A new type takes the number of an old one.
#[test]
fn types_with_other_numbers() {
    let moved = breaks(|it| {
        let mut other = it.objects[0].clone();
        other.path[1] = "Other".into();
        other.methods.clear();
        it.objects.insert(0, other);
        it.objects[1].methods[0].ok = Type::Object(1);
        let pages = Type::Ref(Mutability::Not, Box::new(Type::Slice(1)));
        it.objects[1].methods[1].params[0].ty = pages;
    });
    assert_eq!(moved, "");
}

#[test]
fn a_handle_that_one_call_at_a_time_uses() {
    assert_eq!(
        breaks(|it| it.objects[0].sync = false),
        "`c::Page` isn't `Sync` anymore"
    );
}

#[test]
fn other_rules() {
    let mut old = Lock::new(&api(), "c");
    old.rules = 0;
    let breaks = old.breaks(&Lock::new(&api(), "c")).unwrap();
    assert_eq!(
        breaks,
        ["the C ABI of everything: its rules were 0 and are 4"]
    );
}

#[test]
fn a_changed_discriminant_before_another_enum() {
    let mut old = api();
    for name in ["First", "Last"] {
        old.enums.push(crate::ir::Enum {
            path: vec!["c".into(), name.into()],
            docs: String::new(),
            variants: vec![crate::ir::Variant {
                name: "Only".into(),
                docs: String::new(),
                discriminant: 0,
                fields: Vec::new(),
                tuple: false,
            }],
            methods: Vec::new(),
            is_kind: false,
        });
    }
    let mut now = old.clone();
    now.enums[0].variants[0].discriminant = 1;
    let changes = Lock::new(&old, "c").breaks(&Lock::new(&now, "c")).unwrap();
    assert_eq!(changes.len(), 1);
    assert!(changes[0].starts_with("`c_First` was"), "{changes:?}");
}

/// `sum`, which a task can run too.
fn with_task(api: &mut Api) {
    let u32 = Type::Option(Box::new(Type::Int(Int::U32)));
    api.async_functions = vec![AsyncFunction {
        function: api.functions[0].clone(),
        callback: Closure {
            is_mut: false,
            params: vec![Type::Bool, Type::Bool, u32],
            ok: Type::Unit,
            err: None,
        },
    }];
}

#[test]
fn a_task_of_a_call() {
    assert_eq!(breaks(with_task), "");
    let mut old = api();
    with_task(&mut old);
    let text = Lock::new(&old, "c").text().unwrap();
    let old = Lock::read(&text).unwrap();
    let gone = old.breaks(&Lock::new(&api(), "c")).unwrap().join("\n");
    for name in [
        "c_sum_async",
        "c_sum_async_callback",
        "c_task_cancel",
        "c_shutdown",
    ] {
        assert!(gone.contains(&format!("`{name}` is gone")), "{gone}");
    }
}

#[test]
fn not_a_lock() {
    assert!(Lock::read("{}").is_err_and(|it| it.starts_with("api.json: ")));
}

#[test]
fn additions_are_reported_separately_from_breaks() {
    let mut now = api();
    now.functions.push(function(&["c", "new"], &[], Type::Unit));
    let changes = Lock::new(&api(), "c")
        .changes(&Lock::new(&now, "c"))
        .unwrap();
    assert!(changes.breaks.is_empty());
    assert!(changes.additions.iter().any(|it| it.contains("c_new")));
}
