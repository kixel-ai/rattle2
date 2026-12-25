use super::*;
use crate::manifest::{Entry, Root};
use std::string::ToString;

fn manifest(crates: &[(&str, &str)]) -> Manifest {
    let digest = Digest::of(b"");
    let root: Root = toml::from_str(&format!(
        "targets = []\nrepository = \"o/r\"\nupstream = {{}}\n[rattle]\ncommit = \"{}\"\ncompiler = \"{digest}\"\n\
         stdlib = {{ release = \"r\", sha256 = \"{digest}\" }}\n",
        "a".repeat(40)
    ))
    .unwrap();
    let entry = |it: &str| toml::from_str::<Entry>(it).unwrap();
    let crates = crates.iter().map(|it| (it.0.to_string(), entry(it.1)));
    Manifest::new(root, crates.collect::<Vec<_>>()).unwrap()
}

#[test]
fn a_file_is_of_the_innermost_crate() {
    let manifest = manifest(&[("a", ""), ("a/b", ""), ("ab", "")]);
    for (path, of) in [
        ("rattle/a/src/lib.rt", Some(("a", "src/lib.rt"))),
        ("rattle/a/b/src/lib.rt", Some(("a/b", "src/lib.rt"))),
        ("rattle/ab/x", Some(("ab", "x"))),
        ("rattle/a", None),
        ("rattle/abc/x", None),
        ("a/x", None),
    ] {
        let found = Listed::new(&manifest, path.to_owned()).of;
        let of = of.map(|it| (it.0.to_owned(), it.1.to_owned()));
        assert_eq!(found, of, "{path}");
    }
}

#[test]
fn the_files_of_an_image_are_at_or_below_its_paths() {
    let listed: BTreeSet<_> = ["a", "a.c", "b/c", "b/d/e", "bc"]
        .map(str::to_owned)
        .into();
    let (files, missing) = of_image(&listed, &["a", "b", "c", "b/d", "b/d/e/f"]);
    assert_eq!(files, ["a", "b/c", "b/d/e"]);
    assert_eq!(missing, ["c", "b/d/e/f"]);
}

#[test]
fn a_program_that_calls_foreign_code_has_to_name_it() {
    let of = |path: &str, is_foreign| Crate {
        folder: "rattle/a".to_owned(),
        files: BTreeMap::from([(path.to_owned(), Digest::of(b""))]),
        below: Vec::new(),
        is_foreign,
        of_program: BTreeSet::new(),
    };
    let (library, program) = (of("src/lib.rt", true), of("src/main.rt", false));
    let crates = [library.clone(), program.clone()];
    assert!(lacks_image(&crates, false));
    assert!(!lacks_image(&crates, true));
    assert!(!lacks_image(core::slice::from_ref(&program), false));
    assert!(!lacks_image(&[program, library], false));
    assert!(!lacks_image(&[], false));
}

#[test]
fn a_program_comes_from_what_can_change_it() {
    let manifest = manifest(&[("a", ""), ("b", "deps = [\"a\"]")]);
    let of_programs = BTreeMap::from([("a".to_owned(), BTreeSet::from(["src/m.rt".to_owned()]))]);
    let program = |has_cases| Program {
        folder: "b",
        chain: &["a".to_owned(), "b".to_owned()],
        has_cases,
        of_programs: &of_programs,
    };
    let counts = |path: &str, has_cases| {
        let listed = Listed::new(&manifest, path.to_owned());
        program(has_cases).comes_from(&listed)
    };
    for path in [
        "rattle/print.sh",
        "rattle/mirtext/src/main.rt",
        "rattle/a/src/lib.rt",
        "rattle/a/proofs/Lib.antt",
        "rattle/b/src/m.rt",
        "rattle/b/cases.py",
        "rattle/b/LICENSES",
        "rattle/b/native/a.h",
    ] {
        assert!(counts(path, true), "{path}");
    }
    for path in [
        "print.sh",
        "rattle/print.sh2",
        "rattle/a/src/m.rt",
        "rattle/a/cases.py",
        "rattle/b/api.json",
        "rattle/b/bugs.py",
        "rattle/b/snek.toml",
        "rattle/b/LICENSE",
        "rattle/b/imports.axioms",
        "rattle/b/mir/interface.txt",
        "rattle/b/src/README.md",
        "rattle/b/native/a.c",
        "rattle/c/src/lib.rt",
    ] {
        assert!(!counts(path, true), "{path}");
    }
    assert!(counts("rattle/cases.py", false) && !counts("rattle/cases.py", true));
}
