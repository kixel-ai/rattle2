//! Every table with every key and every kind of value, and every short name and path, for both.

use crate::files::{Faults, Files, Known, a_root, compare};
use crate::{Seen, check, root};

/// The texts in a specification of `rattle/snek_tables`, which are all names that the Rattle knows. A key that only the Rust has is
/// among those of our manifests and of the random ones.
fn words(file: &str) -> Vec<String> {
    let path = root().join("rattle/snek_tables/specs").join(file);
    let text = std::fs::read_to_string(path).expect("a specification");
    let parts = text.split("(bytes \"").skip(1);
    let mut words: Vec<String> = parts
        .map(|it| it.split('"').next().expect("its end").to_owned())
        .collect();
    words.push("x".to_owned());
    words.sort();
    words.dedup();
    words
}

/// One crate with this file, and what both say of it.
fn try_crate(folder: &str, text: String, faults: Faults, seen: &mut Seen) {
    let crates = vec![(folder.to_owned(), text)];
    let root = a_root();
    compare(&Files { root, crates }, faults, &mut Known::new(), seen);
}

fn try_root(root: String, faults: Faults, seen: &mut Seen) {
    let crates = Vec::new();
    compare(&Files { root, crates }, faults, &mut Known::new(), seen);
}

#[test]
fn both_know_the_same_tables() {
    let words = words("Keys.antt");
    assert!(words.len() > 45, "{words:?}");
    let mut seen = Seen::new();
    let mut both = |header: String| {
        try_crate("a", format!("{header}\n"), Faults::OneChange, &mut seen);
        try_root(
            format!("{}{header}\n", a_root()),
            Faults::OneChange,
            &mut seen,
        );
    };
    for one in &words {
        both(format!("[{one}]"));
        both(format!("[[{one}]]"));
        for two in &words {
            both(format!("[{one}.{two}]"));
            both(format!("[[{one}.{two}]]"));
            for three in ["x", "files", "pins", "moq.main"] {
                both(format!("[{one}.{two}.{three:?}]"));
            }
        }
    }
    check(
        &seen,
        &[
            ("read", 5),
            ("roles", 3),
            ("lacks", 50),
            ("no pin", 1),
            ("unknown", 20_000),
        ],
    );
}

/// Each table of a crate, with what it can't do without.
const TABLES: [(&str, &[&str]); 16] = [
    ("", &[]),
    ("[rs]", &["exports = []"]),
    ("[rs]\nexports = []\n[rs.stand-ins]", &[]),
    ("[rs]\nexports = []\n[rs.wrappers]", &[]),
    ("[rs]\nexports = []\n[[rs.benches]]", &["package = \"a\""]),
    ("[c.exports]\n[c]", &[]),
    ("[c.exports]", &[]),
    ("[c.exports]\n[c.imports]", &[]),
    ("[rs]\nexports = []\n[js]", &[]),
    ("[js.exports]\na = \"a\"\n[js]", &[]),
    ("[js.exports]", &[]),
    ("[js.exports]\na = \"a\"\n[js.vec]", &[]),
    (
        "[foreign]",
        &[
            "image = \"a\"",
            "sources = []",
            "axioms = \"a\"",
            "stack = 1",
        ],
    ),
    ("[oracle]", &["harness = \"a\"", "checkout = \"moq.main\""]),
    ("[oracle.files]", &[]),
    ("[oracle.files.\"moq.main\"]", &[]),
];

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// One of each kind, and at each end of one.
fn values() -> Vec<String> {
    let digest = format!("{COMMIT}{}", &COMMIT[..24]);
    let mut values: Vec<String> = [
        "0",
        "4294967295",
        "4294967296",
        "9223372036854775807",
        "true",
        "false",
        "[]",
        "[[]]",
        "[[\"a\"]]",
        "[[\"a\", \"b\"]]",
        "[[\"a\", \"b\"], [\"a\", \"b\", \"c\"]]",
        "\"\"",
        "\"a\"",
        "\"moq.main\"",
        "[\"a\"]",
        "[\"moq.main\"]",
        "[\"host\", \"asan\", \"tsan\", \"wasm32\", \"armv7\", \"simd\"]",
        "[\"host\", \"arm\"]",
    ]
    .map(str::to_owned)
    .into();
    for it in [COMMIT, &COMMIT[1..], &digest, &digest[1..]] {
        values.push(format!("\"{it}\""));
        values.push(format!("\"{}\"", it.to_uppercase()));
    }
    values
}

/// Whether a line sets this key.
fn sets(line: &str, key: &str) -> bool {
    line.split(" = ").next() == Some(key)
}

#[test]
fn both_know_the_same_keys() {
    let (words, values) = (words("Keys.antt"), values());
    let mut seen = Seen::new();
    for (header, needed) in TABLES {
        for key in &words {
            let others: Vec<_> = needed.iter().filter(|it| !sets(it, key)).collect();
            for value in &values {
                let mut text = format!("{header}\n{key} = {value}\n");
                for it in &others {
                    text += &format!("{it}\n");
                }
                try_crate("a", text, Faults::One, &mut seen);
            }
        }
    }
    check(
        &seen,
        &[
            ("read", 1_000),
            ("unknown", 8_000),
            ("value", 700),
            ("commit", 400),
            ("oracle", 4),
            ("no pin", 20),
        ],
    );
}

#[test]
fn both_know_the_same_keys_of_the_root() {
    let (words, values) = (words("Keys.antt"), values());
    let mut seen = Seen::new();
    let whole = a_root();
    let lines: Vec<&str> = whole.lines().collect();
    let mut headers: Vec<_> = (0..lines.len())
        .filter(|it| lines[*it].starts_with('['))
        .collect();
    // Before the first line.
    headers.push(usize::MAX);
    for at in headers {
        let start = at.wrapping_add(1);
        for key in &words {
            // Without the key that the table has.
            let end = lines[start..].iter().position(|it| it.starts_with('['));
            let end = end.map_or(lines.len(), |it| start + it);
            let own = lines[start..end].iter().filter(|it| !sets(it, key));
            for value in &values {
                let mut text: Vec<String> =
                    lines[..start].iter().map(|it| (*it).to_owned()).collect();
                text.push(format!("{key} = {value}"));
                text.extend(own.clone().chain(&lines[end..]).map(|it| (*it).to_owned()));
                try_root(text.join("\n") + "\n", Faults::One, &mut seen);
            }
        }
    }
    check(
        &seen,
        &[
            ("read", 100),
            ("unknown", 5_000),
            ("value", 100),
            ("commit", 1_000),
            ("word", 2),
        ],
    );
}

/// All texts of up to that many of these letters.
fn short(letters: &str, most: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut from = 0;
    for _ in 0..most {
        let until = all.len();
        for at in from..until {
            for it in letters.chars() {
                all.push(format!("{}{it}", all[at]));
            }
        }
        from = until;
    }
    all
}

#[test]
fn both_take_the_same_names() {
    let mut names = short("aZ0./_- ", 3);
    names.extend(words("Words.antt"));
    names.extend(
        (' '..='~')
            .filter(|it| !['"', '\\'].contains(it))
            .flat_map(|it| [format!("{it}"), format!("a{it}")]),
    );
    assert!(names.iter().any(|it| it == "alloc"));
    let mut seen = Seen::new();
    for it in names {
        try_crate(&it, String::new(), Faults::One, &mut seen);
        try_crate(
            "b",
            format!("[rs]\nexports = []\npackage = \"{it}\"\n"),
            Faults::One,
            &mut seen,
        );
        try_root(
            a_root().replace("kixel-ai/rattle2", &it),
            Faults::One,
            &mut seen,
        );
        try_root(a_root().replace("stdlib-1", &it), Faults::One, &mut seen);
    }
    check(&seen, &[("read", 500), ("name", 500), ("word", 500)]);
}

#[test]
fn both_take_the_same_paths() {
    let mut seen = Seen::new();
    for it in short("a./-", 5) {
        let files = [
            format!("[foreign]\nimage = \"{it}\"\nsources = [\"a\"]\naxioms = \"a\"\nstack = 1\n"),
            format!("[foreign]\nimage = \"a\"\nsources = [\"a\"]\naxioms = \"{it}\"\nstack = 1\n"),
            format!(
                "[foreign]\nimage = \"a\"\nsources = [\"a\", \"{it}\"]\naxioms = \"a\"\nstack = 1\n"
            ),
            format!("[c.exports]\n[c]\nsources = [\"{it}\"]\n"),
            format!("[oracle]\nharness = \"{it}\"\ncheckout = \"moq.main\"\n"),
            format!("[oracle]\nharness = \"a\"\ncheckout = \"moq.main\"\nanswers = \"{it}\"\n"),
            format!("[oracle.files.\"moq.main\"]\n\"{it}\" = \"{COMMIT}\"\n"),
            format!("[rs]\nexports = []\n[[rs.benches]]\npackage = \"{it}\"\n"),
            format!("[rs]\nexports = []\n[[rs.benches]]\npackage = \"..\"\nharness = \"{it}\"\n"),
        ];
        for text in files {
            try_crate("a", text, Faults::One, &mut seen);
        }
    }
    check(&seen, &[("read", 4_000), ("path", 5_000)]);
}
