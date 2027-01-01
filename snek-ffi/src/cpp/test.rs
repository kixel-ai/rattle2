//! Names that no crate which the replays call has.

use super::*;
use crate::ir::{Api, Enum, Field, Int, Opaque, Param, Record, Type, Variant};
use std::process::Command;

/// The C++ header of `rattle/lent` once `change` has changed its API, and once a compiler took it.
fn text(test: &str, change: impl FnOnce(&mut Api)) -> String {
    let folder = std::path::Path::new("../rattle/lent");
    let mut library = crate::read(folder, crate::Caller::C).expect("a library");
    change(&mut library.api);
    let folder = std::env::temp_dir().join(format!("snek-ffi-{}-{test}", std::process::id()));
    let all = crate::files(&library).expect("C").into_iter();
    for (path, text) in all.chain(files(&library).expect("C++")) {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    }
    let header = folder.join("include/lent.hpp");
    let compiled = Command::new("c++")
        .args(["-std=c++23", "-fsyntax-only", "-Wall", "-x", "c++", "-I"])
        .args([&folder.join("include"), &header])
        .output()
        .expect("a C++ compiler");
    let text = std::fs::read_to_string(header).expect("a header");
    std::fs::remove_dir_all(folder).expect("to remove it");
    let errors = String::from_utf8_lossy(&compiled.stderr);
    assert!(compiled.status.success(), "{errors}");
    text
}

#[track_caller]
fn has(text: &str, line: &str) {
    assert!(text.contains(line), "{line} isn't in {text}");
}

/// A method that C++ has no name for, or that would hide what every class has, gets another, and calls the C function of its own.
#[test]
fn methods_like_members() {
    let text = text("methods", |api| {
        let methods = &mut api.objects[0].methods;
        let push = methods.iter().find(|it| it.name() == "push").expect("push");
        let mut push = push.clone();
        for name in ["c_raw", "handle", "Page", "delete", "ptr"] {
            push.path[2] = name.into();
            methods.push(push.clone());
        }
    });
    for it in ["c_raw_", "handle", "Page_", "delete_", "ptr"] {
        has(&text, &format!("\tvoid {it}(uint8_t byte);"));
    }
    has(&text, "::lent_Page_c_raw(this->c_raw(), byte)");
}

/// A parameter hides neither a variable of the body nor a member that it calls.
#[test]
fn parameters_like_what_a_body_uses() {
    let names = [
        "c_out0", "c_status", "c_raw", "class", "raw", "as_ref", "lent", "snek", "std",
    ];
    let all = names.map(|it| Param {
        name: it.to_string(),
        ty: Type::Int(Int::U64),
    });
    let text = text("parameters", |api| {
        let methods = api.objects.iter_mut().flat_map(|it| &mut it.methods);
        for it in methods.filter(|it| it.access == Access::Call) {
            it.params.extend(all.clone());
        }
    });
    has(
        &text,
        "uint64_t c_out0_, uint64_t c_status_, uint64_t c_raw_, uint64_t class_, uint64_t raw,",
    );
}

/// An opted-in async export has a C++ task owner, dispatcher helpers and the callback ABI.
#[test]
fn async_exports_compile_as_raii_tasks() {
    let text = text("async", |api| {
        assert_eq!(api.async_functions.len(), 3);
    });
    has(&text, "class task {");
    has(&text, "inline void set_dispatcher(");
    has(&text, "[[nodiscard]] inline task");
    has(&text, "auto c_status = ::lent_taken_async(");
}

#[test]
fn callback_fallback_follows_constructed_value() {
    let opaque = Type::Record(0);
    let api = Api {
        records: vec![Record {
            path: vec!["test".into(), "Opaque".into()],
            docs: String::new(),
            fields: Vec::new(),
            tuple: false,
            methods: Vec::new(),
            opaque: Some(Opaque { size: 8, align: 8 }),
        }],
        enums: vec![Enum {
            path: vec!["test".into(), "First".into()],
            docs: String::new(),
            variants: vec![Variant {
                name: "First".into(),
                docs: String::new(),
                discriminant: 0,
                fields: vec![Field {
                    name: "opaque".into(),
                    docs: String::new(),
                    ty: opaque.clone(),
                }],
                tuple: false,
            }],
            methods: Vec::new(),
            is_kind: false,
        }],
        ..Api::default()
    };
    assert!(contains_unconstructible_fallback(&api, &opaque));
    assert!(contains_unconstructible_fallback(
        &api,
        &Type::Tuple(vec![Type::Int(Int::U8), opaque.clone()])
    ));
    assert!(contains_unconstructible_fallback(&api, &Type::Enum(0)));
    assert!(!contains_unconstructible_fallback(
        &api,
        &Type::Option(Box::new(opaque.clone()))
    ));
    assert!(!contains_unconstructible_fallback(
        &api,
        &Type::Result(Box::new(opaque), Box::new(Type::Int(Int::U8)))
    ));
}
