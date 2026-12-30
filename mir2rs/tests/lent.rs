//! What MIR gets for a `&` to a type that Rust lays out in its own way: each shape that can own a block, without a second owner.

use std::process::Command;

const INTERFACE: &str = r#"
public_fn c::f {
parameter it "&T" "c::T"
result "usize"
}
public_type c::T {
drop "c::T::impl-Drop::drop"
send
sync
field "all" "[String; 2]" public
field "pair" "(String, u8)" public
field "maybe" "Option<String>" public
field "either" "Result<String, Vec<u16>>" public
field "inner" "Inner" public
field "code" "u32" public
}
public_type c::Inner {
drop "c::Inner::impl-Drop::drop"
send
sync
field "0" "Vec<u16>" public
field "1" "bool" public
}
"#;

const MIR: &str = r#"
fn c::f(_0: non_null) -> usize {
    term t0 = c::T let _1: usize let _2: usize let _3: u32 let _4: non_null let _5: u8
    _1 = load *(_0: t0).0.0[1:usize].0.0.0.0.0.2
    _2 = load *(_0: t0).0.1.0.0.0.0.0.0.0.2 _1 = mul.wrapping usize _1, 10:usize _1 = add.wrapping usize _1, _2
    _3 = variant_at *(_0: t0).0.2 _1 = mul.wrapping usize _1, 10:usize
    switch _3 { 1 => {
        _2 = load *(_0: t0).0.2.1.0.0.0.0.0.0.2 _1 = add.wrapping usize _1, _2
    } otherwise => { } }
    _3 = variant_at *(_0: t0).0.3 _1 = mul.wrapping usize _1, 10:usize
    switch _3 { 1 => {
        _2 = load *(_0: t0).0.3.1.0.0.0.0.2 _1 = add.wrapping usize _1, _2
    } otherwise => {
        _2 = load *(_0: t0).0.3.0.0.0.0.0.0.0.2 _1 = add.wrapping usize _1, _2
    } }
    _2 = load *(_0: t0).0.4.0.0.0.0.0.2 _1 = mul.wrapping usize _1, 10:usize _1 = add.wrapping usize _1, _2
    _4 = load *(_0: t0).0.0[0:usize].0.0.0.0.0.0 _5 = load *(_4: u8) _2 = cast u8 -> usize _5
    _1 = mul.wrapping usize _1, 1000:usize _1 = add.wrapping usize _1, _2
    return _1
}
fn "c::T::impl-Drop::drop"(_0: non_null) -> unit { return 0:unit }
fn "c::Inner::impl-Drop::drop"(_0: non_null) -> unit { return 0:unit }
type c::T {
    term t0 = std::string::String term t1 = [t0; 2] term t2 = u8 term t3 = generated_pair<t0, t2>
    term t4 = core::option::Option<t0> term t5 = u16 term t6 = alloc::alloc::Global
    term t7 = impl "alloc::alloc::impl-Allocator-for-Global" term t8 = alloc::vec::Vec<t5, t6, t7>
    term t9 = core::result::Result<t0, t8> term t10 = c::Inner variant(t1, t3, t4, t9, t10, u32)
}
type c::Inner {
    term t0 = u16 term t1 = alloc::alloc::Global term t2 = impl "alloc::alloc::impl-Allocator-for-Global"
    term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3, bool)
}
type std::string::String {
    term t0 = u8 term t1 = alloc::alloc::Global term t2 = impl "alloc::alloc::impl-Allocator-for-Global"
    term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3)
}
type generated_pair<t0, t1> { variant(t0, t1) }
type core::option::Option<t0> { variant() variant(t0) }
type core::result::Result<t0, t1> { variant(t0) variant(t1) }
type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
type alloc::alloc::Global { variant() }
"#;

const MAIN: &str = r#"
fn main() {
    let mut it = T {
        all: ["a".into(), "bc".into()],
        pair: ("def".into(), 1),
        maybe: Some("ghij".into()),
        either: Ok("klmno".into()),
        inner: Inner(vec![1; 6], true),
        code: 7,
    };
    let first = it.all[0].as_str();
    assert_eq!((f(&it), first), (23456097, "a"));
    (it.maybe, it.either) = (None, Err(vec![2; 8]));
    assert_eq!(f(&it), 23086097);
}
"#;

#[test]
fn each_shape_is_read_where_it_is() {
    runs("[\"c::f\"]", INTERFACE, MIR, MAIN);
}

/// What converts a type gets another name than an export, and than a type that isn't exported.
#[test]
fn a_converter_has_a_name_of_its_own() {
    let (mut exports, mut interface, mut mir) =
        (vec!["c::f".to_string()], String::new(), String::new());
    let mut main = MAIN
        .trim_end()
        .strip_suffix('}')
        .expect("its end")
        .to_string();
    let names = [
        "T__into_mir",
        "T__from_mir",
        "T__ref_into_mir",
        "T__ref_into_mir_",
        "Inner__ref_into_mir",
    ];
    for (index, name) in names.into_iter().enumerate() {
        exports.push(format!("c::{name}"));
        interface += &format!("public_fn c::{name} {{\nresult \"u32\"\n}}\n");
        mir += &format!("fn c::{name}() -> u32 {{ return {index}:u32 }}\n");
        main += &format!("    assert_eq!({name}(), {index});\n");
    }
    runs(
        &format!("{exports:?}"),
        &(interface + INTERFACE),
        &(mir + MIR),
        &(main + "}\n"),
    );
}

/// Builds a program of these exports, and runs it.
fn runs(exports: &str, interface: &str, mir: &str, main: &str) {
    let folder = tempfile::tempdir().expect("a folder");
    let manifest = format!("[rs]\nexports = {exports}\n");
    std::fs::write(folder.path().join("snek.toml"), manifest).expect("a file");
    let package = rattle_fixtures::package("c", interface, mir).expect("a package");
    let files = mir2rs::files(
        &rattle_lower::library::Library::for_testing(
            folder.path(),
            rattle_ir::pkg::UnverifiedPackage::for_testing(package),
            None,
        )
        .expect("valid test library"),
        mir2rs::Goal::Speed,
    );
    for (name, text) in files.expect("a translation") {
        let main = if name == "lib.rs" { main } else { "" };
        if name == "api.rs" {
            assert!(
                !text.contains("opaque") && !text.contains("core::ptr::read"),
                "{text}"
            );
        }
        std::fs::write(folder.path().join(name), text + main).expect("a file");
    }
    let program = folder.path().join("main");
    for command in [
        Command::new("rustc")
            .args(["--edition", "2024", "-Cdebug-assertions=on", "-o"])
            .args([&program, &folder.path().join("lib.rs")]),
        &mut Command::new(&program),
    ] {
        let output = command.output().expect("it starts");
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{errors}");
    }
}
