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
    assert!(library.may_panic);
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
