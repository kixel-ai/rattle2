//! Names and refusals that no crate which the replays call has.

use super::*;
use crate::ir::Api;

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

fn text(library: &Library) -> String {
    let abi = Abi::new(&library.api, &library.name).expect("an ABI");
    header(&abi).expect("a header")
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
fn a_method_like_a_member() {
    let mut library = library();
    let push = &mut library.api.objects[0].methods;
    let push = push
        .iter_mut()
        .find(|it| it.name() == "push")
        .expect("push");
    push.path[2] = "raw".into();
    let text = text(&library);
    has(&text, "\tvoid raw_(::std::uint8_t byte);");
    has(&text, "\t::lent_Page *raw() const;");
    has(&text, "::lent_Page_raw(");
}

/// A parameter doesn't hide a variable of the body.
#[test]
fn a_parameter_like_a_variable() {
    let mut library = library();
    let number = Type::Int(Int::U64);
    let names = [
        ("c_out", number.clone()),
        ("c_status", number.clone()),
        ("class", number),
    ];
    library.api.functions.push(free("named", &names));
    has(
        &text(&library),
        "named(::std::uint64_t c_out_, ::std::uint64_t c_status_, ::std::uint64_t class_)",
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
        it.loans[0].lenders = vec![Arg::Static];
        library.api.functions.push(it);
    }
    let text = self::text(&library);
    has(&text, "\n::snek::ref<::snek::text> banner();");
    has(
        &text,
        "\n::snek::ref<::snek::text> label(::snek::argument<::std::uint8_t> bytes);",
    );
    for name in [" banner(", " label("] {
        assert_eq!(text.matches(name).count(), 1, "{name}");
    }
}
