//! Names that no crate which the replays call has.

use super::*;
use crate::ir::{Api, Enum, Field, Int, Opaque, Param, Record, Type, Variant};
use std::process::Command;

/// Syntax-checks generated C and C++ headers for `lent` with `c++ -std=c++23 -fsyntax-only`.
fn syntax_check(test: &str, generated: &[(String, String)]) -> Result<String, String> {
    let folder = std::env::temp_dir().join(format!("snek-ffi-{}-{test}", std::process::id()));
    for (path, text) in generated {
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
    if compiled.status.success() {
        Ok(text)
    } else {
        Err(String::from_utf8_lossy(&compiled.stderr).into_owned())
    }
}

/// The C++ header of `rattle/lent` once `change` has changed its API, and once a compiler took it.
fn text(test: &str, change: impl FnOnce(&mut Api)) -> String {
    let folder = std::path::Path::new("../rattle/lent");
    let mut library = crate::read(folder, crate::Caller::C).expect("a library");
    change(&mut library.api);
    let generated: Vec<_> = crate::files(&library)
        .expect("C")
        .into_iter()
        .chain(files(&library).expect("C++"))
        .collect();
    syntax_check(test, &generated).unwrap_or_else(|errors| panic!("{errors}"))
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
        objects: vec![crate::ir::Object {
            path: vec!["test".into(), "Bytes".into()],
            docs: String::new(),
            form: Form::List(Type::Int(Int::U8)),
            sync: true,
            lifetimes: 0,
            methods: Vec::new(),
        }],
        ..Api::default()
    };
    assert_eq!(
        check_callback_fallback(&api, &opaque).unwrap_err(),
        "test::Opaque"
    );
    assert_eq!(
        check_callback_fallback(&api, &Type::Tuple(vec![Type::Int(Int::U8), opaque.clone()]))
            .unwrap_err(),
        "test::Opaque"
    );
    assert_eq!(
        check_callback_fallback(&api, &Type::Enum(0)).unwrap_err(),
        "test::Opaque"
    );
    assert!(check_callback_fallback(&api, &Type::Option(Box::new(opaque.clone()))).is_ok());
    assert!(
        check_callback_fallback(
            &api,
            &Type::Result(Box::new(opaque), Box::new(Type::Int(Int::U8)))
        )
        .is_ok()
    );
    assert!(check_callback_fallback(&api, &Type::Option(Box::new(Type::Object(0)))).is_ok());
    // Fail closed on non-plain / unsupported callback return types and name them.
    assert_eq!(
        check_callback_fallback(&api, &Type::Slice(0)).unwrap_err(),
        "slice test::Bytes"
    );
    assert_eq!(
        check_callback_fallback(&api, &Type::Ref(Mutability::Not, Box::new(Type::Object(0))))
            .unwrap_err(),
        "&test::Bytes"
    );
    assert_eq!(
        check_callback_fallback(
            &api,
            &Type::Ref(Mutability::Mut, Box::new(Type::Int(Int::U32)))
        )
        .unwrap_err(),
        "&mut u32"
    );
    assert_eq!(
        check_callback_fallback(
            &api,
            &Type::Closure(Box::new(Closure {
                is_mut: false,
                params: vec![],
                ok: Type::Unit,
                err: None,
            }))
        )
        .unwrap_err(),
        "closure"
    );
    assert_eq!(
        check_callback_fallback(
            &api,
            &Type::Option(Box::new(Type::Ref(
                Mutability::Not,
                Box::new(Type::Object(0))
            )))
        )
        .unwrap_err(),
        "Option<&test::Bytes>"
    );
    assert_eq!(
        check_callback_fallback(
            &api,
            &Type::Result(Box::new(Type::Object(0)), Box::new(Type::Int(Int::U32)))
        )
        .unwrap_err(),
        "Result<test::Bytes, _>"
    );
    // Bytes without an Access::Zeroed method cannot fabricate a zeroed fallback.
    assert_eq!(
        check_callback_fallback(&api, &Type::Object(0)).unwrap_err(),
        "test::Bytes"
    );
}

#[test]
fn callback_handles_need_constructed_fallbacks() {
    let mut library =
        crate::read(std::path::Path::new("../rattle/lent"), crate::Caller::C).unwrap();
    let api = &mut library.api;
    let page = api
        .objects
        .iter()
        .position(|it| it.path.last().is_some_and(|name| name == "Page"))
        .expect("Page");
    let bytes = api.objects.len();
    let zeroed = Function {
        path: vec!["lent".into(), "Buffer".into(), "zeroed".into()],
        docs: String::new(),
        receiver: None,
        params: vec![Param {
            name: "len".into(),
            ty: Type::Int(Int::Usize),
        }],
        ok: Type::Object(bytes),
        err: None,
        holds: false,
        rebuilds: false,
        total: true,
        no_foreign_callback: true,
        no_block: false,
        loans: vec![None],
        access: Access::Zeroed,
    };
    api.objects.push(crate::ir::Object {
        path: vec!["lent".into(), "Buffer".into()],
        docs: String::new(),
        form: Form::List(Type::Int(Int::U8)),
        sync: true,
        lifetimes: 0,
        methods: vec![zeroed],
    });
    let text_idx = api.objects.len();
    let clone = Function {
        path: vec!["lent".into(), "Text".into(), "clone".into()],
        docs: String::new(),
        receiver: Some(Receiver::Ref),
        params: vec![],
        ok: Type::Object(text_idx),
        err: None,
        holds: false,
        rebuilds: false,
        total: true,
        no_foreign_callback: true,
        no_block: false,
        loans: vec![None],
        access: Access::Clone,
    };
    api.objects.push(crate::ir::Object {
        path: vec!["lent".into(), "Text".into()],
        docs: String::new(),
        form: Form::String,
        sync: true,
        lifetimes: 0,
        methods: vec![clone],
    });
    let bare_bytes = api.objects.len();
    api.objects.push(crate::ir::Object {
        path: vec!["lent".into(), "BareBuffer".into()],
        docs: String::new(),
        form: Form::List(Type::Int(Int::U8)),
        sync: true,
        lifetimes: 0,
        methods: vec![],
    });
    let never = api.enums.len();
    api.enums.push(Enum {
        path: vec!["lent".into(), "Never".into()],
        docs: String::new(),
        variants: vec![],
        methods: vec![],
        is_kind: false,
    });
    let mut generate = |ok: Type, err: Option<Type>| {
        library.api.functions[0].params = vec![Param {
            name: "callback".into(),
            ty: Type::Closure(Box::new(Closure {
                is_mut: false,
                params: vec![],
                ok,
                err,
            })),
        }];
        let generated = files(&library);
        assert_eq!(outline(&library).as_ref().err(), generated.as_ref().err());
        generated.map(|cpp| {
            crate::files(&library)
                .expect("C")
                .into_iter()
                .chain(cpp)
                .collect::<Vec<_>>()
        })
    };

    let buffer_files = generate(Type::Object(bytes), None).unwrap();
    let buffer_hpp = syntax_check("callback-buffer", &buffer_files).unwrap();
    has(&buffer_hpp, "_Buffer_zeroed(0)");

    let text_files = generate(Type::Object(text_idx), None).unwrap();
    let text_hpp = syntax_check("callback-text", &text_files).unwrap();
    has(&text_hpp, "_Text_clone(text, &copy)");

    let err_text_files = generate(Type::Int(Int::U32), Some(Type::Object(text_idx))).unwrap();
    let err_text_hpp = syntax_check("callback-err-text", &err_text_files).unwrap();
    has(&err_text_hpp, "_Text_clone(text, &copy)");

    let opt_page_files = generate(Type::Option(Box::new(Type::Object(page))), None).unwrap();
    syntax_check("callback-opt-page", &opt_page_files).unwrap();

    // Negative control: the C++ syntax check rejects a broken trampoline.
    let mut broken = buffer_files.clone();
    let hpp = broken
        .iter_mut()
        .find(|(path, _)| path == "include/lent.hpp")
        .expect("lent.hpp");
    assert!(hpp.1.contains("::lent_Buffer_zeroed(0)"));
    hpp.1 = hpp
        .1
        .replace("::lent_Buffer_zeroed(0)", "::lent_Buffer_zeroed()");
    let err = syntax_check("callback-broken-trampoline", &broken).unwrap_err();
    assert!(
        err.contains("lent_Buffer_zeroed"),
        "expected compiler error on broken trampoline, got: {err}"
    );

    for (ty, expected) in [
        (
            Type::Tuple(vec![Type::Object(bytes), Type::Int(Int::U32)]),
            "lent::Buffer",
        ),
        (
            Type::Result(
                Box::new(Type::Int(Int::U32)),
                Box::new(Type::Object(text_idx)),
            ),
            "lent::Text",
        ),
        (Type::Enum(never), "lent::Never"),
        (Type::Object(page), "lent::Page"),
        (Type::Object(bare_bytes), "lent::BareBuffer"),
        (Type::Slice(bytes), "slice lent::Buffer"),
        (
            Type::Ref(Mutability::Not, Box::new(Type::Object(bytes))),
            "&lent::Buffer",
        ),
        (
            Type::Ref(Mutability::Mut, Box::new(Type::Int(Int::U32))),
            "&mut u32",
        ),
        (
            Type::Closure(Box::new(Closure {
                is_mut: false,
                params: vec![],
                ok: Type::Unit,
                err: None,
            })),
            "closure",
        ),
    ] {
        let error = generate(ty, None).unwrap_err();
        assert!(
            error.contains("no valid C++ callback failure result") && error.contains(expected),
            "expected refusal naming {expected:?}, got: {error}"
        );
    }
}
