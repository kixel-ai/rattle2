//! What the sources of a crate say of it: whether each declares foreign code, and which of them only its program has. Both sides go by
//! the bytes alone.

use crate::checkout::{entries, files};
use crate::crates::pick;
use crate::plan::{Crate, Plan};
use crate::run::{World, even, started};
use crate::session::Policy;
use crate::simulate::{Random, toolchain};
use rattle_ir::modules;
use snek::Digest;
use snek::manifest;
use std::collections::{BTreeMap, BTreeSet};

/// The files of a crate with their texts, by their paths in its folder.
pub type Files = BTreeMap<String, Vec<u8>>;

/// What the Rattle says of these files, asked in this order: whether each declares foreign code, and whether only the program has it.
fn asked(files: &[(&String, &Vec<u8>)]) -> Vec<(bool, bool)> {
    let plan = Plan::new();
    let world = World {
        toolchain: toolchain(),
        policy: Policy::Afresh,
        jobs: 1,
        cached: 1,
        failing: 1,
    };
    let mut to = started(&plan, &world, &even(&plan));
    to.bytes.push(11);
    to.number(files.len());
    for (path, text) in files {
        to.text(path);
        let count = u32::try_from(text.len()).expect("a short text");
        to.bytes.extend(count.to_le_bytes());
        to.bytes.extend(*text);
    }
    let out = snek_standing::replay(&to.bytes);
    assert_eq!(out.len(), 2 * files.len());
    let (foreign, marks) = out.split_at(files.len());
    let both = foreign.iter().zip(marks);
    both.map(|it| (*it.0 == 1, *it.1 == 1)).collect()
}

/// The crate that the Rattle takes these files for, whoever planned it.
pub fn seen(folder: &str, files: &Files) -> Crate {
    let list: Vec<_> = files.iter().collect();
    let said = asked(&list);
    let of_program = list.iter().zip(&said).filter(|it| it.1.1);
    let mut in_src = list
        .iter()
        .zip(&said)
        .filter(|it| it.0.0.starts_with("src/"));
    Crate {
        folder: folder.to_owned(),
        name: manifest::normalize_name(folder).expect("a crate name"),
        files: files
            .iter()
            .map(|it| (it.0.clone(), Digest::of(it.1)))
            .collect(),
        below: Vec::new(),
        is_foreign: in_src.any(|it| it.1.0),
        of_program: of_program.map(|it| it.0.0.clone()).collect(),
    }
}

/// Asks both, the Rattle also with the files in another order.
fn same(files: &Files) -> Crate {
    let crate_ = seen("rattle/a", files);
    let sources = files.iter().filter(|it| it.0.starts_with("src/"));
    let sources: Files = sources.map(|it| (it.0.clone(), it.1.clone())).collect();
    assert_eq!(crate_.of_program, modules::of_program(&sources));
    let list: Vec<_> = files.iter().rev().collect();
    for ((path, text), (is_foreign, is_of_program)) in list.iter().zip(asked(&list)) {
        assert_eq!(is_foreign, modules::may_declare_foreign(text), "{path}");
        assert_eq!(is_of_program, crate_.of_program.contains(*path), "{path}");
    }
    crate_
}

#[test]
fn both_say_the_same_of_the_sources_here() {
    let (mut foreign, mut of_program) = (0, 0);
    for folder in entries().keys() {
        let said = same(&files(folder));
        // They only declare functions of Rattle's own, for a program to have the bodies.
        assert!(said.is_foreign || !["c_abi_raw", "cpython_raw"].contains(&folder.as_str()));
        foreign += usize::from(said.is_foreign);
        of_program += usize::from(!said.of_program.is_empty());
    }
    assert!(foreign > 0 && of_program > 0, "{foreign} {of_program}");
}

const PATHS: [&str; 17] = [
    "src/a.rt",
    "src/b.rt",
    "src/ab.rt",
    "src/a/mod.rt",
    "src/a/b.rt",
    "src/a/b/c.rt",
    "src/c_1.rt",
    "src/mod.rt",
    "src/mod/mod.rt",
    "src/.rt",
    "src/rt",
    "src/a.txt",
    "src/a.rts",
    "src/a",
    "specs/Lib.antt",
    "specs/a.rt",
    "src/lib.rt/a.rt",
];
/// What stands before, between and after the words that count.
const AROUND: [&str; 33] = [
    "", " ", "\n", "\t", ";", "/", "//", "// ", "\u{e9}", "_", "x", "9", "\r\n", "\u{b}", "\u{c}",
    "\u{a0}", "\"", "\"", "\"//\"", "'", "'\"'", "'\\''", "'\u{e9}'", "'a", "\\", "/*", "*/",
    "/*/", "*", "r\"", "r#\"", "\"#", "#",
];
const WORDS: [&str; 16] = [
    "mod",
    "mod",
    "a",
    "a",
    "b",
    "c_1",
    "ab",
    "main",
    "a.rt",
    "mod.rt",
    "b.rt",
    "extern",
    "extern",
    "\"Rattle\"",
    "\"C\"",
    "Rattle",
];

/// Mostly a list of modules, and else words in any order.
fn text(random: &mut Random) -> Vec<u8> {
    let mut text = String::new();
    for _ in 0..random.below(5) {
        if random.below(3) == 0 {
            let start = pick(
                &[
                    "",
                    "pub ",
                    "// ",
                    "_",
                    "/",
                    "\"https://a\"; ",
                    "/* a */ ",
                    "/* ",
                    "r#\"//\"#; ",
                    "'\"'; ",
                ],
                random,
            );
            let name = pick(&["a", "b", "c", "ab", "mod", "c_1", "main"], random);
            text.push_str(&format!("{start}mod {name};\n"));
        } else {
            for _ in 0..random.below(5) {
                text.push_str(pick(&AROUND, random));
                text.push_str(pick(&WORDS, random));
            }
            text.push_str(pick(&AROUND, random));
        }
    }
    let mut text = text.into_bytes();
    // A byte that is in no character.
    if random.below(20) == 0 {
        text.insert(random.below(text.len() + 1), 0xff);
    }
    text
}

fn paths(random: &mut Random) -> BTreeSet<&'static str> {
    let few = random.below(4) + 1;
    let mut some: BTreeSet<_> = PATHS
        .into_iter()
        .filter(|_| random.below(5) < few)
        .collect();
    some.extend(
        ["src/lib.rt", "src/main.rt"]
            .iter()
            .filter(|_| random.below(8) > 0),
    );
    some
}

#[test]
fn made_up_sources_say_the_same_to_both() {
    let mut random = Random(1);
    let mut seen = BTreeMap::<_, usize>::new();
    for _ in 0..10_000 {
        let paths = paths(&mut random).into_iter();
        let files: Files = paths.map(|it| (it.to_owned(), text(&mut random))).collect();
        let said = same(&files);
        let has_both = files.contains_key("src/lib.rt") && files.contains_key("src/main.rt");
        let is_source = |it: &&String| it.starts_with("src/") && it.ends_with(".rt");
        let sources = files.keys().filter(is_source).count();
        let kept = sources - said.of_program.len();
        for (what, is) in [
            ("foreign", said.is_foreign),
            ("not foreign", !said.is_foreign),
            ("one root", !has_both),
            ("only the library's root", has_both && kept == 1),
            ("named", has_both && kept > 1),
            ("named in turn", has_both && kept > 3),
        ] {
            *seen.entry(what).or_default() += usize::from(is);
        }
    }
    assert!(seen.values().all(|it| *it > 100), "{seen:?}");
}

/// Every text of a few bytes that count, before a module.
#[test]
fn every_short_start_says_the_same_to_both() {
    const BYTES: [&str; 9] = ["/", "*", "\"", "'", "\\", "#", "r", "\n", "\u{e9}"];
    let mut starts = vec![String::new()];
    for from in [0, 1, 10, 91, 820] {
        let longer = starts[from..].iter();
        let longer = longer.flat_map(|it| BYTES.map(|byte| format!("{it}{byte}")));
        let longer: Vec<_> = longer.collect();
        starts.extend(longer);
    }
    assert_eq!(starts.len(), 66_430);
    let root = |it: &String| format!("{it}; mod a;\n\"; mod b;\n*/ mod c;").into_bytes();
    let mut kinds = BTreeSet::new();
    for start in &starts {
        let modules = ["src/main.rt", "src/a.rt", "src/b.rt", "src/c.rt"];
        let mut files = Files::from(modules.map(|it| (it.to_owned(), Vec::new())));
        files.insert("src/lib.rt".to_owned(), root(start));
        let list: Vec<_> = files.iter().collect();
        let marked = asked(&list).into_iter().zip(&list).filter(|it| it.0.1);
        let of_program: BTreeSet<_> = marked.map(|it| it.1.0.clone()).collect();
        assert_eq!(of_program, modules::of_program(&files), "{start:?}");
        kinds.insert(of_program);
    }
    assert!(kinds.len() > 3, "{kinds:?}");
}

#[test]
fn any_byte_after_the_keyword_says_the_same_to_both() {
    let mut files = Files::new();
    for byte in 0..=255 {
        for rest in [&b""[..], b"\"Rattle\"", b" \"Rattle\" fn f();", b"\"C\""] {
            let text = [b"extern", &[byte][..], rest].concat();
            files.insert(format!("src/{}.rt", files.len()), text);
        }
    }
    same(&files);
}
