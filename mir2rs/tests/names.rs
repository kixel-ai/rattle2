//! The names and the docs of a safe function, and the types and functions of other crates.

use sha2::{Digest, Sha256};

/// Writes a crate that exports `c::f`, whose interface and MIR are these.
fn export(interface: &str, mir: &str, extra: &str) -> Result<String, String> {
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).expect("a file");
    };
    std::fs::create_dir(folder.path().join("mir")).expect("a folder");
    write("snek.toml", &format!("[rs]\nexports = [\"c::f\"]\n{extra}"));
    write("mir/interface.txt", interface);
    let files = mir2rs::generate(folder.path(), mir, mir2rs::Goal::Speed, None)?;
    let api = files.into_iter().find(|(name, _)| *name == "api.rs");
    Ok(api.expect("the safe functions").1)
}

#[track_caller]
fn has(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part}\nisn't in\n{text}");
    }
}

#[track_caller]
fn refuses(interface: &str, mir: &str, extra: &str, message: &str) {
    let error = export(interface, mir, extra).expect_err(message);
    assert!(error.contains(message), "{message}: {error}");
}

#[test]
fn parameters_have_their_names() {
    let with = |one: &str, two: &str| {
        let interface = format!(
            "public_fn c::f {{\nparameter {one} \"u32\"\nparameter {two} \"u8\"\nresult \"u32\"\n}}\n"
        );
        let mir = "fn c::f(_0: u32, _1: u8) -> u32 { return _0 }";
        export(&interface, mir, "")
    };
    let api = with("subscribe", "_priority2").expect("two names");
    has(
        &api,
        &[
            "pub fn f(subscribe: u32, _priority2: u8) -> u32 {",
            "let (a0, a1,) = (subscribe, _priority2,);",
            "(a0, a1)",
        ],
    );
    // These are the wrapper's own names in the other order.
    let api = with("a1", "a0").expect("two names");
    has(&api, &["let (a0, a1,) = (a1, a0,);"]);
    for (name, message) in [
        ("_", "its parameter 2 has no name"),
        ("__", "is called `__`, which isn't a plain name"),
        ("r#type", "is called `r#type`, which isn't a plain name"),
        ("9x", "is called `9x`"),
        ("a::b", "is called `a::b`"),
    ] {
        let error = with("subscribe", name).expect_err(name);
        assert!(error.contains(message), "{name}: {error}");
    }
}

#[test]
fn docs_go_with_their_items() {
    let interface = "\
public_fn c::f {
    doc Says \"why\".
    doc
    doc ```
    doc     f(it);
    doc ```
    doc     Not code.
    doc ~~~rattle
    parameter it \"T\" \"c::T\"
    result \"E\" \"c::E\"
}
public_type c::T {
    doc A type.
    derive \"Copy\"
    field \"plain\" \"u8\" public
    field \"told\" \"u8\" public
    doc A field.
    send
    sync
}
public_type c::E {
    doc An enum.
    derive \"Copy\"
    enum
    variant \"A\" unit
    doc The first.
    variant \"B\" named
    doc The second.
    field \"n\" \"u8\" private
    doc Its number.
    variant \"C\" tuple
    field \"0\" \"u8\" private
    send
    sync
}
";
    let mir = "fn c::f(_0: t0) -> t1 { term t0 = c::T term t1 = c::E let _1: t1 return _1 }
        type c::T { variant(u8, u8) } type c::E { variant() variant(u8) variant(u8) }";
    let api = export(interface, mir, "").expect("all of it");
    has(
        &api,
        &[
            "/// Says \"why\".\n///\n/// ```text\n///     f(it);\n/// ```\n///    Not code.\n/// ~~~text\n/// ~~~\n///\n/// `c::f`. Rattle proved",
            "/// A type.\n///\n/// `c::T`. It has no invariant",
            "    pub plain: u8,\n    /// A field.\n    pub told: u8,\n",
            "/// An enum.\n///\n/// `c::E`.",
            "    /// The first.\n    A,\n    /// The second.\n    B {\n        /// Its number.\n        n: u8,\n    },\n    C(u8),\n",
        ],
    );
    refuses("doc Lost.\n", mir, "", "this doc is in no item");
}

/// `c::f` takes a type of the crate `d` in a module, by a name that starts at the module.
fn other(ty: &str, path: &str, more: &str) -> (String, String) {
    let interface = format!(
        "public_fn c::f {{\nparameter it \"{ty}\" \"{path}\"\nresult \"u32\"\n}}\n{more}crate d\n\
         public_type d::m::T {{\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}}\n"
    );
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = d::m::T return 0:u32 }
        type d::m::T { variant(u32) } type c::T { variant(u32) }"
        .to_string();
    (interface, mir)
}

#[test]
fn a_type_of_another_crate() {
    for name in ["T", "m::T", "d::m::T"] {
        let (interface, mir) = other(name, "d::m::T", "");
        let api = export(&interface, &mir, "").expect(name);
        has(
            &api,
            &["pub fn f(it: T) -> u32", "pub struct T {\n    pub n: u32,"],
        );
        assert_eq!(api.matches("pub struct T").count(), 1, "{api}");
    }
}

#[test]
fn types_of_other_crates_without_a_rule() {
    // An alias isn't the name that the type has.
    let (interface, mir) = other("m::Alias", "d::m::T", "");
    refuses(
        &interface,
        &mir,
        "",
        "`Alias` isn't the name of a public type",
    );
    // The compiler has another type of this name.
    let (interface, mir) = other("m::T", "d::T", "");
    refuses(&interface, &mir, "", "`T` in the source is d::m::T");
    let (interface, mir) = other("m::T<u8>", "d::m::T", "");
    refuses(&interface, &mir, "", "it has generic arguments");
    let (interface, mir) = other("T", "d::m::T", "");
    let hidden = interface.split("public_type").next().unwrap_or_default();
    refuses(hidden, &mir, "", "`T` in the source is d::m::T in its MIR");
    refuses(
        &interface,
        &mir,
        "[rs.stand-ins]\nd = \"real::d\"",
        "d::m::T is of a crate that a Rust module stands in for",
    );
}

/// The interface of `rattle/boundary`, up to the end of this function.
fn boundary(path: &str) -> &'static str {
    let interface = include_str!("../../rattle/boundary/mir/interface.txt");
    let start = format!("public_fn {path} {{\n");
    let quoted = format!("public_fn \"{path}\" {{\n");
    let found = [start, quoted].into_iter().find_map(|it| {
        let (_, rest) = interface.split_once(&it)?;
        Some(rest.split_once("\n}")?.0)
    });
    found.expect(path)
}

/// `mirtext` writes what an alias stands for, or else names it.
#[test]
fn type_aliases() {
    let opened = boundary("boundary::aliases::opened");
    has(
        opened,
        &["result \"Result<Route, (u16, bool)>\" \"boundary::aliases::Route\""],
    );
    has(
        boundary("boundary::aliases::longest"),
        &["parameter first \"&'a [u8]\"", "result \"&'a [u8]\""],
    );
    let raw = boundary("boundary::aliases::raw");
    has(raw, &["alias \"Raw\""]);
    let interface = format!("public_fn c::f {{\n{raw}\n}}\n");
    let message =
        "can't export c::f: `Raw` is a type alias, and `mirtext` can't write what it stands for";
    refuses(
        &interface,
        "fn c::f(_0: raw_pointer) -> bool { return 0:bool }",
        "",
        message,
    );
    let interface = "\
public_fn c::f {
    parameter it \"T\" \"c::T\"
}
public_type c::T {
    derive \"Copy\"
    enum
    variant \"A\" tuple
    field \"0\" \"Raw\" private
    alias \"Raw\"
}
";
    let mir = "fn c::f(_0: t0) -> unit { term t0 = c::T return 0:unit } type c::T { variant(raw_pointer) }";
    refuses(interface, mir, "", "`Raw` is a type alias");
}

/// Rattle proved of each whether it ends, and only an unconditional proof counts.
#[test]
fn functions_that_end() {
    let is_total = |path: &str| boundary(path).lines().any(|it| it.trim() == "total");
    // By a mark of its own, and by the crate's.
    assert!(is_total("boundary::aliases::opened"));
    assert!(is_total("boundary::first_digit"));
    assert!(is_total("boundary::owned::impl-Journal::push"));
    // Under a condition, and by a `#[partial]`.
    assert!(!is_total("boundary::aliases::halvings"));
    assert!(!is_total("boundary::deposit"));
    assert!(!is_total("boundary::owned::impl-Vault::deposit"));

    let mir = "fn c::f() -> u32 { return 0:u32 }";
    let with = |line: &str| {
        let interface = format!("public_fn c::f {{\nresult \"u32\"{line}\n}}\n");
        export(&interface, mir, "")
    };
    let ends = "has no undefined behavior, and that it ends, whatever";
    has(&with("\ntotal").expect("a total one"), &[ends]);
    let partial = with("").expect("a partial one");
    assert!(!partial.contains("ends"), "{partial}");
    for line in ["\ntotal \"now\"", "\ntotal\ntotal", "\npartial"] {
        let error = with(line).expect_err(line);
        assert!(error.contains("no rule for `"), "{error}");
    }
}

#[test]
fn two_types_of_one_name() {
    let own = "public_type c::T {\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}\n";
    let (interface, _) = other("m::T", "d::m::T", own);
    let interface = interface.replace(
        "result \"u32\"\n",
        "parameter own \"T\" \"c::T\"\nresult \"u32\"\n",
    );
    let mir = "fn c::f(_0: t0, _1: t1) -> u32 { term t0 = d::m::T term t1 = c::T return 0:u32 }
        type d::m::T { variant(u32) } type c::T { variant(u32) }";
    refuses(
        &interface,
        mir,
        "",
        "can't export d::m::T and c::T, which have one name in Rust",
    );
}

/// A crate may export a function of one that it uses, whose own interface says what that asks of a caller.
#[test]
fn a_function_of_another_crate() {
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        let path = folder.path().join(name);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    };
    let mir = "fn c::f(_0: u32) -> u32 { return _0 } fn d::g(_0: u32) -> u32 { return _0 }";
    let function = |path: &str, more: &str| {
        format!("public_fn {path} {{\nparameter it \"u32\"\nresult \"u32\"\n{more}}}\n")
    };
    let export = || {
        let crate_folder = folder.path().join("c");
        let files = mir2rs::generate(&crate_folder, mir, mir2rs::Goal::Speed, None)?;
        let api = files.into_iter().find(|(name, _)| *name == "api.rs");
        Ok::<_, String>(api.expect("the safe functions").1)
    };
    let proven = |text: &str| {
        write("d/mir/interface.txt", text);
        let hash: String = Sha256::digest(text)
            .iter()
            .map(|it| format!("{it:02x}"))
            .collect();
        write("d/mir/program.sha256", &format!("{hash}  interface.txt\n"));
    };
    write("c/snek.toml", "[rs]\nexports = [\"c::f\", \"d::g\"]\n");
    let own = format!("crate d\n{}", function("c::f", ""));
    write("c/mir/interface.txt", &own);
    let error = export().expect_err("no proof of `d`");
    assert!(error.contains("can't read"), "{error}");
    proven(&function("d::g", ""));
    let api = export().expect("both");
    has(
        &api,
        &["pub fn f(it: u32) -> u32 {", "pub fn g(it: u32) -> u32 {"],
    );
    proven(&function("d::g", "clause \"requires\"\n"));
    let error = export().expect_err("a condition");
    assert!(error.contains("can't export d::g: "), "{error}");
    // It isn't of the proof that the hash is of.
    write("d/mir/interface.txt", &function("d::g", ""));
    let error = export().expect_err("another interface");
    assert!(error.contains("didn't come with this MIR"), "{error}");
}
