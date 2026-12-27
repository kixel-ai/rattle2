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
        fs::write(root.path().join("snek.toml"), "crates_dir = \"rattle\"\n")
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
fn listed_crates_merge_parts_for_c_and_python() {
    let fixture = Fixture::new();
    fixture.crate_from("kept", "kept", "");
    fixture.crate_from("slab", "slab", "");
    let folder = fixture.library(CRATES);
    let resolved = mir2rs::Library::read(&folder).expect("resolved crate folders");
    assert_eq!(resolved.crate_folders.len(), 2);
    assert!(resolved.crate_folders.contains_key("kept"));
    assert!(resolved.crate_folders.contains_key("slab"));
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
