//! What the export schema says of a crate's public functions, and which of them a caller that proves nothing can have.

use rattle_ir::interface::Interface;
use rattle_ir::parse::parse;
use rattle_ir::pkg::Package;
use rattle_ir::proof;
use rattle_ir::surface::Surface;
use rattle_ir::syntax::Int;
use rattle_ir::types::{Type, Types};
use rattle_lower::binding::Binding;
use rattle_lower::export::{
    Crossing, ExportId, ExportSchema, ExportedType, ExportedTypeId, Exposure, Module, Structure,
};
use rattle_lower::mono::{LoweredUnit, Request, lower};
use std::collections::BTreeSet;
use std::path::Path;

const TYPES: &str = r#"
public_type c::Level {
derive "Copy"
send
sync
enum
variant "Low" unit
doc Nothing is quieter.
variant "High" tuple
field "0" "u8" public
variant "Off" unit
}
public_type c::Guard {
field "token" "u32" private
send
}
public_type c::Buffer {
derive "Drop"
drop "c::impl-Drop-for-Buffer::drop"
field "bytes" "Vec<u8>" private
send
}
public_type c::Pair {
derive "Copy"
field "guard" "Guard" public
field "1" "u64" public
}
public_type c::Closed {
derive "Drop"
field "secrets" "Vec<c::Secret>" private
}
public_type c::Open {
derive "Drop"
field "secrets" "Vec<c::Secret>" public
}
"#;

const MIR: &str = r#"
type c::Level { variant() variant(u8) variant() discriminants [-3, 7, 8] tag i8 }
type c::Guard { variant(u32) }
type c::Secret { variant(u32) }
type c::Buffer { term t0 = u8 term t1 = alloc::alloc::Global
    term t2 = impl "alloc::alloc::impl-Allocator-for-Global" term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3) }
type c::Closed { term t0 = c::Secret term t1 = alloc::alloc::Global
    term t2 = impl "alloc::alloc::impl-Allocator-for-Global" term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3) }
type c::Open { term t0 = c::Secret term t1 = alloc::alloc::Global
    term t2 = impl "alloc::alloc::impl-Allocator-for-Global" term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3) }
type c::Pair { term t0 = c::Guard variant(t0, u64) }
type alloc::alloc::Global { variant() }
type alloc::vec::Vec<t0, t1, t2> { variant(raw_pointer, usize) }
type core::option::Option<t0> { variant() variant(t0) }
impl "alloc::alloc::impl-Allocator-for-Global" { trait alloc::alloc::Allocator term t0 = alloc::alloc::Global part t0 }
fn "c::impl-Drop-for-Buffer::drop"(_0: non_null) -> unit { DROP return 0:unit }
"#;

/// The unit of a crate that exports the one function `c::f`, which takes what `parameters` says in MIR and in the source.
fn unit<T>(
    parameters: &[(&str, &str)],
    lines: &str,
    test: impl FnOnce(&LoweredUnit, ExportId) -> T,
) -> T {
    let (mut mir, mut own) = (String::new(), String::new());
    let mut terms = String::new();
    for (at, (ty, written)) in parameters.iter().enumerate() {
        let comma = if at > 0 { ", " } else { "" };
        mir += &format!("{comma}_{at}: t{at}");
        terms += &format!("term t{at} = {ty} ");
        own += &format!("parameter it{at} {written}\n");
    }
    let mir = format!("fn c::f({mir}) -> u32 {{ {terms} return 0:u32 }}\n{MIR}")
        .replace("DROP", "let _1: u32 _1 = intrinsic wake(_0)");
    let text = format!("public_fn c::f {{\n{own}result \"u32\"\n{lines}}}\n{TYPES}");
    let program = parse(&mir).unwrap_or_else(|error| panic!("{mir}: {error}"));
    let interface: Interface = rattle_fixtures::interface("c", &text).expect("an interface");
    let mut types = Types::new(&program);
    let modules = vec![Module {
        name: Some("c"),
        of: "c",
        interface: &interface,
    }];
    let mut schema = ExportSchema::new(modules, None, &[]);
    let id = schema.add(&mut types, "c::f", &[], None).expect("c::f");
    let entries: Vec<_> = schema
        .destructors()
        .into_iter()
        .map(|it| (it.into(), Vec::new()))
        .collect();
    let request = Request {
        entries: &entries,
        ..Request::default()
    };
    test(&lower(types, schema, &request), id)
}

const LEVEL: (&str, &str) = ("c::Level", r#""Level" "c::Level""#);
const GUARD: (&str, &str) = ("c::Guard", r#""Guard" "c::Guard""#);
const BUFFER: (&str, &str) = ("c::Buffer", r#""Buffer" "c::Buffer""#);

fn number(unit: &LoweredUnit, id: ExportId, at: usize) -> ExportedTypeId {
    let own = unit.exports.function(id).parameters[at].described.clone();
    own.expect("a description")
}

fn described<'t>(unit: &'t LoweredUnit, id: ExportId, at: usize) -> &'t ExportedType<'t> {
    unit.exports.ty(number(unit, id, at))
}

/// Whether it is `Sync`, and whether it is `Send`.
fn marks(unit: &LoweredUnit, id: ExportId, at: usize) -> (bool, bool) {
    let own = number(unit, id, at);
    (unit.exports.is_sync(own), unit.exports.is_send(own))
}

/// The number of a variant in MIR isn't its discriminant, which C has.
#[test]
fn an_enum() {
    unit(&[LEVEL], "", |unit, id| {
        let own = described(unit, id, 0);
        let Ok(Structure::Enum(variants)) = &own.structure else {
            panic!("{own:?}");
        };
        let numbers: Vec<_> = variants
            .iter()
            .map(|it| (&*it.name, it.discriminant))
            .collect();
        assert_eq!(numbers, [("Low", -3), ("High", 7), ("Off", 8)]);
        assert_eq!(variants[0].docs, ["Nothing is quieter."]);
        let field = &variants[1].fields[0];
        assert_eq!(field.name, None);
        let of = &unit.exports.ty(field.of).structure;
        let byte = Structure::Integer {
            bits: 8,
            is_signed: false,
        };
        assert_eq!(*of, Ok(byte));
    });
}

/// What Rattle's compiler found of a type goes to each backend, which must not say more.
#[test]
fn what_threads_and_callers_can_do() {
    unit(&[LEVEL, GUARD, BUFFER], "", |unit, id| {
        let facts = [0, 1, 2].map(|at| {
            let (is_sync, is_send) = marks(unit, id, at);
            (is_sync, is_send, described(unit, id, at).is_linear())
        });
        assert_eq!(
            facts,
            [
                (true, true, false),
                (false, true, true),
                (false, true, false)
            ]
        );
        let own = unit.exports.function(id);
        let crossings: Vec<_> = own.parameters.iter().map(|it| it.crossing).collect();
        // Nothing drops a `Guard`, so whoever has one has to give it back.
        assert_eq!(
            crossings,
            [Crossing::Plain, Crossing::Handle, Crossing::Handle]
        );
        assert_eq!(
            unit.program[own.function.expect("it is lowered")].path,
            "c::f"
        );
        // Its destructor wakes a thread.
        assert_eq!(described(unit, id, 2).only_frees, Some(false));
        assert_eq!(described(unit, id, 0).only_frees, None);
        let own = unit.exports.destructors().into_iter().collect::<Vec<_>>();
        assert_eq!(own, ["c::impl-Drop-for-Buffer::drop"]);
    });
}

/// `Guard` and `Buffer` are `Send` and not `Sync`, so another thread can't have a `&` of one.
#[test]
fn what_threads_can_do_with_a_part() {
    let all = [
        (GUARD, (false, true)),
        (
            ("core::option::Option<t0>", r#""Option<Guard>" "c::Guard""#),
            (false, true),
        ),
        (("non_null", r#""&Guard" "c::Guard""#), (false, false)),
        (
            ("core::option::Option<t2>", r#""Option<&Guard>" "c::Guard""#),
            (false, false),
        ),
        (("non_null", r#""&mut Guard" "c::Guard""#), (false, true)),
        (("non_null", r#""&Level" "c::Level""#), (true, true)),
        // The crate says nothing of `Secret`.
        (("c::Secret", r#""Secret" "c::Secret""#), (false, false)),
    ];
    unit(&all.map(|it| it.0), "", |unit, id| {
        for (at, (it, own)) in all.into_iter().enumerate() {
            assert_eq!(marks(unit, id, at), own, "{it:?}");
        }
    });
}

/// The interfaces of two crates that use a third's type both have that. It is in the third's module, wherever that is listed.
#[test]
fn which_module_has_an_item() {
    let read = |name: &str, text: &str| rattle_fixtures::interface(name, text).expect("one");
    let shared = "public_type edge::Stream {\nsend\n}\npublic_type other::Late {\nsend\n}\n";
    let [lite, ietf, edge] = ["lite", "ietf", "edge"].map(|it| {
        let own = format!("public_fn {it}::f {{\nresult \"u32\"\n}}\n{shared}");
        read(it, &own)
    });
    let modules = [("one", &lite), ("two", &ietf), ("three", &edge)];
    let modules = modules.map(|(name, interface)| Module {
        name: Some(name),
        of: &interface.name,
        interface,
    });
    let schema = ExportSchema::new(modules.to_vec(), None, &[]);
    let homes = |path: &str| {
        let own = schema.homes(path).into_iter();
        own.filter_map(|it| it.name).collect::<Vec<_>>()
    };
    assert_eq!(homes("edge::Stream"), ["three"]);
    assert_eq!(homes("ietf::f"), ["two"]);
    // Nothing lists its crate, so a library has to say.
    assert_eq!(homes("other::Late"), ["one", "two", "three"]);
    assert!(homes("other::Early").is_empty());
}

/// The signature of a function of a `Vec` has only a `T`, and what that is says who has to drop it.
#[test]
fn an_element_that_somebody_drops() {
    let mir = r#"fn c::push<t0>(_0: non_null, _1: t0) -> unit { return 0:unit }
        type alloc::string::String { variant(raw_pointer, usize) }"#;
    let text = "public_fn c::push {\ngeneric \"T\"\nparameter all \"&mut Vec<T>\"\nparameter it \"T\"\nresult \"()\"\n}\n";
    let program = parse(mir).expect("MIR");
    let interface = rattle_fixtures::interface("c", text).expect("an interface");
    let modules = vec![Module {
        name: None,
        of: "c",
        interface: &interface,
    }];
    let mut types = Types::new(&program);
    let mut schema = ExportSchema::new(modules, None, &[]);
    let string = Type::Named("alloc::string::String".into(), Vec::new());
    for (element, ty, own) in [
        (Surface::String, string, Crossing::Handle),
        (
            Surface::Scalar("u32".into()),
            Type::Int(Int::U32),
            Crossing::Plain,
        ),
    ] {
        let ty = types.intern(ty);
        let id = schema
            .add(&mut types, "c::push", &[ty], Some(&element))
            .expect("c::push");
        let found = schema.function(id).parameters.iter().map(|it| it.crossing);
        let found: Vec<_> = found.collect();
        assert_eq!(found, [Crossing::Borrow { is_mut: true }, own]);
    }
}

fn checked(parameters: &[(&str, &str)], lines: &str) -> Result<(), String> {
    unit(parameters, lines, |unit, id| unit.exports.check_safe(id))
}

/// Only a backend whose callers prove nothing asks for this. The schema has the function either way.
#[test]
fn what_a_caller_would_have_to_prove() {
    assert_eq!(checked(&[LEVEL, BUFFER], "clause \"ensures\"\n"), Ok(()));
    for (lines, message) in [
        ("clause \"requires\"\n", "it has a `requires`"),
        ("unsafe\n", "it is `unsafe`"),
        ("clause \"ghost\"\n", "it has a `ghost`"),
        ("generic \"T\"\n", "its generic parameter or bound `T`"),
    ] {
        let error = checked(&[LEVEL], lines).expect_err(lines);
        assert!(error.contains(message), "{error}");
    }
}

/// A caller could forget one, wherever in a type it is.
#[test]
fn a_linear_type() {
    let inside = [
        GUARD,
        ("non_null", r#""&Guard" "c::Guard""#),
        ("c::Pair", r#""Pair" "c::Pair""#),
        ("non_null", r#""&mut Pair" "c::Pair""#),
    ];
    for it in inside {
        let error = checked(&[it], "").expect_err(it.1);
        assert!(
            error.contains("no translation for its `Guard`: it is linear"),
            "{it:?}: {error}"
        );
    }
}

/// Without a word of the crate that has it, a type may be linear. Whoever has it in a private field answers for it.
#[test]
fn a_type_without_a_shape() {
    for it in [
        ("c::Secret", r#""Secret" "c::Secret""#),
        ("non_null", r#""&Secret" "c::Secret""#),
        ("c::Open", r#""Open" "c::Open""#),
    ] {
        let error = checked(&[it], "").expect_err(it.1);
        let message = "no translation for its `Secret`: nothing says what it is";
        assert!(error.contains(message), "{it:?}: {error}");
    }
    let closed = ("c::Closed", r#""Closed" "c::Closed""#);
    assert_eq!(checked(&[BUFFER, closed], ""), Ok(()));
    // The same type is still refused where a caller can reach it too.
    let reached = ("c::Secret", r#""Secret" "c::Secret""#);
    checked(&[reached, closed], "").expect_err("the first");
    checked(&[closed, reached], "").expect_err("the second");
}

/// What no other language can have is an error where it is, and the rest of the function is still there.
#[test]
fn a_type_that_nothing_describes() {
    let odd = (
        "non_null",
        r#""&mut (dyn FnMut(u32) -> u32 + Unconditional + Drop)""#,
    );
    unit(&[LEVEL, odd], "", |unit, id| {
        let own = unit.exports.function(id);
        assert!(own.parameters[0].described.is_ok());
        assert_eq!(own.parameters[1].crossing, Crossing::Callback);
        let error = own.parameters[1].described.clone().expect_err("a callback");
        assert!(error.contains("a call through a `dyn`"), "{error}");
        let error = unit.exports.check_safe(id).expect_err("a callback");
        assert!(error.contains("a call through a `dyn`"), "{error}");
    });
}

#[test]
fn what_c_has_only_the_address_of() {
    let set = |it: &str| BTreeSet::from([it.to_string()]);
    let binding = Binding {
        opaque: set("c::A"),
        handles: set("c::B"),
        pointers: set("c::C"),
        ..Binding::default()
    };
    let schema = ExportSchema::new(Vec::new(), Some(&binding), &[]);
    let own = ["c::A", "c::B", "c::C", "c::D"].map(|it| schema.exposure(it));
    let all = [
        Exposure::Opaque,
        Exposure::Handle,
        Exposure::Pointer,
        Exposure::Shared,
    ];
    assert_eq!(own, all);
}

/// Every function that a proven crate gives to JavaScript, whose signatures no test wrote.
#[test]
fn a_proven_crate() {
    let folder = Path::new("../rattle/slab");
    let Package { program, interface } = proof::package(folder).expect("its package");
    let mut types = Types::new(&program);
    let modules = vec![Module {
        name: Some("slab"),
        of: "slab",
        interface: &interface,
    }];
    let mut schema = ExportSchema::new(modules, None, &[]);
    let paths: Vec<&String> = interface
        .functions
        .iter()
        .filter(|it| program.functions.contains_key(it.0))
        .map(|it| it.0)
        .collect();
    assert!(paths.len() > 20, "{paths:?}");
    let mut ids = Vec::new();
    for path in &paths {
        ids.push(schema.add(&mut types, path, &[], None).expect(path));
    }
    let unit = lower(types, schema, &Request::default());
    for (id, path) in ids.into_iter().zip(paths) {
        let own = unit.exports.function(id);
        let function = &unit.program[own.function.expect(path)];
        let signature = function.signature.as_ref().expect("its types");
        let types: Vec<_> = own.parameters.iter().map(|it| it.ty).collect();
        assert_eq!(
            (types, own.result.ty),
            (signature.parameters.clone(), signature.result)
        );
        // The numbers of types that a type has are those of types that are there.
        for it in own.parameters.iter().chain([&own.result]) {
            let known = it.described.clone().map(ExportedTypeId::index);
            assert!(
                known.is_ok_and(|it| it < unit.exports.types().count()),
                "{path}"
            );
        }
    }
}
