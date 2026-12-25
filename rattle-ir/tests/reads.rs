//! What a translator starts from, read from a proven crate without `mir2rs`. The tests of `mir2rs` cover the rest.

use rattle_ir::interface;
use rattle_ir::layout::Width;
use rattle_ir::pkg::Package;
use rattle_ir::proof::{self, HASH};
use rattle_ir::surface::Surface;
use rattle_ir::types::{Type, Types};
use std::path::Path;

const SLAB: &str = "../rattle/slab";

#[test]
fn a_proven_crate() {
    let folder = Path::new(SLAB);
    let Package { program, interface } = proof::package(folder).expect("its package");

    let push = "slab::cache::impl-Cache::push";
    assert!(program.functions.contains_key(push), "MIR has no {push}");
    let push = &interface.functions[push];
    let owner = &push.owner.as_ref().expect("an owner").ty;
    let read = |it| Surface::read(it, Some(owner)).expect("a type").rust();
    let parameters: Vec<String> = push.parameters.iter().map(|it| read(&it.ty)).collect();
    assert_eq!(parameters, ["GroupId", "&[u8]"]);
    assert_eq!(read(&push.result), "bool");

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

/// The hash in Git is of the package itself, so no other one passes for it.
#[test]
fn another_package_than_the_proofs() {
    let folder = tempfile::tempdir().expect("a folder");
    let folder = folder.path();
    std::fs::create_dir(folder.join("mir")).expect("a folder");
    let commit = |hash: &str| {
        let text = format!("{hash}  {}\n", proof::PACKAGE);
        std::fs::write(folder.join(HASH), text).expect("a file");
    };
    let keep = |hash: &str, bytes: &[u8]| {
        std::fs::write(folder.join(proof::file_name(hash)), bytes).expect("a file");
    };
    let refused = |why: &str| {
        let error = proof::json_from(folder, folder).expect_err(why);
        assert!(error.contains(why), "{error}");
    };
    let json = proof::json(Path::new(SLAB)).expect("its package");
    let hash = proof::hash_of(&json);
    let packed = zstd::encode_all(&json[..], 1).expect("it fits");

    commit(&hash);
    refused(&format!("this host lacks the package {hash}"));
    keep(&hash, &packed);
    assert_eq!(proof::json_from(folder, folder).as_ref(), Ok(&json));
    // Bytes of another package, a part of it, and no compressed file.
    let other = zstd::encode_all(&b"{}"[..], 1).expect("it fits");
    for damaged in [&other[..], &packed[..packed.len() / 2], &json, b""] {
        keep(&hash, damaged);
        refused("is damaged");
    }
    // The package of another proof, under the hash that Git has.
    let old = "0".repeat(64);
    keep(&old, &packed);
    commit(&old);
    refused("is damaged");
    for none in ["", "0000", &"g".repeat(64)] {
        commit(none);
        refused("has no hash of rpkg.json");
    }
}

/// `c_abi_raw` declares functions of C's, and types that C has too.
#[test]
fn what_c_shares() {
    let folder = Path::new("../rattle/c_abi_models");
    let Package {
        program,
        interface: read,
    } = proof::package(folder).expect("its package");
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
    assert_eq!(visit.to_string(), "&mut Visit");
    assert!(visit.any(&|it| it.path() == Some("c_abi_raw::Visit")));
    assert!(!read.functions.contains_key("c_abi_raw::first"));
    assert_eq!(read.types["c_abi_raw::Sample"].reprs, ["C"]);
    assert_eq!(read.types["c_abi_raw::Side"].reprs, ["u8"]);
    assert_eq!(
        interface::declared("c_abi_raw::first"),
        "c_abi_raw::extern-first"
    );
    for path in read.imports.keys() {
        let path = interface::declared(path);
        assert!(program.functions.contains_key(&path), "MIR has no {path}");
    }
}
