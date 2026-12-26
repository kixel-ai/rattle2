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
use std::collections::BTreeSet;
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

/// The package would lack what stands in, and not build.
#[test]
fn no_package_of_a_crate_with_a_stand_in() {
    let folder = Path::new("../rattle/boundary");
    let goal = snek_ffi::Goal::Speed;
    let error = snek_ffi::plain(folder, goal).expect_err("a refusal");
    assert!(error.contains("stands in for its crate clock"), "{error}");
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

/// The crates in rattle/ that have a library for others, with those below them.
fn all_names() -> Names {
    let mut names = Names::default();
    let mut left = vec![PathBuf::from("../rattle")];
    while let Some(folder) = left.pop() {
        for it in fs::read_dir(folder).expect("a folder") {
            let it = it.expect("an entry").path();
            if it.join("src/lib.rt").exists() {
                let name = it.file_name().and_then(|it| it.to_str());
                names.add(name.expect("a name"), &it).expect("a library");
            } else if it.is_dir() && !it.join("src").exists() {
                left.push(it);
            }
        }
    }
    names
}

/// The C functions that Rattle proves are what `snek ffi` writes now, and no body has an `unsafe`: what each of the runtime's types
/// promises then holds, whatever is written here.
#[test]
fn glue() {
    let names = all_names();
    for given in [
        "rattle/boundary",
        "rattle/lent",
        "rattle/moq_wire",
        "rattle/slab",
        "ffi",
        "snek-ffi/replay/sessions",
    ] {
        let library = snek_ffi::read(&Path::new("..").join(given), Caller::C)
            .unwrap_or_else(|error| panic!("{error}"));
        let files = snek_ffi::crossing(&library, &names).unwrap_or_else(|error| panic!("{error}"));
        let mut folders = BTreeSet::new();
        for (path, text) in &files {
            let path = Path::new("../rattle").join(path);
            let given = given.trim_start_matches("rattle/");
            assert!(
                fs::read_to_string(&path).is_ok_and(|it| it == *text),
                "{} isn't what is written now: run `snek ffi {given} --lang c`, then `just mir --upload {}`",
                path.display(),
                snek_ffi::rattle::crate_of(&library.name)
            );
            if path
                .extension()
                .is_some_and(|it| it == "rt" || it == "antt")
            {
                folders.insert(path.parent().expect("a folder").to_path_buf());
            }
        }
        // Not a file that nothing writes any more either.
        for it in folders
            .iter()
            .flat_map(|it| fs::read_dir(it).expect("a folder"))
        {
            let path = it.expect("an entry").path();
            let is_written = |(it, _): &(String, String)| path == Path::new("../rattle").join(it);
            assert!(
                files.iter().any(is_written),
                "{} is left over",
                path.display()
            );
            let text = fs::read_to_string(&path).expect("a source");
            for (number, line) in text.lines().enumerate() {
                let is_said = [
                    "pub unsafe fn ",
                    "#[unsafe(defines(",
                    "unsafe extern \"Rattle\" {",
                ]
                .iter()
                .any(|it| line.starts_with(it));
                let code = line.split("//").next().unwrap_or_default();
                assert!(
                    is_said || !code.contains("unsafe"),
                    "{}:{} may forge what the types promise",
                    path.display(),
                    number + 1
                );
            }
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
