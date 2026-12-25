//! What all manifests say together, beside what `snek` makes of them.

use crate::answer::Answer;
use crate::simulate::Random;
use crate::{Seen, check, manifests, root};
use snek::manifest::{Entry, Error, Manifest, Root, name_of};
use std::collections::{BTreeMap, BTreeSet};

/// The file at the root, and each crate's with its folder.
#[derive(Clone)]
pub struct Files {
    pub root: String,
    pub crates: Vec<(String, String)>,
}

fn ours() -> Files {
    Files {
        root: std::fs::read_to_string(root().join("snek.toml")).expect("the root's"),
        crates: manifests(),
    }
}

/// What `[rs]` or `[c]` says of what is printed.
#[derive(Debug, PartialEq)]
struct Wanted {
    exports: Vec<String>,
    interpreted: Vec<String>,
    shown: Vec<String>,
    calls: Option<String>,
}

/// What `[js]` says that JavaScript can call.
#[derive(Debug, PartialEq)]
struct Js {
    exports: Vec<String>,
    of_vec: Vec<String>,
    calls: Option<String>,
}

#[derive(Debug, PartialEq)]
struct Foreign {
    image: String,
    sources: Vec<String>,
    axioms: String,
    stack: u64,
}

#[derive(Debug, PartialEq)]
struct One {
    deps: Vec<String>,
    rs: Option<(Option<String>, Wanted)>,
    c: Option<Wanted>,
    js: Option<Js>,
    foreign: Option<Foreign>,
    answers: Option<String>,
    /// The folders that it is proved with.
    chain: Vec<String>,
}

#[derive(Debug, PartialEq)]
struct Whole {
    /// The repository, the commit, the compiler, the release and its hash.
    root: Vec<String>,
    pins: BTreeSet<Vec<String>>,
    crates: BTreeMap<String, One>,
}

/// What is wrong, as far as both say it, and what they name.
#[derive(Debug, Clone, PartialEq)]
pub struct Wrong {
    kind: &'static str,
    names: Vec<String>,
    /// The line, of what is wrong on one.
    line: Option<usize>,
}

fn wrong(kind: &'static str, names: &[&str]) -> Wrong {
    Wrong {
        kind,
        names: names.iter().map(|it| (*it).to_owned()).collect(),
        line: None,
    }
}

/// Those that `serde` or the `toml` crate finds, of which both say the line.
fn on_line(kind: &'static str, line: usize) -> Wrong {
    Wrong {
        line: Some(line),
        ..wrong(kind, &[])
    }
}

fn maybe(answer: &mut Answer) -> Option<String> {
    (answer.byte() == 1).then(|| answer.text())
}

fn wanted(answer: &mut Answer) -> Wanted {
    Wanted {
        exports: answer.list(Answer::text),
        interpreted: answer.list(Answer::text),
        shown: answer.list(Answer::text),
        calls: maybe(answer),
    }
}

/// What `rattle/snek_manifest` says, by the numbers in its `replay.rt`.
fn replay(files: &Files) -> Result<Whole, Wrong> {
    let mut input = Vec::new();
    let mut add = |text: &str| {
        input.extend(u32::try_from(text.len()).expect("short").to_le_bytes());
        input.extend(text.bytes());
    };
    add(&files.root);
    for (folder, text) in &files.crates {
        add(folder);
        add(text);
    }
    let mut answer = Answer(snek_manifest::replay(&input).into_iter());
    let folder = |at: usize| files.crates[at].0.as_str();
    let answered = match answer.byte() {
        0 => Err(fault(files, &mut answer)),
        1 => Err(match answer.byte() {
            0 => {
                answer.count();
                wrong("name", &[])
            }
            1 | 2 => wrong("same", &[folder(answer.count())]),
            3 => {
                answer.count();
                wrong("no pin", &[&answer.text()])
            }
            4 => wrong("no dep", &[folder(answer.count()), &answer.text()]),
            5 => {
                let way = answer.list(Answer::count);
                let last = way.last().expect("a cycle");
                let cycle = way.iter().skip_while(|it| *it != last);
                wrong("cycle", &cycle.map(|it| folder(*it)).collect::<Vec<_>>())
            }
            6 => wrong("no stand-in", &[folder(answer.count()), &answer.text()]),
            7 => wrong("two commits", &[folder(answer.count()), &answer.text()]),
            _ => {
                let (it, harness) = (answer.count(), answer.text());
                wrong("sources", &[folder(it), folder(answer.count()), &harness])
            }
        }),
        _ => Ok(whole(files, &mut answer)),
    };
    assert_eq!(answer.0.next(), None);
    answered
}

fn whole(files: &Files, answer: &mut Answer) -> Whole {
    let root = answer.list(Answer::text);
    let pins = answer
        .list(|it| it.list(Answer::text))
        .into_iter()
        .collect();
    let mut crates = answer.list(|it| One {
        deps: it.list(Answer::text),
        rs: (it.byte() == 1).then(|| (maybe(it), wanted(it))),
        c: (it.byte() == 1).then(|| wanted(it)),
        js: (it.byte() == 1).then(|| Js {
            exports: it.list(Answer::text),
            of_vec: it.list(Answer::text),
            calls: maybe(it),
        }),
        foreign: (it.byte() == 1).then(|| Foreign {
            image: it.text(),
            sources: it.list(Answer::text),
            axioms: it.text(),
            stack: it.number(),
        }),
        answers: maybe(it),
        chain: Vec::new(),
    });
    assert_eq!(crates.len(), files.crates.len());
    for it in &mut crates {
        let chain = answer.list(Answer::count);
        it.chain = chain
            .into_iter()
            .map(|it| files.crates[it].0.clone())
            .collect();
        // Rust sorts them.
        if let Some(c) = &mut it.c {
            c.exports.sort();
        }
        if let Some(js) = &mut it.js {
            js.exports.sort();
        }
    }
    let folders = files.crates.iter().map(|it| it.0.clone());
    Whole {
        root,
        pins,
        crates: folders.zip(crates).collect(),
    }
}

/// What each number of `replay.rt` from 2 on says is wrong.
const NAMES: [&str; 14] = [
    "unknown", "unknown", "value", "twice", "twice", "name", "word", "commit", "path", "roles",
    "roles", "oracle", "oracle", "roles",
];

/// What is wrong in one file. Its line has to be there, and to have what is said to be wrong.
fn fault(files: &Files, answer: &mut Answer) -> Wrong {
    let (file, line) = (answer.count(), answer.count());
    let text = match file {
        0 => &files.root,
        _ => &files.crates[file - 1].1,
    };
    let shown = line
        .checked_sub(1)
        .and_then(|it| text.split('\n').nth(it))
        .unwrap_or_default();
    let why = answer.byte();
    match why {
        0 => {
            let (why, _) = (answer.byte(), answer.byte());
            return wrong(if why < 8 { "only ours" } else { "toml" }, &[]);
        }
        1 => return wrong("lacks", &[&answer.text()]),
        _ => {}
    }
    let is_header = shown.trim_start().starts_with('[');
    let kind = NAMES[usize::from(why) - 2];
    match why {
        // A header.
        2 | 5 => assert!(is_header, "line {line} of {text}"),
        _ => {}
    }
    match kind {
        "unknown" | "value" | "twice" => on_line(kind, line),
        _ => wrong(kind, &[]),
    }
}

/// What serde says of a file, by its message.
fn unread(text: &str, why: &toml::de::Error) -> Wrong {
    let message = why.message();
    let starts = |it: &str| message.starts_with(it);
    if starts("missing field `") {
        return wrong("lacks", &[message.split('`').nth(1).expect("its name")]);
    }
    let kind = if starts("unknown field") {
        "unknown"
    } else if starts("duplicate key") {
        "twice"
    } else if starts("invalid type")
        || starts("invalid value")
        || starts("unknown variant")
        || starts("invalid length")
        // A number for the name of a runner.
        || starts("wanted string or table")
        || starts("not the 64 lowercase digits")
    {
        "value"
    } else {
        return wrong("toml", &[]);
    };
    let at = why.span().expect("where it is").start;
    on_line(kind, text[..at].matches('\n').count() + 1)
}

fn refused(why: &Error) -> Wrong {
    match why {
        Error::BadName(_) => wrong("name", &[]),
        Error::BadCommit(_) => wrong("commit", &[]),
        Error::BadWord(_) => wrong("word", &[]),
        Error::Same(_, [_, folder]) => wrong("same", &[folder]),
        Error::NoDep(it, dep) => wrong("no dep", &[it, dep]),
        Error::Cycle(way) => wrong("cycle", &way.iter().map(String::as_str).collect::<Vec<_>>()),
        Error::NoStandIn(it, name) => wrong("no stand-in", &[it, name]),
        Error::BadPath(..) => wrong("path", &[]),
        Error::ForeignRs(_) | Error::OtherThanC(..) | Error::BadJs(_) => wrong("roles", &[]),
        Error::BadOracle(it, why) => {
            let words: Vec<&str> = why.split(' ').collect();
            match words[..] {
                ["wants", path, "of", "two", "commits"] => wrong("two commits", &[it, path]),
                ["wants", "other", "sources", "for", harness, "than", other] => {
                    let other = other.strip_prefix("rattle/").expect("a folder");
                    wrong("sources", &[other, it, harness])
                }
                _ => wrong("oracle", &[]),
            }
        }
        Error::NoPin(it, _) => wrong("no pin", &[it]),
        other => panic!("{other}"),
    }
}

/// What `snek` reads of one file.
pub type Read = Result<Entry, Wrong>;

/// The entries that were read before, since a damaged set has one other file.
pub type Known = BTreeMap<String, Read>;

fn rust(files: &Files, known: &mut Known) -> Result<Whole, Wrong> {
    let root: Root = toml::from_str(&files.root).map_err(|it| unread(&files.root, &it))?;
    let mut entries = Vec::new();
    for (folder, text) in &files.crates {
        let entry = known
            .entry(text.clone())
            .or_insert_with(|| toml::from_str(text).map_err(|it| unread(text, &it)));
        entries.push((folder.clone(), entry.clone()?));
    }
    let manifest = Manifest::new(root, entries).map_err(|it| refused(&it))?;
    let root = manifest.root();
    let mut crates = BTreeMap::new();
    for folder in manifest.crates() {
        let rs = manifest.rs(folder).map(|it| {
            let wanted = Wanted {
                exports: it.exports.clone(),
                interpreted: it.interpreted.clone(),
                shown: it.shown.clone(),
                calls: it.calls.clone(),
            };
            (it.package.clone(), wanted)
        });
        let c = manifest.c(folder).map(|it| Wanted {
            exports: it.exports.keys().cloned().collect(),
            interpreted: it.interpreted.clone(),
            shown: it.shown.clone(),
            calls: it.calls.clone(),
        });
        let js = manifest.js(folder).map(|it| {
            let exports: Vec<_> = it.exports.keys().cloned().collect();
            let of_vec = it.functions().split_off(exports.len());
            let calls = it.calls.clone();
            Js {
                exports,
                of_vec,
                calls,
            }
        });
        let foreign = manifest.foreign(folder).map(|it| Foreign {
            image: it.image.clone(),
            sources: it.sources.clone(),
            axioms: it.axioms.clone(),
            stack: it.stack.into(),
        });
        let text = &files.crates.iter().find(|it| it.0 == folder).expect("it").1;
        let one = One {
            deps: known[text].as_ref().expect("read").deps.clone(),
            rs,
            c,
            js,
            foreign,
            answers: manifest.oracle(folder).and_then(|it| it.answers.clone()),
            chain: manifest.chain(folder).expect("it is there"),
        };
        crates.insert(folder.to_owned(), one);
    }
    let pins = root.upstream.iter().flat_map(|(upstream, it)| {
        let names = it.pins.keys();
        names.map(move |name| vec![upstream.clone(), name.clone()])
    });
    Ok(Whole {
        root: vec![
            root.repository.clone(),
            root.rattle.commit.clone(),
            root.rattle.compiler.to_string(),
            root.rattle.stdlib.release.clone(),
            root.rattle.stdlib.sha256.to_string(),
        ],
        pins: pins.collect(),
        crates,
    })
}

/// `serde` takes a table's values without their keys too, as in `js = [["a"]]`, and a list of tables as a value, as in `benches = []`.
/// We take neither, by the name of the key.
fn is_by_place(text: &str) -> bool {
    let table: toml::Table = toml::from_str(text).expect("read by the other");
    let tables = ["rs", "c", "js", "foreign", "oracle"];
    let is_list =
        |table: &toml::Table, name: &str| table.get(name).is_some_and(toml::Value::is_array);
    let is_list_in = |first: &str, name: &str| {
        let first = table.get(first).and_then(toml::Value::as_table);
        first.is_some_and(|it| is_list(it, name))
    };
    tables.iter().any(|it| is_list(&table, it))
        || is_list_in("js", "vec")
        || (!text.contains("[[rs.benches]]") && is_list_in("rs", "benches"))
}

/// One change can put two things wrong, such as a key with another name, which is unknown and which the table lacks. Each says the one
/// that it comes to first.
const BOTH: [(&str, &str); 12] = [
    ("unknown", "toml"),
    ("unknown", "lacks"),
    ("unknown", "twice"),
    ("unknown", "value"),
    ("value", "twice"),
    ("path", "lacks"),
    ("no pin", "sources"),
    ("no pin", "two commits"),
    ("oracle", "sources"),
    ("sources", "two commits"),
    ("two commits", "sources"),
    ("oracle", "no pin"),
];

/// How much may be wrong in files, and so how much of it both have to say alike.
#[derive(Clone, Copy, PartialEq)]
pub enum Faults {
    Any,
    /// One change was made. Of more than one key that this makes wrong, we say the first and `serde` one by its name.
    OneChange,
    /// Nothing else is wrong, so the lines are the same too.
    One,
}

/// Both read the same of them, or refuse them both.
pub fn compare(files: &Files, faults: Faults, known: &mut Known, seen: &mut Seen) {
    let (ours, theirs) = (replay(files), rust(files, known));
    let shown = || {
        let crates = files.crates.iter();
        let crates = crates.map(|(folder, text)| format!("---- {folder}\n{text}"));
        format!(
            "{}\n{}",
            files.root,
            crates.take(8).collect::<Vec<_>>().join("\n")
        )
    };
    let name = match (ours, theirs) {
        (Ok(ours), Ok(theirs)) => {
            assert_eq!(ours, theirs, "{}", shown());
            "read"
        }
        (Err(it), _) if it.kind == "only ours" => "only ours",
        // What they read by place can still not go with the rest.
        (Err(it), Ok(_) | Err(Wrong { kind: "roles", .. }))
            if it.kind == "unknown" && files.crates.iter().any(|it| is_by_place(&it.1)) =>
        {
            "by place"
        }
        (Err(ours), Err(theirs)) => {
            // More than one crate can use what isn't there, or have a stand-in that is for nothing.
            let is_any = ["no dep", "no stand-in"].contains(&ours.kind) || faults != Faults::One;
            let is_same = ours == theirs
                || is_any && ours.kind == theirs.kind
                || BOTH.contains(&(ours.kind, theirs.kind));
            assert!(
                faults == Faults::Any || is_same,
                "{ours:?} {theirs:?}: {}",
                shown()
            );
            if is_same {
                *seen.entry("the same").or_default() += 1;
            }
            ours.kind
        }
        (ours, theirs) => panic!("{ours:?} {theirs:?}: {}", shown()),
    };
    *seen.entry(name).or_default() += 1;
}

#[test]
fn both_make_the_same_of_our_manifests() {
    let mut seen = Seen::new();
    compare(&ours(), Faults::One, &mut Known::new(), &mut seen);
    check(&seen, &[("read", 1)]);
}

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

pub fn a_root() -> String {
    format!(
        r#"targets = ["host", "wasm32"]
repository = "kixel-ai/rattle2"

[rattle]
commit = "{COMMIT}"
compiler = "{DIGEST}"

[rattle.stdlib]
release = "stdlib-1"
sha256 = "{DIGEST}"

[upstream.moq]
url = "https://github.com/moq-dev/moq"

[upstream.moq.pins]
main = "{COMMIT}"
old = "{COMMIT}"

[upstream."b c"]
url = ""

[upstream."b c".pins]
"d.e" = "{COMMIT}"
"#
    )
}

/// Lines of which some may be there, below a header.
type Table = (&'static str, &'static [&'static str]);

const RS: [Table; 6] = [
    (
        "[rs]",
        &[
            "interpreted = [\"a::c\", \"a::d\"]",
            "calls = \"a::e\"",
            "shown = [\"a\"]",
            "avx2 = true",
            "targets = [\"asan\", \"simd\"]",
        ],
    ),
    ("[rs.wrappers]", &["\"a::b\" = [\"host\"]", "b = []"]),
    ("[rs.stand-ins]", &[]),
    (
        "[[rs.benches]]\npackage = \"x\"",
        &[
            "checkout = \"moq.main\"",
            "pairs = [[\"a\", \"b\"]]",
            "threads = []",
        ],
    ),
    (
        "[[rs.benches]]\npackage = \"../x\"\nharness = \"x/y\"",
        &[
            "name = \"z\"",
            "checkout = \"b c.d.e\"",
            "threads = [[\"a\", \"b\"], [\"\", \"\"]]",
        ],
    ),
    ("[js]", &["refused = [\"a\"]"]),
];
const C: [Table; 3] = [
    (
        "[c]",
        &[
            "opaque = [\"a\"]",
            "handles = [\"a\", \"b\"]",
            "pointers = [\"a\"]",
            "sources = [\"a.c\", \"b/c.c\"]",
            "host = [\"a\"]",
            "interpreted = [\"a\"]",
            "calls = \"a\"",
            "shown = [\"a\", \"b\"]",
        ],
    ),
    ("[c.exports]", &["f = \"a::f\"", "e = \"a::e\""]),
    ("[c.imports]", &["g = \"a::g\""]),
];
/// The last two each have something that JavaScript can call, so one of them has to be there.
const JS: [Table; 3] = [
    ("[js]", &["calls = \"a::d\""]),
    ("[js.exports]\n\"a::f\" = \"f\"", &["\"a::e\" = \"e\""]),
    (
        "[js.vec]\nany = [\"a::i\", \"a::g\"]",
        &[
            "copy = [\"a::h\"]",
            "other = [\"a::b\"]",
            "copied = [\"u8\"]",
            "moved = [\"a::T\"]",
        ],
    ),
];
const FOREIGN: Table = (
    "[foreign]\nimage = \"rattle/link.sh\"\nsources = [\"a\", \"b/c\"]\naxioms = \"foreign.axioms\"\nstack = 65536",
    &[],
);
const ORACLES: [Table; 5] = [
    (
        "[oracle]\nharness = \"h\"\ncheckout = \"moq.main\"",
        &[
            "answers = \"a.txt\"",
            "count = 3",
            "profile = \"p\"",
            "test = \"t\"",
        ],
    ),
    (
        "[oracle]\nharness = \"i/j\"\nported = [\"moq.main\", \"moq.old\"]",
        &["answers = \"a/b.txt\""],
    ),
    (
        "[oracle.files.\"moq.main\"]",
        &["\"a/b.rs\" = \"0123456789abcdef0123456789abcdef01234567\""],
    ),
    (
        "[oracle.files.\"b c.d.e\"]",
        &["c = \"0123456789abcdef0123456789abcdef01234567\""],
    ),
    ("[oracle]\nchecks = 1", &[]),
];

pub fn one_of<'a, T: ?Sized>(random: &mut Random, all: &[&'a T]) -> &'a T {
    all[random.below(all.len())]
}

pub fn is_some(random: &mut Random, percent: usize) -> bool {
    random.below(100) < percent
}

fn table(random: &mut Random, (header, rows): Table, out: &mut Vec<String>) {
    out.extend(header.split('\n').map(str::to_owned));
    for row in rows {
        if is_some(random, 50) {
            out.push((*row).to_owned());
        }
    }
}

/// Crates that go together, each of which uses some before it.
fn crates(random: &mut Random) -> Vec<(String, Vec<String>)> {
    let mut folders = vec!["a", "b", "x/c", "x/y/d", "e_1", "_f", "g"];
    let mut chains: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut crates = Vec::new();
    for _ in 0..random.below(6) {
        let folder = folders.remove(random.below(folders.len()));
        let mut out = Vec::new();
        let deps: Vec<_> = chains
            .keys()
            .copied()
            .filter(|_| random.below(100) < 40)
            .collect();
        let mut chain: BTreeSet<_> = deps.iter().flat_map(|it| chains[it].clone()).collect();
        if !deps.is_empty() || is_some(random, 50) {
            out.push(format!("deps = {deps:?}"));
        }
        match random.below(6) {
            0 | 1 => {
                for it in RS {
                    let is_rs = it.0 == "[rs]";
                    if is_rs || is_some(random, 30) {
                        table(random, it, &mut out);
                    }
                    if is_rs {
                        out.push("exports = [\"a::b\"]".to_owned());
                        if is_some(random, 30) {
                            out.push(format!("package = \"p{}\"", crates.len()));
                        }
                    }
                    if it.0 == "[rs.stand-ins]" && out.last().is_some_and(|last| last == it.0) {
                        for below in chain.iter().filter(|_| random.below(2) == 0) {
                            out.push(format!("{} = \"mod it {{}}\"", name_of(below)));
                        }
                    }
                }
            }
            2 => {
                for it in C {
                    if it.0 == "[c.exports]" || is_some(random, 50) {
                        table(random, it, &mut out);
                    }
                }
            }
            3 => table(random, FOREIGN, &mut out),
            4 => {
                let there = 1 + random.below(2);
                for (at, it) in JS.into_iter().enumerate() {
                    if at == there || is_some(random, 50) {
                        table(random, it, &mut out);
                    }
                }
            }
            _ => {}
        }
        if is_some(random, 40) {
            let it = ORACLES[random.below(4)];
            table(random, it, &mut out);
        }
        chain.insert(folder);
        chains.insert(folder, chain);
        crates.push((folder.to_owned(), out));
    }
    crates
}

/// What is put into one file.
const ADDED: [&str; 29] = [
    "x = 1",
    "axiom = \"a\"",
    "[foreigns]",
    "[[foreign]]",
    "[rs.stand-in]",
    "[rs.benches]",
    "[oracle.file]",
    "[c.exports.a]",
    "[js]",
    "[js.vec]",
    "[js.vecs]",
    "[upstream.moq.pin]",
    "deps = \"a\"",
    "deps = [\"no\"]",
    "stack = 4294967296",
    "stack = true",
    "targets = [\"ios\"]",
    "targets = [\"Host\"]",
    "avx2 = 1",
    "count = [1]",
    "pairs = [[\"a\"]]",
    "pairs = [\"a\"]",
    "calls = [\"a\"]",
    "\"../a\" = \"0123456789abcdef0123456789abcdef01234567\"",
    "a = \"0123456789abcdef0123456789abcdef0123456\"",
    "a = \"0123456789abcdef0123456789abcdef0123456G\"",
    "no = \"mod it {}\"",
    "[oracle]",
    "?",
];

/// What takes the place of another text.
const CHANGED: [(&str, &str); 34] = [
    ("checkout = \"moq.main\"", "checkout = \"moq.old\""),
    ("axioms =", "axiom ="),
    ("sources =", "source ="),
    ("exports =", "export ="),
    ("[foreign]", "[foreigns]"),
    ("stack = 65536", "stack = \"65536\""),
    ("stack = 65536", "stack = 4294967296"),
    ("\"foreign.axioms\"", "\"/foreign.axioms\""),
    ("\"foreign.axioms\"", "\"a/../../foreign.axioms\""),
    ("rattle/link.sh", "rattle//link.sh"),
    ("\"b/c\"", "\"b/.\""),
    ("b/c.c", "b/"),
    ("moq.main", "moq.none"),
    ("moq.main", "moq"),
    ("moq.main", "moqmain"),
    ("moq.main", "moq.main "),
    ("b c.d.e", "b c.d"),
    ("harness = \"h\"\n", ""),
    ("harness = \"i/j\"\n", ""),
    ("checkout = \"moq.main\"\n", ""),
    ("package = \"../x\"", "packages = \"../x\""),
    ("harness = \"x/y\"\n", ""),
    ("package = \"p", "package = \"P"),
    ("package = \"p", "package = \"0p"),
    ("package = \"p0\"", "package = \"std\""),
    (
        "[oracle]",
        "[rs]\nexports = []\n[foreign]\nimage = \"a\"\nsources = []\naxioms = \"a\"\nstack = 1\n[oracle]",
    ),
    ("[c.exports]", "[c.export]"),
    ("[c.exports]", "[rs]\nexports = []\n[c.exports]"),
    ("[js.exports]", "[js]"),
    ("[js.exports]", "[c.exports]\n[js.exports]"),
    ("[js.vec]", "[rs]\nexports = []\n[js.vec]"),
    ("deps = [\"a\"", "deps = [\"A\""),
    ("a.c", ""),
    ("a.txt", "../a.txt"),
];

/// The same for the file at the root.
const ROOTS: [(&str, &str); 22] = [
    ("targets = [\"host\", \"wasm32\"]\n", ""),
    ("repository = \"kixel-ai/rattle2\"\n", ""),
    ("kixel-ai/rattle2", ""),
    ("kixel-ai/rattle2", "-R"),
    ("kixel-ai/rattle2", "a b"),
    ("stdlib-1", "stdlib$1"),
    ("wasm32", "avx2"),
    ("url = \"\"\n", ""),
    ("url = \"\"\n", "url = \"\"\nurl = \"\"\n"),
    ("[upstream.\"b c\".pins]", "[upstream.\"b d\".pins]"),
    ("[upstream.\"b c\".pins]", "[upstream.\"moq\".pins]"),
    ("[upstream.moq]", "[upstream.moq.net]"),
    ("commit = \"0", "commit = \"g"),
    ("commit = \"0", "commit = \""),
    ("main = \"0", "main = \"A"),
    ("main = \"0", "main = \"00"),
    ("compiler = \"0", "compiler = \"A"),
    ("compiler = \"0", "compiler = \""),
    ("sha256 = ", "sha512 = "),
    ("[rattle.stdlib]", "[rattle.std]"),
    ("release = \"stdlib-1\"", "release = 1"),
    ("[rattle]", "[rust]"),
];

/// Puts one thing wrong, if it finds where.
fn plant(random: &mut Random, files: &mut Files, lines: &mut [(String, Vec<String>)]) {
    let change = |text: &str, (from, to): (&str, &str)| text.replacen(from, to, 1);
    if is_some(random, 15) {
        files.root = change(&files.root, ROOTS[random.below(ROOTS.len())]);
        return;
    }
    if lines.is_empty() {
        return;
    }
    let one = random.below(lines.len());
    match random.below(10) {
        // One uses one that comes after it, or itself.
        0 => {
            let dep = lines[random.below(lines.len())].0.clone();
            let own = &mut lines[one].1;
            match own.first_mut().filter(|it| it.starts_with("deps")) {
                Some(it) if it.ends_with("[]") => *it = format!("deps = [\"{dep}\"]"),
                Some(it) => *it = it.replace(']', &format!(", \"{dep}\"]")),
                None => own.insert(0, format!("deps = [\"{dep}\"]")),
            }
        }
        1 => {
            let folders = [
                "core", "9a", "A", "z/", "z/a", "a b", "x/c", "x\u{e9}", "p1",
            ];
            lines[one].0 = one_of(random, &folders).to_owned();
        }
        2 => {
            let own = &mut lines[one].1;
            if !own.is_empty() {
                let again = own[random.below(own.len())].clone();
                own.insert(random.below(own.len() + 1), again);
            }
        }
        3 => {
            let own = &mut lines[one].1;
            if !own.is_empty() {
                own.remove(random.below(own.len()));
            }
        }
        4 | 5 => {
            let own = &mut lines[one].1;
            let it = one_of(random, &ADDED).to_owned();
            own.insert(random.below(own.len() + 1), it);
        }
        _ => {
            // One that is there.
            for _ in 0..40 {
                let it = CHANGED[random.below(CHANGED.len())];
                let text = lines[one].1.join("\n") + "\n";
                if text.contains(it.0) {
                    lines[one].1 = change(&text, it).lines().map(str::to_owned).collect();
                    break;
                }
            }
        }
    }
}

/// Makes sets of files, most with one thing wrong.
fn random(seed: u64) {
    let mut random = Random(seed);
    let mut seen = Seen::new();
    for i in 0..15_000 {
        let mut lines = crates(&mut random);
        let mut files = Files {
            root: a_root(),
            crates: Vec::new(),
        };
        let faults = [0, 1, 1, 1, 1, 2][i % 6];
        for _ in 0..faults {
            plant(&mut random, &mut files, &mut lines);
        }
        let texts = lines
            .into_iter()
            .map(|(folder, it)| (folder, it.join("\n")));
        files.crates = texts.collect();
        let how = if faults == 1 {
            Faults::OneChange
        } else {
            Faults::Any
        };
        // As both get them.
        files.crates.sort();
        compare(&files, how, &mut Known::new(), &mut seen);
    }
    check(
        &seen,
        &[
            ("commit", 200),
            ("cycle", 200),
            ("lacks", 300),
            ("name", 400),
            ("no dep", 50),
            ("no pin", 300),
            ("no stand-in", 5),
            ("only ours", 30),
            ("sources", 2),
            ("oracle", 70),
            ("path", 200),
            ("read", 3_000),
            ("roles", 100),
            ("same", 30),
            ("the same", 5_000),
            ("toml", 30),
            ("twice", 400),
            ("unknown", 1_500),
            ("value", 400),
            ("word", 200),
        ],
    );
}

#[test]
fn both_make_the_same_of_random_manifests_1() {
    random(4);
}

#[test]
fn both_make_the_same_of_random_manifests_2() {
    random(5);
}

#[test]
fn both_make_the_same_of_random_manifests_3() {
    random(8);
}

#[test]
fn both_make_the_same_of_random_manifests_4() {
    random(7);
}

/// Words that mean something in one place or another.
const WORDS: [&str; 39] = [
    "deps",
    "rs",
    "c",
    "js",
    "foreign",
    "oracle",
    "files",
    "exports",
    "vec",
    "any",
    "copy",
    "other",
    "interpreted",
    "calls",
    "shown",
    "package",
    "stand-ins",
    "wrappers",
    "benches",
    "imports",
    "opaque",
    "handles",
    "pointers",
    "sources",
    "host",
    "image",
    "axioms",
    "stack",
    "harness",
    "checkout",
    "ported",
    "answers",
    "count",
    "targets",
    "avx2",
    "pins",
    "upstream",
    "url",
    "true",
    "1",
];

/// Changes one place in a text.
fn damage(random: &mut Random, text: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if lines.is_empty() {
        return "[rs]".to_owned();
    }
    let at = random.below(lines.len());
    match random.below(6) {
        0 => drop(lines.remove(at)),
        1 => {
            let again = lines[random.below(lines.len())].clone();
            lines.insert(at, again);
        }
        2 => lines.insert(at, one_of(random, &ADDED).to_owned()),
        // Another word in the place of one.
        3 | 4 => {
            let is_word = |it: char| it.is_ascii_alphanumeric() || it == '-' || it == '_';
            let line = lines[at].clone();
            let words: Vec<&str> = line
                .split(|it| !is_word(it))
                .filter(|it| !it.is_empty())
                .collect();
            if !words.is_empty() {
                let word = words[random.below(words.len())];
                lines[at] = line.replacen(word, one_of(random, &WORDS), 1);
            }
        }
        _ => {
            let mut letters: Vec<char> = lines[at].chars().collect();
            if !letters.is_empty() {
                let marks = ['.', '/', '"', '[', ']', ',', '=', 'a', '0', '#', ' '];
                let place = random.below(letters.len());
                letters[place] = marks[random.below(marks.len())];
            }
            lines[at] = letters.into_iter().collect();
        }
    }
    lines.join("\n") + "\n"
}

/// Changes one of our own files at a time.
///
/// Each crate that comes or goes changes what is picked, so this asks only for much of what nearly any pick gives.
/// `random` asks for each kind of fault.
fn damaged(seed: u64) {
    let whole = ours();
    let mut random = Random(seed);
    let (mut known, mut seen) = (Known::new(), Seen::new());
    for _ in 0..400 {
        let mut files = whole.clone();
        match random.below(12) {
            0 => files.root = damage(&mut random, &files.root),
            1 => {
                let gone = random.below(files.crates.len());
                files.crates.remove(gone);
            }
            _ => {
                let one = random.below(files.crates.len());
                files.crates[one].1 = damage(&mut random, &files.crates[one].1);
            }
        }
        compare(&files, Faults::Any, &mut known, &mut seen);
    }
    check(&seen, &[("read", 80), ("the same", 90)]);
}

#[test]
fn both_make_the_same_of_damaged_manifests_1() {
    damaged(8);
}

#[test]
fn both_make_the_same_of_damaged_manifests_2() {
    damaged(9);
}

#[test]
fn both_make_the_same_of_damaged_manifests_3() {
    damaged(10);
}

#[test]
fn both_make_the_same_of_damaged_manifests_4() {
    damaged(11);
}
