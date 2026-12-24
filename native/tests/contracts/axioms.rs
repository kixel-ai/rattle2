//! The committed list of axioms, and that it is still what the Rattle sources say.

/// What the verdict printed, with a line on why each axiom holds.
const LIST: &str = include_str!("../../../rattle/native_ffi/native_ffi.verdict.axioms");
const SOURCES: [(&str, &str); 2] = [
    (
        "native_crypto",
        include_str!("../../../rattle/native_crypto/src/foreign.rt"),
    ),
    (
        "native_udp",
        include_str!("../../../rattle/native_udp/src/foreign.rt"),
    ),
];
const WHY: &str = "// Why: ";

struct Axiom {
    name: String,
    /// What the verdict printed below its name.
    lines: Vec<String>,
}

impl Axiom {
    /// Its declaration as in the source, with no comments.
    fn declaration(&self) -> String {
        words(
            self.lines
                .iter()
                .filter(|line| !line.starts_with("//"))
                .cloned(),
        )
    }
}

/// Joins lines, with one space for each run of them.
fn words(lines: impl Iterator<Item = String>) -> String {
    let text: Vec<String> = lines.collect();
    text.join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn all() -> Vec<Axiom> {
    let mut axioms: Vec<Axiom> = Vec::new();
    for line in LIST.lines() {
        if let Some(rest) = line.strip_prefix("axiom ") {
            let (name, _) = rest
                .split_once(", of the symbol ")
                .expect("each has a symbol");
            axioms.push(Axiom {
                name: name.to_owned(),
                lines: Vec::new(),
            });
        } else if let (Some(line), Some(axiom)) = (line.strip_prefix("    "), axioms.last_mut()) {
            axiom.lines.push(line.trim().to_owned());
        }
    }
    axioms
}

pub fn names() -> Vec<String> {
    all().into_iter().map(|it| it.name).collect()
}

/// What is between the braces of each `ensures`.
pub fn clauses(axiom: &str) -> Vec<String> {
    let all = all();
    let it = all
        .iter()
        .find(|it| it.name == axiom)
        .expect("the verdict lists it");
    let declaration = it.declaration();
    declaration
        .trim_end_matches(';')
        .split(" ensures ")
        .skip(1)
        .map(|clause| {
            let (_, body) = clause.split_once('{').expect("a clause has braces");
            body.trim().trim_end_matches('}').trim().to_owned()
        })
        .collect()
}

#[test]
fn each_says_why_it_holds() {
    for axiom in all() {
        let whys: Vec<_> = axiom
            .lines
            .iter()
            .filter_map(|line| line.strip_prefix(WHY))
            .collect();
        assert!(
            whys.len() == 1 && !whys[0].is_empty(),
            "{} needs one line on why it holds",
            axiom.name
        );
    }
}

/// `rattle/native_ffi.sh` compares the list with a new verdict. This needs no Rattle, and sees any edit of a declaration.
#[test]
fn the_list_is_of_these_sources() {
    let mut declared = Vec::new();
    for (name, source) in SOURCES {
        let code: Vec<&str> = source
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with("//"))
            .collect();
        for item in words(code.into_iter().map(str::to_owned)).split_inclusive(';') {
            if let Some(at) = item.find("#[total]") {
                declared.push((name, item[at..].to_owned()));
            } else {
                assert!(
                    !item.contains("fn "),
                    "{name} has a function that may not return: {item}"
                );
            }
        }
    }
    let listed: Vec<_> = all()
        .iter()
        .map(|it| {
            let (name, _) = it.name.split_once("::").expect("a path");
            let name = SOURCES
                .iter()
                .find(|(source, _)| *source == name)
                .expect("a source")
                .0;
            (name, it.declaration())
        })
        .collect();
    assert_eq!(
        listed, declared,
        "prove rattle/native_ffi again, and read what changed"
    );
}
