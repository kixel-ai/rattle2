use crate::types::{Paths, Reader};
use rattle_ir::interface::{Access, Bound, DYN, MUT_DYN, MUT_SLICE, SLICE, STR, STRING, Type, VEC};
use rattle_ir::syntax::Format;

fn paths() -> Paths {
    let mut paths = Paths::default();
    paths.add("c::Own", 0);
    paths.add("c::View", 1);
    paths
}

/// Where `T` and `N` are parameters, and `Self` is `u8`.
fn try_read(text: &str) -> Result<Type, String> {
    let paths = paths();
    let mut reader = Reader::new(&paths);
    reader.generics = vec!["T".into(), "N".into()];
    reader.owner = Some(scalar("u8"));
    reader.read(text, &[])
}

#[track_caller]
fn reads(text: &str, expected: Type) {
    assert_eq!(try_read(text), Ok(expected), "`{text}`");
}

fn scalar(name: &str) -> Type {
    Type::Scalar(name.into())
}

fn parameter(name: &str) -> Type {
    Type::Parameter(name.into())
}

fn named(path: &str, lifetimes: &[&str], arguments: Vec<Type>) -> Type {
    Type::Named {
        arguments,
        lifetimes: lifetimes.iter().map(|it| it.to_string()).collect(),
        path: path.into(),
    }
}

fn reference(access: Access, lifetime: &str, target: Type) -> Type {
    Type::Reference {
        access,
        lifetime: lifetime.into(),
        target: Box::new(target),
    }
}

fn shared(lifetime: &str, target: Type) -> Type {
    reference(Access::Shared, lifetime, target)
}

fn pointer(is_mutable: bool, target: Type) -> Type {
    let target = Box::new(target);
    Type::Pointer { is_mutable, target }
}

fn array(element: Type, len: Type) -> Type {
    Type::Array(Box::new(element), Box::new(len))
}

fn global() -> Type {
    named("alloc::alloc::Global", &[], Vec::new())
}

fn marker(name: &str) -> Bound {
    Bound {
        arguments: Vec::new(),
        bindings: Vec::new(),
        path: format!("core::marker::{name}"),
    }
}

fn closure(name: &str, takes: Type, gives: Type) -> Bound {
    Bound {
        arguments: vec![takes],
        bindings: vec![(1, gives)],
        path: format!("core::ops::{name}"),
    }
}

#[test]
fn parentheses_and_tuples() {
    reads("()", Type::Unit);
    reads(" ( ( u8 ) ) ", scalar("u8"));
    reads("(u8,)", Type::Tuple(vec![scalar("u8")]));
    let pair = || Type::Tuple(vec![scalar("u8"), scalar("bool")]);
    reads("(u8, bool)", pair());
    reads("(u8, bool,)", pair());
    reads("((u8, bool), ())", Type::Tuple(vec![pair(), Type::Unit]));
    reads("!", Type::Never);
}

#[test]
fn arrays_and_their_lengths() {
    let lengths = [
        ("16", 16),
        ("0x1F", 31),
        ("0o17", 15),
        ("0b101", 5),
        ("1_024", 1024),
        ("4usize", 4),
        ("0xffff_ffff_ffff_ffff", u64::MAX),
    ];
    for (text, len) in lengths {
        reads(
            &format!("[u8; {text}]"),
            array(scalar("u8"), Type::Number(len)),
        );
    }
    let inner = array(parameter("T"), parameter("N"));
    reads("[[T; N]; 2]", array(inner, Type::Number(2)));
}

#[test]
fn pointers() {
    reads("*const u8", pointer(false, scalar("u8")));
    reads(
        "*mut *const T",
        pointer(true, pointer(false, parameter("T"))),
    );
    for text in ["fn()", "fn(u8, &T) -> [u8; 4]", "fn(fn(u8),) -> fn() -> !"] {
        reads(text, Type::Other("a function pointer".into()));
    }
    for text in ["a raw pointer", "an address"] {
        reads(text, Type::Other(text.into()));
    }
}

#[test]
fn references() {
    reads("&u8", shared("'_0", scalar("u8")));
    reads("&'_ u8", shared("'_0", scalar("u8")));
    reads("&'a mut T", reference(Access::Unique, "'a", parameter("T")));
    reads("&&'b u8", shared("'_0", shared("'b", scalar("u8"))));
    reads("&'a str", named(STR, &["'a"], Vec::new()));
    reads("&(str)", named(STR, &["'_0"], Vec::new()));
    reads("&[u8]", named(SLICE, &["'_0"], vec![scalar("u8")]));
    let inner = named(SLICE, &["'_1"], vec![scalar("u8")]);
    reads("&mut [&[u8]]", named(MUT_SLICE, &["'_0"], vec![inner]));
    let send = || vec![Type::Dyn(vec![marker("Send")])];
    reads("&dyn Send", named(DYN, &["'_0"], send()));
    reads("&'a mut dyn Send", named(MUT_DYN, &["'a"], send()));
    let both = Type::Dyn(vec![marker("Send"), marker("Sync")]);
    reads("&(dyn Send + Sync)", named(DYN, &["'_0"], vec![both]));
}

#[test]
fn trait_objects() {
    let takes = Type::Tuple(vec![scalar("u8"), parameter("T")]);
    let call = closure("Fn", takes, scalar("bool"));
    let all = Type::Dyn(vec![call, marker("Send")]);
    reads("dyn Fn(u8, T) -> bool + Send", all.clone());
    reads("dyn core::ops::Fn(u8, T,) -> bool + Send", all);
    let both = vec![marker("Send"), marker("Sync")];
    reads("Send + Sync", Type::Dyn(both));
    let once = closure("FnOnce", Type::Unit, Type::Unit);
    reads("dyn FnOnce()", Type::Dyn(vec![once]));
    let drop = Bound {
        path: "core::ops::Drop".into(),
        ..marker("Drop")
    };
    reads("dyn Drop", Type::Dyn(vec![drop]));

    // The result has the lifetime of the only reference that the closure takes.
    let bytes = |lifetime| named(SLICE, &[lifetime], vec![scalar("u8")]);
    let borrow = closure("FnMut", Type::Tuple(vec![bytes("'^0.0")]), bytes("'^0.0"));
    let boxed = named(
        "alloc::boxed::Box",
        &[],
        vec![Type::Dyn(vec![borrow]), global()],
    );
    reads("Box<dyn FnMut(&[u8]) -> &[u8]>", boxed);
    let takes = Type::Tuple(vec![bytes("'^0.0"), bytes("'^0.1")]);
    let two = Type::Dyn(vec![closure("Fn", takes, Type::Unit)]);
    // Those outside it have numbers of their own.
    let outside = shared("'_0", scalar("u8"));
    reads(
        "(dyn Fn(&[u8], &[u8]), &u8)",
        Type::Tuple(vec![two, outside]),
    );
}

#[test]
fn paths_of_the_library() {
    reads("Self", scalar("u8"));
    reads("f32", Type::Float(Format::F32));
    reads("MaybeNan<f64>", Type::MaybeNan(Format::F64));
    let bytes = || named(VEC, &[], vec![scalar("u8"), global()]);
    reads("Vec<u8>", bytes());
    reads("Vec<Vec<u8>>", named(VEC, &[], vec![bytes(), global()]));
    reads("String", named(STRING, &[], Vec::new()));
    for (name, path) in [
        ("Option", "core::option::Option"),
        ("NonNull", "core::ptr::NonNull"),
        ("PhantomData", "core::marker::PhantomData"),
        ("MaybeUninit", "core::mem::maybe_uninit::MaybeUninit"),
        ("From", "From"),
        ("TryFrom", "TryFrom"),
    ] {
        reads(
            &format!("{name}<T>"),
            named(path, &[], vec![parameter("T")]),
        );
    }
    let error = Type::Tuple(vec![parameter("T")]);
    let result = named("core::result::Result", &[], vec![Type::Unit, error]);
    reads("Result<(), (T,),>", result);
}

#[test]
fn other_paths() {
    reads("Own", named("c::Own", &[], Vec::new()));
    reads(
        "a::b::C<'a, T>",
        named("a::b::C", &["'a"], vec![parameter("T")]),
    );
    reads("View", named("c::View", &["'_0"], Vec::new()));
    reads("View<'_>", named("c::View", &["'_0"], Vec::new()));
    reads(
        "&View<'a>",
        shared("'_0", named("c::View", &["'a"], Vec::new())),
    );

    // The path of a type comes before those of its arguments.
    let paths = paths();
    let read = paths.read("Outer<Inner>", &["x::Outer", "y::Inner"]);
    let inner = named("y::Inner", &[], Vec::new());
    assert_eq!(read, Ok(named("x::Outer", &[], vec![inner])));
    assert!(paths.read("u8", &["x::Outer"]).is_err());
}

#[test]
fn refuses_the_rest() {
    let malformed = [
        "",
        "(",
        "(u8",
        "u8)",
        "(,)",
        "(u8 u8)",
        "(u8,,)",
        "u8 u8",
        "&",
        "&'a",
        "& mut",
        "[u8",
        "[u8;]",
        "*u8",
        "*mut",
        "fn",
        "fn(u8",
        "fn() ->",
        "Vec<",
        "Vec<u8",
        "Vec<u8>>",
        "Vec<,>",
        "a::",
        "::a",
        "a:b",
        "dyn",
        "dyn Send +",
        "dyn 'a",
        "&'1 u8",
        "&' u8",
        "&'a' u8",
        "1",
        "u8;",
        "mut",
        "\"u8\"",
    ];
    let unsupported = [
        "[u8]",
        "[u8; N + 1]",
        "[u8; -1]",
        "[u8; a::N]",
        "[u8; {N}]",
        "[u8; 1.5]",
        "[u8; 0x]",
        "[u8; 4u8]",
        "[u8; 0b2]",
        "[u8; 0x1_0000_0000_0000_0000]",
        "_",
        "impl Send",
        "Fn(u8)",
        "Fn(u8) + Send",
        "&dyn Send + Sync",
        "dyn Into<u8>",
        "dyn ?Sized",
        "dyn Send + 'a",
        "dyn for<'a> Fn(&'a u8)",
        "unsafe fn()",
        "extern \"C\" fn()",
        "<T as Iterator>::Item",
        "Vec::<u8>",
        "a<T>::b",
        "Own<3>",
        "Own<Item = u8>",
        "vec![u8]",
        "r#type",
        "u8<T>",
        "T<u8>",
        "MaybeNan<u8>",
        "MaybeNan",
    ];
    for text in malformed.iter().chain(&unsupported) {
        let error = try_read(text).expect_err(text);
        assert!(error.contains(&format!("`{text}`")), "`{text}`: {error}");
    }
}
