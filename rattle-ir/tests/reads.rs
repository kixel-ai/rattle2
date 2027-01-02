//! What a translator starts from, read from a proven crate without `mir2rs`. The tests of `mir2rs` cover the rest.

use rattle_ir::interface;
use rattle_ir::layout::Width;
use rattle_ir::pkg::Package;
use rattle_ir::proof::{self, HASH};
use rattle_ir::surface::Surface;
use rattle_ir::types::{Type, Types};
use std::path::Path;

const SLAB: &str = "../rattle/slab";

/// Encode a zstd frame made only of RFC 8878 §3.1.1 raw blocks. The test data is intentionally not compressed, so these tests do not
/// need zstd's C build just to create their fixture.
fn raw_zstd(bytes: &[u8]) -> Vec<u8> {
    const BLOCK: usize = 128 * 1024;
    let size = u32::try_from(bytes.len()).expect("the package fits a zstd frame");
    let mut frame = Vec::with_capacity(9 + bytes.len() + bytes.len() / BLOCK * 3 + 3);
    frame.extend_from_slice(&[0x28, 0xb5, 0x2f, 0xfd]);
    // FCS flag 2 (four-byte content size), single-segment, no checksum or dictionary.
    frame.push(0xa0);
    frame.extend_from_slice(&size.to_le_bytes());
    if bytes.is_empty() {
        frame.extend_from_slice(&1u32.to_le_bytes()[..3]);
        return frame;
    }
    for (index, chunk) in bytes.chunks(BLOCK).enumerate() {
        let last = index + 1 == bytes.len().div_ceil(BLOCK);
        let header =
            (u32::try_from(chunk.len()).expect("the raw block fits") << 3) | u32::from(last);
        frame.extend_from_slice(&header.to_le_bytes()[..3]);
        frame.extend_from_slice(chunk);
    }
    frame
}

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
        std::fs::write(folder.join("mir/sources.sha256"), b"").expect("sources");
        let source = proof::hash_of(b"");
        let text = format!("{text}{source}  sources.sha256\n");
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
    let packed = raw_zstd(&json);

    commit(&hash);
    refused(&format!("this host lacks the package {hash}"));
    keep(&hash, &packed);
    assert_eq!(proof::json_from(folder, folder).as_ref(), Ok(&json));
    // Bytes of another package, a part of it, and no compressed file.
    let other = raw_zstd(b"{}");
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

#[test]
fn a_merge_skewed_mir_folder_is_refused() {
    let folder = tempfile::tempdir().expect("a folder");
    let mir = folder.path().join("mir");
    std::fs::create_dir(&mir).expect("a folder");
    let sources = b"source";
    std::fs::write(mir.join("sources.sha256"), sources).expect("sources");
    let calls = b"calls";
    std::fs::write(mir.join("calls.txt"), calls).expect("calls");
    let hashes = format!(
        "{}  rpkg.json\n{}  calls.txt\n{}  sources.sha256\n",
        "0".repeat(64),
        proof::hash_of(calls),
        proof::hash_of(sources)
    );
    std::fs::write(folder.path().join(HASH), hashes).expect("hashes");
    std::fs::write(mir.join("calls.txt"), b"changed").expect("tamper");
    let error = proof::committed(folder.path()).expect_err("tampered sibling");
    assert!(error.contains("calls.txt"), "{error}");
}

#[test]
fn a_mir_folder_without_sources_hash_is_refused() {
    let folder = tempfile::tempdir().expect("a folder");
    let mir = folder.path().join("mir");
    std::fs::create_dir(&mir).expect("a folder");
    let hashes = format!("{}  rpkg.json\n", "0".repeat(64));
    std::fs::write(folder.path().join(HASH), hashes).expect("hashes");
    let error = proof::committed(folder.path()).expect_err("missing sources");
    assert!(error.contains("sources.sha256"), "{error}");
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

#[test]
fn option_references_are_rust_only() {
    for access in [interface::Access::Shared, interface::Access::Unique] {
        let ty = interface::Type::Reference {
            access,
            lifetime: "'_".into(),
            target: Box::new(interface::Type::Named {
                path: interface::OPTION.into(),
                lifetimes: Vec::new(),
                arguments: vec![interface::Type::Scalar("u64".into())],
            }),
        };
        let surface = Surface::read_for_rust(&ty, None).expect("Rust accepts Option references");
        let expected = if access == interface::Access::Unique {
            "&mut Option<u64>"
        } else {
            "&Option<u64>"
        };
        assert_eq!(surface.rust(), expected);
        let error =
            Surface::read(&ty, None).expect_err("non-Rust backends refuse Option references");
        assert!(error.contains("only Rust has a rule"), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}
