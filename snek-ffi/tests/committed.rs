//! That Git has what `snek ffi` would write now: the lock of each library that has one, and what the C and C++ headers of the crate
//! of examples declare, for a review to read. Both need the crates' MIR, which `just fetch` gets.

#[path = "../replay/by_language.rs"]
mod by_language;
#[path = "../replay/refused.rs"]
mod refused;

use snek_ffi::Library;
use snek_ffi::lock::FILE;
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
        let library = snek_ffi::read(&folder).unwrap_or_else(|error| panic!("{error}"));
        let committed = fs::read_to_string(folder.join(FILE)).expect("the lock");
        assert!(
            committed == library.lock().text().expect("a text"),
            "{} isn't of this MIR: run `snek ffi {} --lang c --lock`",
            folder.join(FILE).display(),
            folder.file_name().unwrap_or_default().display()
        );
    }
}

fn boundary(put_back: Option<&str>) -> Result<Library, String> {
    refused::boundary(Path::new("../rattle/boundary"), put_back)
}

/// The package would lack what stands in, and not build.
#[test]
fn no_package_of_a_crate_with_a_stand_in() {
    let folder = Path::new("../rattle/boundary");
    let goal = snek_ffi::Goal::Speed;
    for refused in [
        snek_ffi::plain(folder, goal),
        snek_ffi::cargo(folder, "snek-std", goal),
    ] {
        let error = refused.expect_err("a refusal");
        assert!(error.contains("stands in for its crate clock"), "{error}");
    }
}

/// Each shape that no crate of ours needs is refused by its name, with the MIR of a function that has it.
#[test]
fn shapes_that_no_language_gets() {
    for (path, why) in refused::REFUSED {
        let error = boundary(Some(path)).err();
        let error = error.unwrap_or_else(|| panic!("{path} isn't refused"));
        assert!(error.contains(why), "{path}: {error}");
    }
}

/// Go and Python refuse what they have no binding for by its name too, and nothing else of all shapes.
#[test]
fn shapes_that_one_language_refuses() {
    let library = boundary(None).unwrap_or_else(|error| panic!("{error}"));
    let paths = python::Paths {
        runtime: String::new(),
        crates: String::new(),
    };
    for language in ["go", "python"] {
        let write = |left_out: &[&str]| match language {
            "go" => go::files_without(&library, left_out),
            _ => python::files_without(&library, &paths, left_out),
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
    let library = boundary(None).unwrap_or_else(|error| panic!("{error}"));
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
    let library = boundary(None).unwrap_or_else(|error| panic!("{error}"));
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
