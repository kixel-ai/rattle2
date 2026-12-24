//! Compares the parser of goals in Rattle with `snek`'s own, on what Rattle printed of crates with planted bugs, whole and garbled, and on
//! texts made of its lines. The Rattle says of each line what it is, and a goal's facts by their lines, so this puts the report together.

extern crate alloc;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};

#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;

use simulate::Random;
use snek::goals::{Goal, Hypothesis, Place, Problem, Report, parse};
use std::collections::BTreeMap;

const REFUSED: [&str; 10] = [
    include_str!("../../../snek/tests/refused/alone1.txt"),
    include_str!("../../../snek/tests/refused/by_hand.txt"),
    include_str!("../../../snek/tests/refused/clause.txt"),
    include_str!("../../../snek/tests/refused/closure.txt"),
    include_str!("../../../snek/tests/refused/h264.txt"),
    include_str!("../../../snek/tests/refused/kixel_net.txt"),
    include_str!("../../../snek/tests/refused/lost.txt"),
    include_str!("../../../snek/tests/refused/moq_coding.txt"),
    include_str!("../../../snek/tests/refused/track_parts.txt"),
    include_str!("../../../snek/tests/refused/unanswered.txt"),
];

/// What `snek` adds where a goal has to be. The Rattle has a flag for it.
const LACKS: &str = "a function has goals, and none is above";

/// How often each thing was seen.
type Seen = BTreeMap<&'static str, usize>;

/// What `rattle/snek_goals/src/replay.rt` writes.
struct Answer(std::vec::IntoIter<u8>);

impl Answer {
    fn byte(&mut self) -> u8 {
        self.0.next().expect("another byte")
    }

    fn number(&mut self) -> usize {
        let bytes = core::array::from_fn(|_| self.byte());
        usize::try_from(u64::from_le_bytes(bytes)).expect("64 bits")
    }

    fn text(&mut self) -> String {
        let length = self.number();
        let bytes = self.0.by_ref().take(length).collect();
        String::from_utf8(bytes).expect("cut between characters")
    }

    fn if_any<T>(&mut self, read: fn(&mut Self) -> T) -> Option<T> {
        (self.byte() == 1).then(|| read(self))
    }
}

/// The report that the lines' kinds come to, and how many errors lack a goal. Each has only its first line as its text.
fn put_together(text: &str, seen: &mut Seen) -> (Report, usize) {
    let mut answer = Answer(snek_goals::replay(text.as_bytes()).into_iter());
    let mut report = Report::default();
    let mut lacking = 0;
    let mut facts: BTreeMap<usize, Hypothesis> = BTreeMap::new();
    for (at, line) in text.split('\n').enumerate() {
        let kind = answer.byte();
        let name = match kind {
            0 => {
                report.unparsed.push(line.to_owned());
                "unread"
            }
            1 => "empty",
            2 => {
                let more = answer.number();
                report.omitted = report.omitted.max(more);
                if more > 0 { "omitted" } else { "count" }
            }
            3 => {
                report.problems.push(Problem {
                    message: answer.text(),
                    place: None,
                    function: answer.if_any(Answer::text),
                    goals: Vec::new(),
                    details: Vec::new(),
                    text: line.to_owned(),
                });
                let lacks = answer.byte() == 1;
                lacking += usize::from(lacks);
                if lacks { "lacking" } else { "error" }
            }
            _ => {
                let problem = report.problems.last_mut().expect("below an error");
                below(kind, &mut answer, problem, &mut facts, (at, line), seen)
            }
        };
        *seen.entry(name).or_default() += 1;
    }
    assert_eq!(answer.0.next(), None, "it has more lines than the text");
    (report, lacking)
}

fn below(
    kind: u8,
    answer: &mut Answer,
    problem: &mut Problem,
    facts: &mut BTreeMap<usize, Hypothesis>,
    (at, line): (usize, &str),
    seen: &mut Seen,
) -> &'static str {
    match kind {
        4 => {
            problem.place = Some(Place {
                file: answer.text(),
                line: answer.number(),
                column: answer.number(),
            });
            "place"
        }
        5 => "source",
        6 => {
            let line = line.strip_prefix("    ").unwrap_or(line);
            problem.details.push(line.to_owned());
            "detail"
        }
        7 => {
            let (name, claim) = (answer.text(), answer.text());
            facts.insert(at, Hypothesis { name, claim });
            "fact"
        }
        8 => {
            let mut last = facts.last_entry().expect("a fact above");
            let claim = &mut last.get_mut().claim;
            claim.push('\n');
            claim.push_str(&line[6..]);
            "more"
        }
        9 => "gone",
        10 => {
            let goal = answer.text();
            let line = answer.if_any(Answer::number);
            let claim = answer.text();
            let used: Vec<_> = (0..answer.number()).map(|_| answer.number()).collect();
            *seen.entry("used").or_default() += used.len();
            problem.goals.push(Goal {
                file: problem.place.as_ref().map(|it| it.file.clone()),
                function: problem.function.clone(),
                goal,
                line,
                claim,
                hypotheses: used.iter().map(|it| facts[it].clone()).collect(),
                hints: Vec::new(),
            });
            "goal"
        }
        11 => {
            let goal = problem.goals.last_mut().expect("a goal above");
            goal.hints.push(answer.text());
            "hint"
        }
        other => panic!("a new kind of line: {other}"),
    }
}

fn compare(text: &str, seen: &mut Seen) {
    let (ours, lacking) = put_together(text, seen);
    let mut theirs = parse(text);
    let with_notes = theirs.unparsed.len();
    theirs.unparsed.retain(|it| it != LACKS);
    assert_eq!(with_notes - theirs.unparsed.len(), lacking, "{text}");
    // The text of a problem is what the text has from its first line on.
    let mut rest = text;
    for problem in &mut theirs.problems {
        let from = rest.find(&problem.text).expect("in the text, in order");
        rest = &rest[from + problem.text.len()..];
        problem
            .text
            .truncate(problem.text.find('\n').unwrap_or(problem.text.len()));
    }
    assert_eq!(theirs, ours, "{text}");
}

fn check(seen: &Seen, wanted: &[(&str, usize)]) {
    for (name, least) in wanted {
        assert!(
            seen.get(name).is_some_and(|it| it >= least),
            "{name}: {seen:?}"
        );
    }
}

#[test]
fn both_read_real_failures_the_same() {
    let mut seen = Seen::new();
    for text in REFUSED {
        compare(text, &mut seen);
    }
    assert_eq!(seen.get("unread"), None, "{seen:?}");
    assert_eq!(seen.get("lacking"), None, "{seen:?}");
    check(
        &seen,
        &[
            ("goal", 27),
            ("used", 200),
            ("gone", 1),
            ("more", 10),
            ("hint", 3),
        ],
    );
}

/// The line, broken in one of a few ways.
fn broken(line: &str, other: &str, random: &mut Random) -> String {
    let cut = |at: usize| {
        (0..=at)
            .rev()
            .find(|it| line.is_char_boundary(*it))
            .expect("0 is one")
    };
    match random.below(11) {
        0 => format!("what is {line}"),
        1 => line.trim_start().to_owned(),
        2 => format!("    {line}"),
        3 => other.to_owned(),
        4 => line[..cut(random.below(line.len() + 1))].to_owned(),
        5 => line[cut(random.below(line.len() + 1))..].to_owned(),
        6 => format!("{line}\n{other}"),
        7 => String::new(),
        8 => line.replacen(' ', "", 1 + random.below(3)),
        9 => line.replacen(
            [':', ',', '`', '|'],
            ["", " ", ",", "::"][random.below(4)],
            1,
        ),
        _ => line.replacen(
            |it: char| it.is_ascii_digit(),
            ["", "+", "99999999999999999999", "x"][random.below(4)],
            1,
        ),
    }
}

#[test]
fn both_read_garbled_failures_the_same() {
    let mut random = Random(1);
    let mut seen = Seen::new();
    for text in REFUSED {
        let lines: Vec<_> = text.split('\n').collect();
        for _ in 0..(5_000_000 / text.len()).clamp(20, 2000) {
            let mut garbled: Vec<_> = lines.iter().map(|it| (*it).to_owned()).collect();
            for _ in 0..1 + random.below(4) {
                let at = random.below(lines.len());
                garbled[at] = broken(&garbled[at], lines[random.below(lines.len())], &mut random);
            }
            compare(&garbled.join("\n"), &mut seen);
        }
    }
    check(
        &seen,
        &[
            ("goal", 5000),
            ("used", 50_000),
            ("unread", 1000),
            ("lacking", 100),
        ],
    );
}

/// The first lines of an error with goals, mostly with all that Rattle prints there.
fn head(random: &mut Random) -> Vec<String> {
    let head = [
        "error: `f` has goals that its tactic doesn't prove",
        " --> /a.rt:1:12",
        "  |",
        "1 | fn f() {}",
        "  | ^^",
    ];
    let shown = [5, 5, 5, 4, 3, 2, 1][random.below(7)];
    head[..shown].iter().map(|it| (*it).to_owned()).collect()
}

/// A line that Rattle may print, or nearly.
fn line(random: &mut Random) -> String {
    const NAMES: [&str; 7] = ["x", "y", "if-n-eq0", "λ", "a,b", "", "--"];
    const NUMBERS: [&str; 7] = [
        "1",
        "290",
        "007",
        "+1",
        "",
        "18446744073709551615",
        "18446744073709551616",
    ];
    const CLAIMS: [&str; 5] = ["1 < 2", "", " ", "{ is : ¬ (n ≡ 0); }", "a : b, line 1 : c"];
    const FIXED: [&str; 22] = [
        "",
        "",
        " --> /a.rt:1:12",
        "  --> /a.rt:1",
        "--> a:b:1:1",
        "\t--> /a.rt:1:12",
        "  |",
        "1 | fn f() {}",
        "  | ^^",
        "      | inl way",
        "      }",
        "        z : 1",
        "    -- the contract of f.closure:",
        "    -- the goals of f:",
        "    given x : ℕ",
        "    given of x",
        "    to answer them",
        "      -- a hint",
        "      odd",
        "  x",
        "error: no",
        "error: these invariants of its values aren't proved",
    ];
    let name = NAMES[random.below(NAMES.len())];
    let number = NUMBERS[random.below(NUMBERS.len())];
    let claim = CLAIMS[random.below(CLAIMS.len())];
    match random.below(20) {
        0..=2 => {
            format!("      {name} : {claim}\n      | inl way\n    goal y, line {number} : 1 < 2")
        }
        3 => format!("error: `{name}`{claim} has goals that"),
        4 => format!(
            "found {} error{}",
            random.below(4),
            ["s", "", "s.", " s"][random.below(4)]
        ),
        5 | 6 => format!("      {name} : {claim}"),
        7 => format!("      {name} :{claim}"),
        8 => format!("    goal {name} : {claim}"),
        9 | 10 => format!("    goal {name}, line {number} : {claim}"),
        11 => format!("    by hand {name} : {claim}"),
        12 => {
            let other = NAMES[random.below(NAMES.len())];
            format!(
                "      -- no longer known: {name}{}{other}",
                [", ", ",", " "][random.below(3)]
            )
        }
        _ => FIXED[random.below(FIXED.len())].to_owned(),
    }
}

#[test]
fn both_read_random_texts_the_same() {
    let mut random = Random(2);
    let mut seen = Seen::new();
    for _ in 0..40_000 {
        let mut lines = Vec::new();
        for _ in 0..random.below(4) {
            if random.below(4) > 0 {
                lines.extend(head(&mut random));
            }
            lines.extend((0..random.below(9)).map(|_| line(&mut random)));
        }
        if !lines.is_empty() && random.below(3) == 0 {
            let at = random.below(lines.len());
            lines[at] = broken(&lines[at], "    goal x : 1 < 2", &mut random);
        }
        compare(&lines.join("\n"), &mut seen);
    }
    let kinds = [
        "unread", "empty", "error", "lacking", "place", "source", "detail", "fact", "more", "gone",
        "goal", "hint", "used",
    ];
    check(&seen, &kinds.map(|it| (it, 1000)));
    // Any bytes at all, of those that mean something.
    for _ in 0..40_000 {
        let text: String = (0..random.below(40))
            .map(|_| [' ', '\n', ':', '|', '-', '>', '1', 'g', '\r', 'ℕ'][random.below(10)])
            .collect();
        compare(&text, &mut seen);
    }
}

/// Rattle prints the first hundred errors, and how many there are.
#[test]
fn both_know_how_many_errors_were_left_out() {
    let mut seen = Seen::new();
    for printed in [0, 1, 99, 100, 101, 102, 150] {
        for said in [0, 1, 99, 100, 101, 102, 130, 150] {
            for end in ["", "\n", "\nfound 0 errors\n"] {
                compare(
                    &format!(
                        "{}found {said} errors{end}",
                        "error: no\n\n".repeat(printed)
                    ),
                    &mut seen,
                );
            }
        }
    }
    check(&seen, &[("omitted", 12), ("count", 12), ("unread", 100)]);
}
