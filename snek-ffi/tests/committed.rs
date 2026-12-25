//! That Git has what `snek ffi` would write now: the lock of each library that has one, and what the C and C++ headers of the crate
//! of examples declare, for a review to read. Both need the crates' MIR, which `just fetch` gets.

#[path = "../replay/by_language.rs"]
mod by_language;
#[path = "../replay/refused.rs"]
mod refused;

use snek_ffi::lock::FILE;
use snek_ffi::rattle::names::Names;
use snek_ffi::{Caller, Library};
use snek_ffi::{go, python};
use std::fs;
use std::path::{Path, PathBuf};

/// Each folder below this one that has a lock.
fn locked(folder: &Path, found: &mut Vec<PathBuf>) {
    if folder.join(FILE).exists() {
        found.push(folder.to_path_buf());
    }
    for it in fs::read_dir(folder).expect("a folder") {
        let it = it.expect("an entry").path();
        if it.is_dir() && it.file_name().is_none_or(|it| it != "mir") {
            locked(&it, found);
        }
    }
}

#[test]
fn locks() {
    let mut folders = Vec::new();
    locked(Path::new("../rattle"), &mut folders);
    assert!(!folders.is_empty());
    // A library of several crates.
    assert!(Path::new("../ffi").join(FILE).exists());
    folders.push("../ffi".into());
    for folder in folders {
        let library = snek_ffi::read(&folder, Caller::C).unwrap_or_else(|error| panic!("{error}"));
        let committed = fs::read_to_string(folder.join(FILE)).expect("the lock");
        assert!(
            committed == library.lock().text().expect("a text"),
            "{} isn't of this MIR: run `snek ffi {} --lang c --lock`",
            folder.join(FILE).display(),
            folder.file_name().unwrap_or_default().display()
        );
    }
}

fn boundary(caller: Caller, put_back: Option<&str>) -> Result<Library, String> {
    snek_ffi::read_with(Path::new("../rattle/boundary"), caller, put_back)
}

/// Each shape that no crate of ours needs is refused by its name, with the MIR of a function that has it.
#[test]
fn shapes_that_no_language_gets() {
    for (path, why) in refused::REFUSED {
        let error = boundary(Caller::Rust, Some(path)).err();
        let error = error.unwrap_or_else(|| panic!("{path} isn't refused"));
        assert!(error.contains(why), "{path}: {error}");
    }
}

/// The generator of the C functions refuses what `snek.toml` says that it has no way to write, each by its name.
#[test]
fn shapes_that_c_does_not_get() {
    let mut names = Names::default();
    for it in ["boundary", "clock", "codec", "parcel"] {
        let folder = Path::new("../rattle").join(it);
        names.add(it, &folder).expect("a library");
    }
    let folder = Path::new("../rattle/boundary");
    let [all, own] = [Caller::C, Caller::Rust].map(|it| snek_ffi::refused(folder, it));
    let (all, own) = (all.expect("a list"), own.expect("a list"));
    let write = |put_back| {
        let library = boundary(Caller::C, put_back)?;
        snek_ffi::crossing(&library, &names)
    };
    assert!(write(None).is_ok(), "{:?}", write(None).err());
    for path in &all[own.len()..] {
        let error = write(Some(path.as_str())).err();
        let error = error.unwrap_or_else(|| panic!("{path} isn't refused"));
        assert!(error.contains("borrow"), "{path}: {error}");
    }
}

/// Go and Python refuse what they have no binding for by its name too, and nothing else of all shapes.
#[test]
fn shapes_that_one_language_refuses() {
    let [c, rust] = [Caller::C, Caller::Rust]
        .map(|it| boundary(it, None).unwrap_or_else(|error| panic!("{error}")));
    let paths = python::Paths {
        runtime: String::new(),
        crates: String::new(),
    };
    for language in ["go", "python"] {
        let write = |left_out: &[&str]| match language {
            "go" => go::files_without(&c, left_out),
            _ => python::files_without(&rust, &paths, left_out),
        };
        let refused = by_language::refused_by(language);
        assert!(write(refused).is_ok(), "{:?}", write(refused).err());
        for path in refused {
            let others: Vec<&str> = refused.iter().copied().filter(|it| it != path).collect();
            let error = write(&others).err();
            let error = error.unwrap_or_else(|| panic!("{path} isn't refused in {language}"));
            assert!(error.contains(path), "{path}: {error}");
        }
    }
}

#[test]
fn surface() {
    let library = boundary(Caller::C, None).unwrap_or_else(|error| panic!("{error}"));
    let outlines = [
        ("c", "h", library.outline()),
        ("cpp", "hpp", snek_ffi::cpp::outline(&library)),
    ];
    for (language, extension, outline) in outlines {
        let file = format!("surface/boundary.{extension}");
        let committed = fs::read_to_string(&file).expect("the surface");
        assert!(
            committed == outline.expect("an outline"),
            "snek-ffi/{file} isn't what {language} gets now: run \
             `cargo run -p snek-ffi --example replay -- --outline {language} rattle/boundary >snek-ffi/{file}`"
        );
    }
}

/// The leaf facts of real functions, as `(no_foreign_callback, no_block)`.
#[test]
fn leaves() {
    let library = boundary(Caller::C, None).unwrap_or_else(|error| panic!("{error}"));
    let expected = [
        ("mask", (true, true), "it only computes"),
        ("Journal::push", (true, false), "it allocates"),
        (
            "Vault::deposit",
            (false, false),
            "it takes a lock, so nothing proves that it ends",
        ),
        ("remaining", (false, false), "a stand-in has the clock"),
        ("count_if", (false, false), "it calls back"),
        (
            "halvings",
            (false, false),
            "Rattle doesn't know that it always ends",
        ),
    ];
    for (name, facts, why) in expected {
        let mut all = library.api.all().map(|(_, it)| it);
        let it = all.find(|it| it.path[1..].join("::") == name).expect(name);
        assert_eq!(
            (it.no_foreign_callback, it.no_block),
            facts,
            "{name}: {why}"
        );
    }
}
