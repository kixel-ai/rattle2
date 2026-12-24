//! Names and refusals that no crate which the replays call has.

use super::*;
use crate::ir::Api;
use std::process::Command;

/// The library written by hand, whose functions a test may change.
fn library() -> Library {
    let api: Api = serde_json::from_str(include_str!("../../replay/lent.json")).expect("an API");
    Library {
        name: "lent".into(),
        api,
    }
}

fn free(name: &str, params: &[(&str, Type)]) -> Function {
    let mut it = library().api.functions.remove(0);
    it.path = ["lent", name].map(String::from).to_vec();
    it.params = (params.iter())
        .map(|(name, ty)| Param {
            name: name.to_string(),
            ty: ty.clone(),
        })
        .collect();
    it
}

/// The C++ header, once a compiler took it.
fn text(library: &Library, test: &str) -> String {
    let folder = std::env::temp_dir().join(format!("snek-ffi-{}-{test}", std::process::id()));
    let all = crate::files(library).expect("C").into_iter();
    for (path, text) in all.chain(files(library).expect("C++")) {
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

fn refusal(library: &Library) -> String {
    let abi = Abi::new(&library.api, &library.name).expect("an ABI");
    header(&abi).expect_err("a refusal")
}

fn has(text: &str, line: &str) {
    assert!(text.contains(line), "{line} isn't in {text}");
}

/// A method that would hide a member that every class has gets another name, and calls the C function of its own.
#[test]
fn methods_like_members() {
    let push = |library: &Library| {
        let mut all = library.api.objects[0].methods.iter();
        all.find(|it| it.name() == "push").expect("push").clone()
    };
    let mut library = library();
    for name in [
        "raw", "c_raw", "clone", "ref_mut", "Page", "delete", "debug",
    ] {
        let mut it = push(&library);
        it.path[2] = name.into();
        library.api.objects[0].methods.push(it);
    }
    let text = text(&library, "methods");
    has(&text, "\tvoid raw_(::std::uint8_t byte);");
    has(&text, "\t::lent_Page *raw() const;");
    has(&text, "::lent_Page_raw(");
}

/// A parameter hides neither a variable of the body nor a member that it calls.
#[test]
fn parameters_like_what_a_body_uses() {
    let names = [
        "c_out", "c_status", "c_raw", "class", "raw", "as_ref", "as_mut", "lent", "snek", "std",
        "it0", "check",
    ];
    let all: Vec<(&str, Type)> = (names.iter())
        .map(|it| (*it, Type::Int(Int::U64)))
        .collect();
    let mut library = library();
    let named = free("named", &all);
    for it in &mut library.api.objects[0].methods {
        it.params.extend(named.params.clone());
    }
    library.api.functions.push(named);
    has(
        &text(&library, "parameters"),
        "named(::std::uint64_t c_out_, ::std::uint64_t c_status_, ::std::uint64_t c_raw_, ::std::uint64_t class_",
    );
}

/// C++ has one namespace for types and functions, and C's names never clash here.
#[test]
fn a_function_like_a_helper() {
    let mut library = library();
    library.api.functions.push(free("detail", &[]));
    assert_eq!(refusal(&library), "two items would both be `detail` in C++");
}

/// Rust would own what the list has, and C++ has no way to give it that.
#[test]
fn a_callback_that_returns_a_list_of_texts() {
    let mut library = library();
    let closure = Closure {
        is_mut: true,
        params: Vec::new(),
        ok: Type::List(Collection::Vec, Box::new(Type::String)),
        err: None,
    };
    let ty = Type::Ref(Mutability::Mut, Box::new(Type::Closure(Box::new(closure))));
    library.api.functions.push(free("listed", &[("then", ty)]));
    has(&refusal(&library), "C++ can't give Rust the");
}

/// Two overloads that differ in what they return, or in taking a view or what a view converts to, would be none.
#[test]
fn a_static_borrow() {
    let mut library = library();
    let text = Type::Ref(Mutability::Not, Box::new(Type::Str));
    let bytes = Type::Ref(Mutability::Not, Box::new(Type::Slice));
    for (name, params) in [("banner", vec![]), ("label", vec![("bytes", bytes)])] {
        let mut it = free(name, &params);
        it.ok = text.clone();
        it.loans[0].lender = Some(crate::ir::Arg::Static);
        library.api.functions.push(it);
    }
    let text = self::text(&library, "static");
    has(&text, "\n::snek::ref<::snek::text> banner();");
    has(
        &text,
        "\n::snek::ref<::snek::text> label(::snek::argument<::std::uint8_t> bytes);",
    );
    for name in [" banner(", " label("] {
        assert_eq!(text.matches(name).count(), 1, "{name}");
    }
}
