//! Crates, manifests and texts that aren't there, with what is hard to tell apart.

use crate::plan::Crate;
use crate::question::{crate_of, image, is_foreign, is_left_out, sources};
use crate::simulate::{Random, file};
use std::collections::{BTreeMap, BTreeSet};

/// How often each thing was seen.
type Seen = BTreeMap<&'static str, usize>;

fn see(seen: &mut Seen, what: &'static str, is: bool) {
    *seen.entry(what).or_default() += usize::from(is);
}

fn all_seen(seen: &Seen, times: usize) {
    println!("{seen:?}");
    let rare: Vec<_> = seen.iter().filter(|it| *it.1 < times).collect();
    assert!(rare.is_empty(), "{rare:?}");
}

fn one<'a>(random: &mut Random, of: &[&'a str]) -> &'a str {
    of[random.below(of.len())]
}

const PATHS: [&str; 19] = [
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
    "src/main.rt",
    "src/lib.rt",
];

/// What stands before, between and after the words that count.
const AROUND: [&str; 16] = [
    "", " ", "\n", "\t", ";", "/", "//", "// ", "\u{e9}", "_", "x", "9", "\r\n", "\u{b}", "\u{c}",
    "\"",
];
const WORDS: [&str; 18] = [
    "mod",
    "mod",
    "mod",
    "a",
    "a",
    "b",
    "c_1",
    "ab",
    "c",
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
            let start = one(random, &["", "pub ", "// ", "_", "/"]);
            let name = one(random, &["a", "b", "c", "ab", "mod", "c_1", "main"]);
            text.push_str(&format!("{start}mod {name};\n"));
        } else {
            for _ in 0..random.below(5) {
                text.push_str(one(random, &AROUND));
                text.push_str(one(random, &WORDS));
            }
            text.push_str(one(random, &AROUND));
        }
    }
    let mut text = text.into_bytes();
    // A byte that is in no character.
    if random.below(20) == 0 {
        text.insert(random.below(text.len() + 1), 0xff);
    }
    text
}

/// Some of the paths, and mostly the roots.
fn paths(random: &mut Random) -> BTreeSet<String> {
    let few = random.below(4) + 1;
    let roots = ["src/main.rt", "src/lib.rt"];
    let some = PATHS.iter().filter(|it| {
        let is_root = roots.contains(it);
        random.below(if is_root { 8 } else { 5 }) < if is_root { 7 } else { few }
    });
    some.map(|it| (*it).to_owned()).collect()
}

#[test]
fn both_read_made_up_crates() {
    let mut random = Random(1);
    let mut seen = Seen::new();
    for _ in 0..20_000 {
        let files: BTreeMap<_, _> = paths(&mut random)
            .into_iter()
            .map(|it| (it, text(&mut random)))
            .collect();
        let said = crate_of("rattle/x/a", &files);
        let has_both = files.contains_key("src/lib.rt") && files.contains_key("src/main.rt");
        let sources = files
            .keys()
            .filter(|it| it.starts_with("src/") && it.ends_with(".rt"));
        let kept = sources.filter(|it| !said.of_program.contains(*it)).count();
        see(&mut seen, "foreign", said.is_foreign);
        see(&mut seen, "not foreign", !said.is_foreign);
        see(&mut seen, "no library", !has_both);
        see(&mut seen, "only its root", has_both && kept == 1);
        see(&mut seen, "named", has_both && kept > 1);
        see(&mut seen, "named in turn", has_both && kept > 3);
        see(
            &mut seen,
            "library's main",
            has_both && !said.of_program.contains("src/main.rt"),
        );
        see(&mut seen, "elsewhere", files.contains_key("specs/a.rt"));
    }
    all_seen(&seen, 200);
}

#[test]
fn both_find_foreign_code_in_made_up_texts() {
    let mut random = Random(2);
    let mut seen = Seen::new();
    for _ in 0..40_000 {
        let text = text(&mut random);
        let has = text.windows(6).any(|it| it == b"extern");
        let is = is_foreign(&text);
        see(&mut seen, "none", !has);
        see(&mut seen, "ours", has && !is);
        see(&mut seen, "foreign", is);
    }
    // With every byte after it.
    for byte in 0..=255 {
        for rest in [&b""[..], b"\"Rattle\"", b" \"Rattle\" fn f();", b"\"C\""] {
            is_foreign(&[b"extern", &[byte][..], rest].concat());
        }
    }
    all_seen(&seen, 500);
}

#[test]
fn both_leave_out_made_up_programs() {
    let mut random = Random(3);
    let mut seen = Seen::new();
    for _ in 0..5_000 {
        let crates: Vec<_> = (0..random.below(4))
            .map(|_| Crate {
                folder: one(&mut random, &["rattle/a", "rattle/x/b", "b", "a/"]).to_owned(),
                files: paths(&mut random)
                    .into_iter()
                    .map(|it| (it, file("")))
                    .collect(),
                below: Vec::new(),
                is_foreign: random.below(3) == 0,
                of_program: BTreeSet::new(),
            })
            .collect();
        let has_image = random.below(3) == 0;
        let is = is_left_out(&crates, has_image);
        let calls = crates.iter().any(|it| it.is_foreign);
        let is_program = crates
            .last()
            .is_some_and(|it| it.files.contains_key("src/main.rt"));
        see(&mut seen, "left out", is);
        see(&mut seen, "none", crates.is_empty());
        see(
            &mut seen,
            "a library",
            calls && !has_image && !crates.is_empty() && !is_program,
        );
        see(&mut seen, "with an image", calls && is_program && has_image);
        see(
            &mut seen,
            "without foreign code",
            !calls && is_program && !has_image,
        );
    }
    all_seen(&seen, 50);
}

#[test]
fn both_find_the_files_of_made_up_images() {
    const PLACES: [&str; 12] = [
        "a", "a.c", "a/b", "a/b/c", "a/bc", "ab", "b", "b/c", "b0", "A", "\u{e9}", "a b",
    ];
    let mut random = Random(4);
    let mut seen = Seen::new();
    for _ in 0..20_000 {
        let mut some = |of: usize| -> Vec<_> {
            let some = PLACES.iter().filter(|_| random.below(6) < of);
            some.map(|it| (*it).to_owned()).collect()
        };
        let (listed, mut paths) = (some(3).into_iter().collect::<BTreeSet<_>>(), some(1));
        paths.reverse();
        let (found, missing) = image(&listed, &paths);
        see(&mut seen, "found", found > 0);
        see(&mut seen, "not all", found < listed.len());
        see(&mut seen, "more than named", found > paths.len());
        see(&mut seen, "missing", missing > 0);
    }
    all_seen(&seen, 500);
}

const ROOT: &str = r#"
targets = ["host"]
repository = "o/r"
[rattle]
commit = "0123456789abcdef0123456789abcdef01234567"
compiler = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
[rattle.stdlib]
release = "r"
sha256 = "1123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
[upstream.moq]
url = "https://github.com/moq-dev/moq"
[upstream.moq.pins]
main = "0123456789abcdef0123456789abcdef01234567"
"#;

/// What of a program is kept.
const KEPT: [&str; 7] = [
    "",
    "[rs]\nexports = []\ninterpreted = []",
    "[rs]\nexports = [\"a::z\", \"a::a\"]\ninterpreted = [\"a::b\", \"a::c\"]\nshown = [\"d\"]\ncalls = \"a::calls\"",
    "[c]\nopaque = []\ninterpreted = [\"a::b\"]\n[c.exports]\nz = \"a::z\"\ny = \"a::a\"",
    "[c]\nopaque = []\nshown = [\"d\", \"e\"]\ncalls = \"a::calls\"\n[c.exports]\nz = \"a::z\"",
    "[js]\n[js.exports]\n\"a::z\" = \"z\"\n\"a::a\" = \"y\"",
    "[js]\ncalls = \"a::calls\"\n[js.exports]\n\"a::z\" = \"z\"\n[js.vec]\ncopy = [\"a::copy\"]\nany = [\"a::any\"]",
];

/// Files of a crate, some of which don't count.
const INSIDE: [&str; 24] = [
    "src/lib.rt",
    "src/main.rt",
    "src/a.rt",
    "srcs/a.rt",
    "src",
    "specs/Lib.antt",
    "lemmas/A.antt",
    "proofs/A.antt",
    "cases.py",
    "x/cases.py",
    "cases.py/a",
    "api.json",
    "bugs.py",
    "snek.toml",
    "LICENSE",
    "LICENSES",
    "imports.axioms",
    "mir/a.mir",
    "mirs/a.mir",
    "README.md",
    "native/a.c",
    "native/a.h",
    "a.cc",
    "mir",
];
const OURS: [&str; 20] = [
    "rattle/cases.py",
    "rattle/print.sh",
    "rattle/print.sh/a",
    "rattle/print.shx",
    "rattle/interpret.sh",
    "rattle/interpret/a.rs",
    "rattle/interpreter",
    "rattle/mirtext",
    "rattle/steps.py",
    "cases.py",
    "print.sh",
    "mirtext/a",
    "rattle",
    "rattle/",
    "rattle/.md",
    "README.md",
    "rattle/z/src/lib.rt",
    "rattlea/src/lib.rt",
    "a/src/lib.rt",
    "rattle/a.rt",
];

/// The files that make a manifest, or nearly do.
fn entries(random: &mut Random) -> BTreeMap<String, String> {
    let mut entries = BTreeMap::new();
    let mut names: Vec<&str> = Vec::new();
    for folder in ["a", "a/b", "ab", "x/c", "x/c/d"] {
        if random.below(3) == 0 {
            continue;
        }
        let deps: Vec<_> = names.iter().filter(|_| random.below(2) == 0).collect();
        let deps: Vec<_> = deps.iter().map(|it| format!("\"{it}\"")).collect();
        let odd = one(random, &[""; 40]).to_owned()
            + if random.below(60) == 0 {
                "\nodd = 1"
            } else {
                ""
            };
        entries.insert(
            folder.to_owned(),
            format!("deps = [{}]\n{}{odd}", deps.join(", "), one(random, &KEPT)),
        );
        names.push(folder);
    }
    entries
}

#[test]
fn both_say_what_made_up_programs_come_from() {
    let mut random = Random(5);
    let mut seen = Seen::new();
    for _ in 0..4_000 {
        let entries = entries(&mut random);
        let mut listed: BTreeSet<_> = (0..random.below(8))
            .map(|_| one(&mut random, &OURS).to_owned())
            .collect();
        for folder in entries.keys() {
            for _ in 0..random.below(12) {
                listed.insert(format!("rattle/{folder}/{}", one(&mut random, &INSIDE)));
            }
        }
        let of_programs: BTreeMap<_, _> = entries
            .keys()
            .map(|folder| {
                let some = ["src/main.rt", "src/a.rt", "src/lib.rt"];
                let some = some.iter().filter(|_| random.below(3) == 0);
                (folder.clone(), some.map(|it| (*it).to_owned()).collect())
            })
            .collect();
        let Some(texts) = sources(ROOT, &entries, &listed, &of_programs) else {
            see(&mut seen, "no manifest", true);
            continue;
        };
        for (folder, text) in &texts {
            let own = format!("  rattle/{folder}/");
            let others = entries.keys().filter(|it| *it != folder);
            let others = others.filter(|it| text.contains(&format!("  rattle/{it}/src")));
            see(&mut seen, "own files", text.contains(&own));
            see(&mut seen, "of a library", others.count() > 0);
            see(
                &mut seen,
                "its own cases",
                text.contains(&format!("{own}cases.py\n")),
            );
            see(
                &mut seen,
                "the cases for all",
                text.contains("  rattle/cases.py\n"),
            );
            see(
                &mut seen,
                "what prints it",
                text.contains("  rattle/print.sh"),
            );
            see(&mut seen, "only its settings", text.lines().count() == 1);
        }
    }
    // One of each kind changes what is said, so none can be forgotten.
    let said: BTreeSet<_> = KEPT
        .iter()
        .map(|it| {
            let entries = BTreeMap::from([("a".to_owned(), (*it).to_owned())]);
            sources(ROOT, &entries, &BTreeSet::new(), &BTreeMap::new()).expect("a manifest")["a"]
                .clone()
        })
        .collect();
    assert_eq!(said.len(), KEPT.len());
    all_seen(&seen, 20);
}
