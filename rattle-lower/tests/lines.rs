//! Where each statement is written, by what `rattle/lines` wrote, and the store that keeps it.

use rattle_lower::lines::{LINES, Lines, Parameter, Written, hash_file};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

fn joined(marks: &[(&str, &[Option<u64>])], written: &str) -> Result<Lines, String> {
    let marks = marks.iter().map(|it| (it.0.to_owned(), it.1.to_vec()));
    let folders = [
        ("/crates/slab/", "rattle/slab"),
        ("/rattle/rattle/library/", "library"),
    ];
    let folders = folders.map(|it| (it.0.to_owned(), it.1.to_owned()));
    Lines::joined(marks.collect::<BTreeMap<_, _>>(), written, &folders)
}

const WRITTEN: &str = "fn 1f slab::f\n/crates/slab/src/store.rt\n6\nnames self _ mut count\n100 7\n101 9\n\
     fn 2f core::g\n/rattle/rattle/library/core/src/num.rt\n-\nnames\n5 3\n";

fn both() -> Lines {
    let marks: [(&str, &[Option<u64>]); 3] = [
        (
            "slab::f",
            &[Some(101), None, Some(102), Some(100), Some(100)],
        ),
        ("core::g", &[Some(5)]),
        // Nothing says where it is.
        ("slab::unknown", &[Some(100)]),
    ];
    joined(&marks, WRITTEN).expect("it's what the compiler writes")
}

#[test]
fn a_mark_leads_to_the_line_that_the_compiler_says() {
    let lines = both().0;
    let expected = Written {
        file: "rattle/slab/src/store.rt".into(),
        line: Some(6),
        parameters: [("self", false), ("_", false), ("count", true)]
            .map(|(name, is_mutable)| Parameter {
                name: name.into(),
                is_mutable,
            })
            .into(),
        statements: vec![Some(9), None, None, Some(7), Some(7)],
    };
    assert_eq!(lines["slab::f"], expected);
    let expected = Written {
        file: "library/core/src/num.rt".into(),
        statements: vec![Some(3)],
        ..Written::default()
    };
    assert_eq!(lines["core::g"], expected);
    assert_eq!(lines.len(), 2);
}

#[test]
fn two_functions_with_one_name_are_told_apart_or_have_no_line() {
    let written = "fn 1f slab::f\n/crates/slab/src/a.rt\n6\nnames\n100 7\n\
         fn 2f slab::f\n/crates/slab/src/b.rt\n7\nnames\n100 8\n";
    let marks: [(&str, &[Option<u64>]); 2] =
        [("slab::f", &[Some(100)]), ("slab::f#2f", &[Some(100)])];
    let lines = joined(&marks, written).expect("it's what the compiler writes");
    assert!(!lines.0.contains_key("slab::f"));
    let own = &lines.0["slab::f#2f"];
    assert_eq!(own.file, "rattle/slab/src/b.rt");
    assert_eq!(own.statements, [Some(8)]);
}

#[test]
fn what_the_compiler_never_writes_is_refused() {
    let refused = |lines: &str| joined(&[("slab::f", &[Some(1)])], lines).is_err();
    let file = "fn 1f slab::f\n/crates/slab/src/a.rt\n";
    assert!(!refused(&format!("{file}-\nnames\n")));
    assert!(refused("slab::f\n/crates/slab/src/a.rt\n-\nnames\n"));
    assert!(refused("fn 1f slab::f\n"));
    assert!(refused(file));
    assert!(refused(&format!("{file}-\n")));
    assert!(refused(&format!("{file}x\nnames\n")));
    assert!(refused(&format!("{file}-\n1 1\n")));
    assert!(refused(&format!("{file}-\nnames\n1\n")));
    assert!(refused(&format!("{file}-\nnames mut\n")));
    assert!(refused(
        "fn 1f slab::f\n/crates/other/src/a.rt\n-\nnames\n1 1\n"
    ));
}

fn write(folder: &Path, name: &str, text: &str) {
    std::fs::write(folder.join(name), text).expect("the folder is ours");
}

/// Hashes as `just mir` writes them.
fn hashes(program: char, sources: char) -> String {
    let hash = |it: char| it.to_string().repeat(64);
    format!(
        "{}  rpkg.json\n{}  calls.txt\n{}  sources.sha256\n",
        hash(program),
        hash('c'),
        hash(sources)
    )
}

#[test]
fn the_store_gives_back_what_was_written_and_only_for_that_proof() {
    let folder = tempfile::tempdir().expect("a folder");
    let folder = folder.path();
    std::fs::create_dir(folder.join("mir")).expect("the folder is ours");
    write(folder, "mir/rpkg.sha256", &hashes('a', 'b'));
    let program = rattle_ir::parse::parse("fn slab::f() -> unit { block { block { block { block { return 0:unit } } } } } fn core::g() -> unit { return 0:unit }").unwrap();
    let refused = |help: &str| {
        let error = Lines::read_from(folder, folder, &program).expect_err(help);
        assert!(error.contains(help), "{error}");
    };
    refused("just lines");
    let text = both().text();
    assert!(text.contains("\n9 -*2 7*2\n"), "{text}");
    // Puts it into the store under its own hash, which the crate then has.
    let put = |text: &str| {
        let hash = Sha256::digest(text.as_bytes());
        let hash: String = hash.iter().map(|it| format!("{it:02x}")).collect();
        write(folder, &format!("{hash}.lines"), text);
        let file = hash_file(folder, &hash).expect("it has both hashes");
        write(folder, LINES, &file);
        hash
    };
    let hash = put(&text);
    assert_eq!(Lines::read_from(folder, folder, &program), Ok(both()));

    // A comment changes no MIR, and moves the lines below it.
    for (program, sources) in [('a', 'd'), ('d', 'b')] {
        write(folder, "mir/rpkg.sha256", &hashes(program, sources));
        refused("just lines");
    }
    write(folder, "mir/rpkg.sha256", &hashes('a', 'b'));
    let file = hash_file(folder, &hash).expect("it has both hashes");
    for cut in [&file[..file.len() - 1], &hash, ""] {
        write(folder, LINES, cut);
        refused("just lines");
    }
    write(folder, LINES, &file);
    write(
        folder,
        &format!("{hash}.lines"),
        &text.replace("9 -*2", "8 -*2"),
    );
    refused("is damaged");
    std::fs::remove_file(folder.join(format!("{hash}.lines"))).expect("it is ours");
    refused("snek fetch");

    for (from, to) in [
        ("9 -*2", "9 x"),
        ("9 -*2", "9 -*18446744073709551615"),
        ("9 -*2", "9 -*0"),
        ("9 -*2", "9 -*3"),
        ("6 self", "x self"),
        ("fn slab", "slab"),
    ] {
        assert!(text.contains(from), "{from}");
        put(&text.replace(from, to));
        assert!(
            Lines::read_from(folder, folder, &program).is_err(),
            "{from}"
        );
    }
}
