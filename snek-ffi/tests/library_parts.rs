use snek_ffi::rattle::names::Names;
use snek_ffi::{Caller, read};
use std::fs;
use std::path::{Path, PathBuf};

struct Fixture {
    root: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("a fixture root");
        fs::write(root.path().join("snek.toml"), "crates-dir = \"rattle\"\n")
            .expect("a root manifest");
        Self { root }
    }

    fn crate_from(&self, name: &str, source: &str, extra: &str) {
        let source = fs::canonicalize(Path::new("../rattle").join(source)).expect("a source");
        let folder = self.root.path().join("rattle").join(name);
        fs::create_dir_all(&folder).expect("a crate folder");
        fs::copy(source.join("snek.toml"), folder.join("snek.toml")).expect("a manifest");
        let axioms = source.join("stand-ins.axioms");
        if axioms.exists() {
            fs::copy(axioms, folder.join("stand-ins.axioms")).expect("the contracts");
        }
        fs::OpenOptions::new()
            .append(true)
            .open(folder.join("snek.toml"))
            .expect("a manifest")
            .write_all(extra.as_bytes())
            .expect("manifest metadata");
        #[cfg(unix)]
        std::os::unix::fs::symlink(source.join("mir"), folder.join("mir")).expect("the MIR");
    }

    fn library(&self, text: &str) -> PathBuf {
        let folder = self.root.path().join("library");
        fs::create_dir_all(&folder).expect("a library folder");
        fs::write(folder.join("library.toml"), text).expect("a library manifest");
        folder
    }
}

use std::io::Write;

fn names() -> Names {
    let mut names = Names::default();
    for crate_name in ["kept", "slab"] {
        names
            .add(crate_name, &Path::new("../rattle").join(crate_name))
            .expect("crate names");
    }
    names
}

const CRATES: &str = r#"
name = "parts"

[[crates]]
crate = "kept"
exports = ["kept::cases::*"]

[[crates]]
crate = "slab"
exports = ["slab::cache::impl-Cache::new"]
"#;

#[test]
fn a_foreign_parameter_needs_a_name() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(
        folder.path().join("snek.toml"),
        "[rs]\nexports = [\"c::f\"]\n",
    )
    .unwrap();
    let package = rattle_fixtures::package(
        "c",
        "public_fn c::f {\nparameter _ \"u32\"\nresult \"u32\"\n}\n",
        "fn c::f(_0: u32) -> u32 { return _0 }",
    )
    .unwrap();
    let source = rattle_lower::library::Library::for_testing(
        folder.path(),
        rattle_ir::pkg::UnverifiedPackage::for_testing(package),
        None,
    )
    .unwrap();
    let error = snek_ffi::from_source(folder.path(), source, Caller::C, None)
        .err()
        .expect("no name for the binding");
    assert!(error.contains("parameter 1 has no name"), "{error}");
}

#[test]
fn listed_crates_merge_parts_for_c_and_python() {
    let fixture = Fixture::new();
    fixture.crate_from("kept", "kept", "");
    fixture.crate_from("slab", "slab", "");
    let folder = fixture.library(CRATES);
    let resolved = rattle_lower::library::Library::read(&folder).expect("resolved crate folders");
    assert_eq!(resolved.crate_folders().len(), 2);
    assert!(resolved.crate_folders().contains_key("kept"));
    assert!(resolved.crate_folders().contains_key("slab"));
    for caller in [
        Caller::C,
        Caller::Python,
        Caller::JavaScript,
        Caller::Kotlin,
    ] {
        let library = read(&folder, caller).expect("a library");
        assert_eq!(
            library.sources.parts.get("kept::cases::Reader"),
            Some(&String::from("u8"))
        );
        if matches!(caller, Caller::C | Caller::Python) {
            let made = match caller {
                Caller::C => snek_ffi::crossing(&library, &names()),
                Caller::Python => snek_ffi::python::crossing(&library, &names()),
                _ => unreachable!(),
            };
            assert!(made.is_ok(), "{made:?}");
        }
    }
}

#[test]
fn subset_exports_ignore_unused_parts() {
    let fixture = Fixture::new();
    fixture.crate_from("kept", "kept", "");
    fixture.crate_from("slab", "slab", "");
    let folder = fixture.library(
        r#"
name = "subset"
[[crates]]
crate = "kept"
exports = ["kept::cases::impl-Page::new", "kept::cases::impl-Page::push"]
[[crates]]
crate = "slab"
exports = ["slab::cache::impl-Cache::new"]
"#,
    );
    let library = read(&folder, Caller::C).expect("a subsetted library");
    assert!(library.sources.parts.is_empty());
}

#[test]
fn conflicting_parts_name_both_crates_and_metadata() {
    let fixture = Fixture::new();
    fixture.crate_from("kept", "kept", "");
    let kept = fixture.root.path().join("rattle/kept/snek.toml");
    let text = fs::read_to_string(&kept).expect("kept manifest");
    fs::write(
        kept,
        text.replace(
            "kept::cases::Reader\" = \"u8",
            "kept::cases::Reader\" = \"u16",
        ),
    )
    .expect("kept metadata");
    fixture.crate_from(
        "slab",
        "slab",
        "\n[ffi]\nparts = { \"kept::cases::Reader\" = \"u32\" }\n",
    );
    let folder = fixture.library(CRATES);
    let Err(error) = read(&folder, Caller::C) else {
        panic!("conflicting parts were accepted")
    };
    assert!(error.contains("kept"), "{error}");
    assert!(error.contains("slab"), "{error}");
    assert!(error.contains("kept::cases::Reader"), "{error}");
    assert!(error.contains("snek.toml"), "{error}");
}

#[test]
fn listed_may_panic_propagates_from_crate_metadata() {
    let fixture = Fixture::new();
    fixture.crate_from("boundary", "boundary", "");
    let folder = fixture.library(
        r#"
name = "panic"
[[crates]]
crate = "boundary"
exports = ["boundary::cases::mask"]
"#,
    );
    let library = read(&folder, Caller::C).expect("a library");
    assert!(!library.api.may_panic.is_empty());
}

#[test]
fn only_exports_of_a_crate_that_may_panic_are_recorded() {
    let fixture = Fixture::new();
    fixture.crate_from("kept", "kept", "");
    fixture.crate_from("slab", "slab", "");
    let kept = fixture.root.path().join("rattle/kept/snek.toml");
    let text = fs::read_to_string(&kept).expect("kept manifest");
    assert_eq!(text.matches("\n[ffi]\n").count(), 1);
    let text = text.replace("\n[ffi]\n", "\n[ffi]\nmay-panic = true\n");
    fs::write(kept, text).expect("kept metadata");
    let folder = fixture.library(
        r#"
name = "panic"
[[crates]]
crate = "slab"
exports = ["slab::cache::impl-Cache::new", "slab::cache::impl-Cache::used"]
[[crates]]
crate = "kept"
exports = ["kept::cases::impl-Page::push"]
"#,
    );
    let library = read(&folder, Caller::C).expect("a library");
    let listed: Vec<_> = library
        .api
        .may_panic
        .iter()
        .map(|it| it.join("::"))
        .collect();
    assert_eq!(listed, ["panic::kept::Page::push"]);
    let abi = snek_ffi::abi::Abi::new(&library.api, &library.name).expect("its ABI");
    let text = snek_ffi::header::header(&abi).text;
    assert_eq!(text.matches("may-panic:").count(), 1, "{text}");
    let after = text.split_once("may-panic:").expect("the note").1;
    let (_, after) = after.split_once("*/").expect("the end of the comment");
    let declared = after.split_once(';').expect("a declaration").0;
    assert!(declared.contains("panic_kept_Page_push("), "{declared}");
    // The proof of the glue has the same line: the other crate's exports keep theirs.
    let files = snek_ffi::crossing(&library, &names()).expect("its glue");
    let glue: String = (files.iter())
        .filter(|(path, _)| path.ends_with(".rt"))
        .map(|(_, text)| text.as_str())
        .collect();
    assert!(glue.contains("#![never_panics]"), "{glue}");
    assert_eq!(glue.matches("panics_only_if { ⊤ }").count(), 1, "{glue}");
    let clause = |export: &str| {
        let (_, after) = glue.split_once(&format!("fn {export}(")).expect(export);
        let (_, after) = after.split_once("panics_only_if { ").expect("a clause");
        after.chars().next().expect("a proposition")
    };
    assert_eq!(clause("panic_kept_Page_push"), '⊤');
    assert_eq!(clause("panic_slab_Cache_new"), '⊥');
}

/// A crate's calls that a task can run are the library's, but for those that it doesn't export.
#[test]
fn listed_async_functions_that_the_library_exports() {
    let fixture = Fixture::new();
    fixture.crate_from("lent", "lent", "");
    let folder = fixture.library(
        r#"
name = "tasks"
[[crates]]
crate = "lent"
exports = ["lent::cases::taken"]
"#,
    );
    let library = read(&folder, Caller::C).expect("a library");
    let paths: Vec<_> = (library.api.async_functions.iter())
        .map(|it| it.function.path.join("::"))
        .collect();
    assert_eq!(paths, ["tasks::lent::taken"]);

    // One that the crate itself doesn't have is a mistake.
    let manifest = fixture.root.path().join("rattle/lent/snek.toml");
    let text = fs::read_to_string(&manifest).expect("a manifest");
    let text = text.replace(
        "async-functions = [",
        "async-functions = [\"lent::cases::takn\", ",
    );
    fs::write(manifest, text).expect("a manifest");
    let error = read(&folder, Caller::C).err().expect("a refusal");
    assert!(
        error.contains("no export at `lent::cases::takn`"),
        "{error}"
    );
}

/// Only the crate of an async function has to be free of panics, not all others of its library.
#[test]
fn async_functions_of_a_crate_that_may_panic_are_refused() {
    let fixture = Fixture::new();
    fixture.crate_from("lent", "lent", "");
    fixture.crate_from("slab", "slab", "");
    let folder = fixture.library(
        r#"
name = "tasks"
[[crates]]
crate = "lent"
exports = ["lent::cases::taken"]
[[crates]]
crate = "slab"
"#,
    );
    let panics = |name: &str| {
        let manifest = fixture.root.path().join(format!("rattle/{name}/snek.toml"));
        let text = fs::read_to_string(&manifest).expect("a manifest");
        let text = match text.contains("[ffi]\n") {
            true => text.replace("[ffi]\n", "[ffi]\nmay-panic = true\n"),
            false => text + "\n[ffi]\nmay-panic = true\n",
        };
        fs::write(manifest, text).expect("a manifest");
    };
    panics("slab");
    let library = read(&folder, Caller::C).expect("a library");
    assert_eq!(library.api.async_functions.len(), 1);
    assert!(!library.api.may_panic.is_empty());
    panics("lent");
    let error = read(&folder, Caller::C).err().expect("a refusal");
    assert!(
        error.contains("async function `tasks::lent::taken`: its crate may panic"),
        "{error}"
    );
}

#[test]
fn single_crate_unknown_parts_still_refuses() {
    let fixture = Fixture::new();
    fixture.crate_from("kept", "kept", "");
    let kept = fixture.root.path().join("rattle/kept/snek.toml");
    let text = fs::read_to_string(&kept).expect("kept manifest");
    fs::write(
        kept,
        text.replace("kept::cases::Reader", "kept::cases::Missing"),
    )
    .expect("kept metadata");
    let folder = fixture.root.path().join("rattle/kept");
    let Err(error) = read(&folder, Caller::C) else {
        panic!("unknown parts were accepted")
    };
    assert!(error.contains("kept::cases::Missing"), "{error}");
}

/// A library that lists several crates leaves out what each of them refuses.
#[test]
fn listed_refusals_apply_to_the_library() {
    let fixture = Fixture::new();
    fixture.crate_from(
        "kept",
        "kept",
        "refused-by-python = [\"kept::cases::sum\"]\n",
    );
    fixture.crate_from(
        "slab",
        "slab",
        "\n[ffi]\nrefused = [\"slab::cache::impl-Cache::new\", \"slab::cache::impl-Cache::used\"]\n",
    );
    let folder = fixture.library(&CRATES.replace(
        "\"slab::cache::impl-Cache::new\"",
        "\"slab::cache::impl-Cache::new\", \"slab::cache::impl-Cache::touch\"",
    ));
    for (caller, refused) in [
        (Caller::C, vec!["slab::cache::impl-Cache::new"]),
        (
            Caller::Python,
            vec!["kept::cases::sum", "slab::cache::impl-Cache::new"],
        ),
    ] {
        assert_eq!(snek_ffi::refused(&folder, caller).unwrap(), refused);
        let library = read(&folder, caller).expect("a library");
        let has = |path: &str| library.sources.functions.values().any(|it| it == path);
        assert!(!has("slab::cache::impl-Cache::new"));
        assert_eq!(has("kept::cases::sum"), caller == Caller::C);
    }
    let slab = fixture.root.path().join("rattle/slab/snek.toml");
    let text = fs::read_to_string(&slab).unwrap();
    let text = text.replace("\"slab::cache::impl-Cache::used\"]", "\"slab::missing\"]");
    fs::write(&slab, text).unwrap();
    let error = read(&folder, Caller::C).err().expect("a refusal");
    assert!(error.contains("doesn't export slab::missing"), "{error}");
}

#[test]
fn a_key_of_another_name_is_refused() {
    for key in ["avx2_roots = []", "stand_ins = {}"] {
        let fixture = Fixture::new();
        fixture.crate_from("kept", "kept", "");
        let folder = fixture.root.path().join("rattle/kept");
        let file = folder.join("snek.toml");
        let text = fs::read_to_string(&file).unwrap();
        fs::write(&file, text.replace("[rs]\n", &format!("[rs]\n{key}\n"))).unwrap();
        let error = read(&folder, Caller::C).err().expect("a refusal");
        assert!(error.contains("unknown field"), "{error}");
    }
}

/// The declarations of `snek js` for the same types, which `mir2llvm/tests/web/lists.mts` checks there, and the table that `native.mjs`
/// tells a word of 64 bits from an `u64` by. A native library has no list of numbers of 128 bits.
#[test]
fn numeric_lists_are_typed_arrays_in_javascript() {
    let all = [
        ("i8", "Int8Array"),
        ("u8", "Uint8Array"),
        ("i16", "Int16Array"),
        ("u16", "Uint16Array"),
        ("i32", "Int32Array"),
        ("u32", "Uint32Array"),
        ("i64", "BigInt64Array"),
        ("u64", "BigUint64Array"),
        ("f32", "Float32Array"),
        ("f64", "Float64Array"),
        ("isize", "I64[]"),
        ("usize", "U64[]"),
        ("bool", "boolean[]"),
    ];
    let mut exports = Vec::new();
    let mut interface = String::new();
    let mut mir =
        "type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
        type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
        type alloc::alloc::Global { variant() }\n"
            .to_string();
    for (name, _) in all {
        exports.push(format!("\"c::same_{name}\""));
        interface += &format!(
            "public_fn c::same_{name} {{\nparameter it \"Vec<{name}>\"\nresult \"Vec<{name}>\"\n}}\n"
        );
        mir += &format!(
            "fn c::same_{name}(_0: t3) -> t3 {{ term t0 = {name} term t1 = alloc::alloc::Global
                term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\" term t3 = alloc::vec::Vec<t0, t1, t2> return _0 }}\n"
        );
    }
    let folder = tempfile::tempdir().unwrap();
    let manifest = format!("[rs]\nexports = [{}]\n", exports.join(", "));
    fs::write(folder.path().join("snek.toml"), manifest).unwrap();
    let source = rattle_lower::library::Library::for_testing(
        folder.path(),
        rattle_ir::pkg::UnverifiedPackage::for_testing(
            rattle_fixtures::package("c", &interface, &mir).unwrap(),
        ),
        None,
    )
    .unwrap();
    let library = snek_ffi::from_source(folder.path(), source, Caller::JavaScript, None).unwrap();
    let files = snek_ffi::native::node(&library).unwrap();
    let file = |name: &str| &files.iter().find(|(path, _)| path == name).unwrap().1;
    let declared = file("index.d.mts");
    let table: serde_json::Value = serde_json::from_str(file("index.json")).unwrap();
    for (name, gives) in all {
        let line = format!("\"split\"(value: Vec_{name}): {gives};");
        assert!(declared.contains(&line), "no {line} in {declared}");
        let of = table["names"].as_array().unwrap().iter();
        let of = of.into_iter().position(|it| it == name).expect(name);
        assert_eq!(table["types"][of]["word"], name.ends_with("size"), "{name}");
    }
}

/// The bindings have the names, and their glue still finds Rattle's own.
#[test]
fn bindings_have_the_names_of_the_types() {
    let types = |line: &str| {
        let fixture = Fixture::new();
        fixture.crate_from("kept", "kept", &format!("\n[rs.types]\n{line}\n"));
        fixture.crate_from("slab", "slab", "");
        (fixture.library(CRATES), fixture)
    };
    let (folder, fixture) = types("\"kept::cases::Page\" = \"Sheet\"");
    for folder in [folder, fixture.root.path().join("rattle/kept")] {
        for caller in [Caller::C, Caller::Python, Caller::Kotlin] {
            let library = read(&folder, caller).expect("a library");
            let name = |path: &str| {
                let found = library.sources.types.iter().find(|it| it.1 == path);
                found.expect(path).0.last().expect("a name").clone()
            };
            assert_eq!(name("kept::cases::Page"), "Sheet");
            assert_eq!(name("kept::cases::Reader"), "Reader");
            let files = snek_ffi::files(&library).expect("bindings");
            let text: String = files.iter().map(|it| it.1.as_str()).collect();
            assert!(text.contains("Sheet") && !text.contains("Page"), "{text}");
            if caller == Caller::C {
                let glue = snek_ffi::crossing(&library, &names()).expect("glue");
                let glue: String = glue.iter().map(|it| it.1.as_str()).collect();
                assert!(glue.contains("kept::Page"), "{glue}");
                assert!(!glue.contains("kept::Sheet"), "{glue}");
            }
        }
    }
    // It has a class of its own that is called so.
    let (folder, _fixture) = types("\"kept::cases::Page\" = \"Handle\"");
    let library = read(&folder, Caller::Kotlin).expect("a library");
    let error = snek_ffi::kotlin::files(&library).expect_err("a taken name");
    assert!(error.contains("Handle"), "{error}");
}
