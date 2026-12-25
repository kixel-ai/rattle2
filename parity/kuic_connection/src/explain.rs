//! Finds the shortest input on which the two differ, and what they first answer differently.

use crate::{Input, edge, script};

/// What both answered, and where `kuic` came to what the port does in another way.
pub(crate) struct Both {
    kuic: kuic::edge::Log,
    port: edge::Log,
}

impl Both {
    pub(crate) fn run(input: &Input) -> Both {
        kuic::edge::LOG.replace(Some(Default::default()));
        input.run(kuic::script::pair_cases);
        edge::LOG.replace(Some(Default::default()));
        input.run(script::pair_cases);
        Both {
            kuic: kuic::edge::LOG.take().unwrap(),
            port: edge::LOG.take().unwrap(),
        }
    }

    /// How many answers are the same before one isn't.
    fn same(&self) -> usize {
        let (kuic, port) = (&self.kuic.words, &self.port.words);
        let at = kuic.iter().zip(port).position(|(a, b)| a != b);
        at.unwrap_or(kuic.len().min(port.len()))
    }

    pub(crate) fn differ(&self) -> bool {
        self.kuic.words != self.port.words
    }

    /// Why they may differ, if that is so before they do.
    pub(crate) fn cause(&self) -> Option<&'static str> {
        let same = self.same();
        let first = self.kuic.causes.first();
        first.filter(|(at, _)| *at <= same).map(|&(_, cause)| cause)
    }

    /// What kinds of answers the port gave, those of events and wakes and lost connections by what they are.
    pub(crate) fn kinds(&self) -> std::collections::BTreeSet<String> {
        let marks = self.port.marks.iter();
        marks
            .map(|&(at, name)| match name {
                "event" | "wake" | "lost" => format!("{name} {}", self.port.words[at + 1]),
                _ => name.into(),
            })
            .collect()
    }

    /// What the first answers that differ are, and those before them.
    pub(crate) fn place(&self) -> String {
        let marks = &self.port.marks;
        let last = marks.partition_point(|&(at, _)| at <= self.same());
        let names: Vec<_> = marks[last.saturating_sub(2)..last]
            .iter()
            .map(|it| it.1)
            .collect();
        let at = marks[..last].last().map_or(0, |&(at, _)| self.same() - at);
        format!("{} at {at}", names.join(", "))
    }
}

/// Where they differ without a cause.
fn differ(input: &Input) -> Option<String> {
    let both = Both::run(input);
    (both.differ() && both.cause().is_none()).then(|| both.place())
}

/// A word that is no hash is as good as a number in a signed one.
fn show(name: &str, before: usize, marks: &[(usize, &'static str)], words: &[u64], same: usize) {
    println!("{name}:");
    let all = std::env::var_os("ALL").is_some();
    let last = marks.partition_point(|&(at, _)| at <= same);
    for index in last.saturating_sub(before)..marks.len().min(last + count("AFTER", 4)) {
        let (from, mark) = marks[index];
        let to = marks.get(index + 1).map_or(words.len(), |next| next.0);
        let shown: Vec<String> = words[from..to]
            .iter()
            .enumerate()
            .filter(|(at, _)| {
                all || *at < 70 || (from + at).abs_diff(same) < 20 || from + at + 40 >= to
            })
            .map(|(at, word)| match from + at == same {
                true => format!("[{at}:]>>{word}<<"),
                false => word.to_string(),
            })
            .collect();
        println!("  {mark} ({}): {}", to - from, shown.join(" "));
    }
}

pub(crate) fn explain(input: &str) {
    let Input { links, mut bytes } = Input::parse(input);
    let with = |bytes: &[u8]| Input {
        links,
        bytes: bytes.to_vec(),
    };
    let place = differ(&with(&bytes)).expect("they agree, or until a cause");
    // Another difference isn't what was asked.
    let differ = |bytes: &[u8]| differ(&with(bytes)).as_ref() == Some(&place);
    loop {
        let before = bytes.clone();
        // Without some of the steps, and then with lower numbers.
        for count in [32, 8, 2, 1] {
            let mut at = 8;
            while at + 3 * count <= bytes.len() {
                let mut fewer = bytes.clone();
                fewer.drain(at..at + 3 * count);
                if differ(&fewer) {
                    bytes = fewer;
                } else {
                    at += 3;
                }
            }
        }
        for at in 0..bytes.len() {
            for lower in [0, bytes[at] / 2, bytes[at].saturating_sub(1)] {
                let mut simpler = bytes.clone();
                simpler[at] = lower;
                if lower < bytes[at] && differ(&simpler) {
                    bytes = simpler;
                    break;
                }
            }
        }
        if bytes == before {
            break;
        }
    }
    println!("setup {:?}", &bytes[..8.min(bytes.len())]);
    for step in bytes[8.min(bytes.len())..].chunks(3) {
        println!("step {step:?}");
    }
    println!("{}", with(&bytes));
    let both = Both::run(&with(&bytes));
    let same = both.same();
    show(
        "kuic",
        count("BEFORE", 12),
        &both.kuic.marks,
        &both.kuic.words,
        same,
    );
    show("port", 1, &both.port.marks, &both.port.words, same);
}

/// So many marks before the first difference, or as many as the environment says.
fn count(name: &str, count: usize) -> usize {
    std::env::var(name).map_or(count, |it| it.parse().expect("a count"))
}
