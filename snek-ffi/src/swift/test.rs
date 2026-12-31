use super::*;
use crate::ir::{Access, Api, Function, Object, Receiver, Type};

fn move_failure_library() -> crate::Library {
    crate::Library {
        name: "c".into(),
        api: Api {
            objects: vec![Object {
                path: vec!["c".into(), "Page".into()],
                docs: String::new(),
                form: crate::ir::Form::Hidden,
                sync: false,
                lifetimes: 0,
                methods: vec![Function {
                    path: vec!["c".into(), "Page".into(), "fail".into()],
                    docs: String::new(),
                    receiver: Some(Receiver::Owned),
                    params: Vec::new(),
                    ok: Type::Unit,
                    err: None,
                    holds: false,
                    rebuilds: false,
                    total: true,
                    no_foreign_callback: true,
                    no_block: true,
                    loans: vec![None],
                    access: Access::Call,
                }],
            }],
            crates: vec!["c".into()],
            ..Api::default()
        },
        sources: Default::default(),
    }
}

#[test]
fn emits_per_type_move_failure_without_generic_runtime_class() {
    let source = &files(&move_failure_library()).unwrap()[0].1;
    assert!(source.contains("public final class PageMoveFailure"));
    assert!(!source.contains("MoveFailure<"));
    assert!(source.contains("throw PageMoveFailure("));
}

#[test]
fn refuses_move_failure_name_collisions() {
    let mut library = move_failure_library();
    library.api.records.push(crate::ir::Record {
        path: vec!["c".into(), "PageMoveFailure".into()],
        docs: String::new(),
        fields: Vec::new(),
        tuple: false,
        methods: Vec::new(),
        opaque: Some(crate::ir::Opaque { size: 1, align: 1 }),
    });
    let error = files(&library).unwrap_err();
    assert_eq!(error, "two declarations of `PageMoveFailure` in Swift");
}

#[test]
fn refuses_move_failure_function_collisions() {
    let mut library = move_failure_library();
    library.api.functions.push(crate::ir::Function {
        path: vec!["c".into(), "PageMoveFailure".into()],
        docs: String::new(),
        receiver: None,
        params: Vec::new(),
        ok: Type::Unit,
        err: None,
        holds: false,
        rebuilds: false,
        total: true,
        no_foreign_callback: true,
        no_block: true,
        loans: vec![None],
        access: Access::Call,
    });
    let error = files(&library).unwrap_err();
    assert_eq!(error, "two declarations of `PageMoveFailure` in Swift");
}

#[test]
fn omits_move_failure_for_plain_calls() {
    let mut library = move_failure_library();
    library.api.objects[0].methods[0].receiver = Some(Receiver::Ref);
    library.api.functions.push(crate::ir::Function {
        path: vec!["c".into(), "plain".into()],
        docs: String::new(),
        receiver: None,
        params: Vec::new(),
        ok: Type::Unit,
        err: None,
        holds: false,
        rebuilds: false,
        total: true,
        no_foreign_callback: true,
        no_block: true,
        loans: vec![None],
        access: Access::Call,
    });
    let source = &files(&library).unwrap()[0].1;
    assert!(!source.contains("MoveFailure"));
}

#[test]
fn refuses_unsupported_fields_by_name() {
    let library = crate::read(std::path::Path::new("../rattle/lent"), crate::Caller::C).unwrap();
    let error = files(&library).unwrap_err();
    assert!(
        error.contains("Scale") && error.contains("factor") && error.contains("F32"),
        "{error}"
    );
}

#[test]
fn refuses_to_return_a_view_of_swift_memory_as_a_foreign_borrow() {
    let mut library =
        crate::read(std::path::Path::new("../rattle/slab"), crate::Caller::C).unwrap();
    let function = &mut library.api.functions[0];
    function.ok = function.params[0].ty.clone();
    function.loans = vec![Some(Arg::Param(0))];
    let name = function.name().to_owned();
    let error = files(&library).unwrap_err();
    assert!(
        error.contains(&name) && error.contains("borrow returned from a Swift Span"),
        "{error}"
    );
}

#[test]
fn a_value_that_borrows_retains_its_lender() {
    let library = crate::read(std::path::Path::new("../rattle/kept"), crate::Caller::C).unwrap();
    let source = &files(&library).unwrap()[0].1;
    let body = |name: &str| {
        let (_, rest) = source.split_once(&format!("func `{name}`(")).unwrap();
        rest.split_once("\n}\n").unwrap().0
    };
    for (name, expected) in [
        ("reader", "return Reader(v0!, keeps: self.owner)"),
        ("over", "return Reader(v0!, keeps: arg_bytes.owner)"),
        ("label", "return Label(v0!, keeps: arg_bytes.owner)"),
        ("new_blank", "return Label(v0!, keeps: nil)"),
        // What it lends is of its lender, and stays without it.
        (
            "rest",
            "return BytesRef(v0, self.owner.keeps ?? self.owner)",
        ),
    ] {
        assert!(body(name).contains(expected), "{}", body(name));
    }
    assert!(source.contains("return Label(v0!, keeps: self.owner.keeps)"));
    // A `BytesRef` may be of Swift's own memory, which a call can't keep.
    assert!(body("over").starts_with("_ arg_bytes: borrowing Bytes"));
}

#[test]
fn asynchronous_calls() {
    let read = |name: &str| {
        let folder = format!("../rattle/{name}");
        crate::read(std::path::Path::new(&folder), crate::Caller::C).unwrap()
    };
    assert!(!files(&read("slab")).unwrap()[0].1.contains("AsyncCall"));
    let mut library = read("kept");
    let source = files(&library).unwrap().swap_remove(0).1;
    // Only a call that takes a handle can be refused.
    for start in [
        "let call = start_doubled_async(arg_number)",
        "let call = try start_routed_async(consume arg_page, arg_success)",
        "let call = try start_either_async(arg_one, arg_other, arg_first)",
    ] {
        assert!(source.contains(start), "{source}");
    }
    for name in ["AsyncCall", "dispatching", "start_routed_async"] {
        let mut other = library.api.functions[0].clone();
        *other.path.last_mut().unwrap() = name.into();
        library.api.functions.push(other);
        let error = files(&library).unwrap_err();
        assert_eq!(error, format!("two declarations of `{name}` in Swift"));
        library.api.functions.pop();
    }
}
