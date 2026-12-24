//! What a translator starts from, read from a proven crate without `mir2rs`. The tests of `mir2rs` cover the rest.

use rattle_ir::layout::Width;
use rattle_ir::proof::{self, HASH, INTERFACE};
use rattle_ir::surface::Surface;
use rattle_ir::types::{Type, Types};
use rattle_ir::{interface, parse};
use std::path::Path;

const SLAB: &str = "../rattle/slab";

#[test]
fn a_proven_crate() {
    let folder = Path::new(SLAB);
    let mir = proof::mir(folder).expect("its MIR");
    let program = parse::parse(&mir).expect("a program");
    let text = proof::interface(folder).expect("its interface");
    let interface = interface::parse("slab", &text).expect("an interface");

    let push = "slab::cache::impl-Cache::push";
    assert!(program.functions.contains_key(push), "MIR has no {push}");
    let push = &interface.functions[push];
    let owner = Surface::read(&push.owner.as_ref().expect("an owner").ty, None).expect("a type");
    let read = |it| Surface::read(it, Some(&owner)).expect("a type").rust();
    let parameters: Vec<String> = push.parameters.iter().map(|it| read(&it.ty)).collect();
    assert_eq!(parameters, ["GroupId", "&[u8]"]);
    assert_eq!(push.result.as_ref().map(read).as_deref(), Some("bool"));

    let mut types = Types::new(&program);
    let mut layout = |path: &str| {
        let id = types.intern(Type::Named(path.into(), Vec::new()));
        let it = types.layout(id, Width::Bits64).expect("a layout");
        (it.size, it.align)
    };
    // Two `u32` and a `bool`, and a `u32` and a `u64`.
    assert_eq!(layout("slab::cache::Frame"), (12, 4));
    assert_eq!(layout("slab::arena::GroupId"), (16, 8));
}

#[test]
fn texts_of_two_proofs() {
    let folder = tempfile::tempdir().expect("a folder");
    std::fs::create_dir(folder.path().join("mir")).expect("a folder");
    let copy = |file: &str| {
        let text = std::fs::read_to_string(Path::new(SLAB).join(file)).expect("a file");
        std::fs::write(folder.path().join(file), &text).expect("a file");
        text
    };
    let hashes = copy(HASH);
    let text = copy(INTERFACE);
    assert_eq!(proof::interface(folder.path()).as_ref(), Ok(&text));

    std::fs::write(folder.path().join(INTERFACE), text + "\n").expect("a file");
    let error = proof::interface(folder.path()).expect_err("another interface");
    assert!(error.contains("didn't come with this MIR"), "{error}");

    // The hash of nothing that this host has.
    let (own, _) = hashes.split_once("  program.mir").expect("a hash");
    let own = own.lines().last().expect("a hash");
    let other = hashes.replace(own, &"0".repeat(own.len()));
    std::fs::write(folder.path().join(HASH), other).expect("a file");
    let error = proof::mir(folder.path()).expect_err("no such MIR");
    assert!(error.contains("this host lacks the MIR 0000"), "{error}");
}

/// `c_abi_raw` declares functions of C's, and types that C has too.
#[test]
fn what_c_shares() {
    let folder = Path::new("../rattle/c_abi_models");
    let text = proof::interface(folder).expect("its interface");
    let read = interface::parse("c_abi_models", &text).expect("an interface");
    let first = &read.imports["c_abi_raw::first"];
    assert!(first.is_total && !first.is_unsafe);
    assert_eq!(first.parameters.len(), 1);
    assert_eq!(
        first.source,
        [
            "pub safe fn first(values: &[u32]) -> u32",
            "    requires { 0 < length values.now }",
            "    ensures { get_elem? values.now 0 ≡ Some result };"
        ]
    );
    let visit = &read.imports["c_abi_raw::call"].parameters[0].ty;
    assert_eq!(visit.text, "&mut Visit<'_>");
    assert_eq!(visit.paths, ["c_abi_raw::Visit"]);
    assert!(!read.functions.contains_key("c_abi_raw::first"));
    assert_eq!(read.types["c_abi_raw::Sample"].reprs, ["C"]);
    assert_eq!(read.types["c_abi_raw::Side"].reprs, ["u8"]);
    assert_eq!(
        interface::declared("c_abi_raw::first"),
        "c_abi_raw::extern-first"
    );
    let program = parse::parse(&proof::mir(folder).expect("its MIR")).expect("a program");
    for path in read.imports.keys() {
        let path = interface::declared(path);
        assert!(program.functions.contains_key(&path), "MIR has no {path}");
    }

    let one = "public_import c::f {\n    unsafe\n    source pub unsafe fn f();\n}\n";
    let read = interface::parse("c", one).expect("an interface");
    assert!(read.imports["c::f"].is_unsafe);
    let twice = "public_import c::f {\n}\npublic_import c::f {\n}\n";
    assert!(interface::parse("c", twice).is_err());
    let elsewhere = "public_fn c::f {\nsource pub fn f();\n}\n";
    let Err(error) = interface::parse("c", elsewhere) else {
        panic!("it is no import");
    };
    assert!(error.contains("only an import has its source"), "{error}");
}
