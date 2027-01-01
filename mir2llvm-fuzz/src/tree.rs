//! Generated functions as trees of pieces, and the smaller functions that a reduction tries.
//!
//! A text names a function's variables as `‹NAME:TYPE›`. Those whose name is in [`POOL`] have a value from the start, and all others
//! belong to one piece, which sets them before it reads them. **So a function stays well defined without any of its
//! pieces**, and a reduction can never turn a real difference into a program that reads what nothing set. A strict operator's
//! condition is made true in the same piece for the same reason.

use crate::rng::mix;
use std::collections::{BTreeMap, BTreeSet};

/// A number that looks random, and is always the same for this name. A variable's first value comes from this, so it stays the same whatever else a reduction removes.
pub fn mix_name(seed: u64, name: &str) -> u64 {
    name.bytes()
        .fold(mix(seed), |all, it| mix(all ^ u64::from(it)))
}

/// The variables that each piece may read and write.
pub const POOL: [&str; 2] = ["a", "b"];

/// The types, traits and functions that others use, by name. Names are unique among all seeds.
pub type Items = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Leaf(String),
    /// Bodies between texts, of which there is one more. Each body can stand alone in place of the whole.
    Nest(Vec<String>, Vec<Vec<Node>>),
}

/// How the answers on wasm32 relate to those of 64 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wasm {
    /// They are the same.
    Same,
    /// It computes with a `usize`, so they may differ. Only `-O0` and `-O3` have to agree.
    Word,
    /// Each step's 64-bit result is a part of the answer, so it traps just where that isn't an unsigned number of 32 bits.
    TrapsUnsigned,
    /// The same for a signed one.
    TrapsSigned,
    /// Above 2^32, the answer has a number in its low 32 bits, and it traps just where that is before the first or after the last.
    TrapsOutside(u64, u64),
    /// `mir2llvm` refuses something in it for wasm32, by design.
    Refused,
}

impl Wasm {
    /// Of a function that calls this other one.
    pub fn with(self, callee: Wasm) -> Wasm {
        match (callee, self) {
            (Wasm::Refused, _) | (_, Wasm::Refused) => Wasm::Refused,
            (Wasm::Same, own) => own,
            (other, _) => other,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Case {
    /// Its path.
    pub name: String,
    pub seed: u64,
    pub body: Vec<Node>,
    pub wasm: Wasm,
    /// Whether `mir2llvm-tv` has a rule for all of it.
    pub is_modeled: bool,
}

pub fn text(body: &[Node]) -> String {
    let mut all = String::new();
    for node in body {
        match node {
            Node::Leaf(it) => all.push_str(it),
            Node::Nest(texts, bodies) => {
                for (index, own) in texts.iter().enumerate() {
                    all.push_str(own);
                    all.push('\n');
                    if let Some(body) = bodies.get(index) {
                        all.push_str(&text(body));
                    }
                }
            }
        }
        all.push('\n');
    }
    all
}

/// The number of pieces.
pub fn size(body: &[Node]) -> usize {
    body.iter()
        .map(|it| match it {
            Node::Leaf(_) => 1,
            Node::Nest(_, bodies) => 1 + bodies.iter().map(|it| size(it)).sum::<usize>(),
        })
        .sum()
}

/// All that is a step smaller, those with the least left first.
pub fn smaller(body: &[Node]) -> Vec<Vec<Node>> {
    let mut found = Vec::new();
    let mut length = body.len();
    while length > 0 {
        for start in (0..body.len()).step_by(length) {
            let end = (start + length).min(body.len());
            found.push([&body[..start], &body[end..]].concat());
        }
        length /= 2;
    }
    for (at, node) in body.iter().enumerate() {
        let Node::Nest(texts, bodies) = node else {
            continue;
        };
        let with = |own: Vec<Node>| [&body[..at], &own, &body[at + 1..]].concat();
        found.extend(bodies.iter().map(|it| with(it.clone())));
        for (index, own) in bodies.iter().enumerate() {
            for less in smaller(own) {
                let mut bodies = bodies.clone();
                bodies[index] = less;
                found.push(with(vec![Node::Nest(texts.clone(), bodies)]));
            }
        }
    }
    found.sort_by_key(|it| size(it));
    found
}

/// The items that this text needs, and those that they need.
pub fn used(text: &str, items: &Items) -> String {
    let mut wanted = BTreeSet::new();
    let mut open = vec![text];
    while let Some(text) = open.pop() {
        for word in text.split(|it: char| !(it.is_ascii_alphanumeric() || it == '_' || it == ':')) {
            let word = word.trim_matches(':');
            // Rattle's own paths go on after a type's name.
            for name in [word, word.split("::").next().unwrap_or(word)] {
                if let Some((name, item)) = items.get_key_value(name)
                    && wanted.insert(name)
                {
                    open.push(item);
                }
            }
        }
    }
    wanted.iter().map(|it| items[*it].as_str()).collect()
}

/// The variables that a text names, as `NAME:TYPE`, in order.
pub fn variables(text: &str) -> BTreeSet<&str> {
    text.split('‹')
        .skip(1)
        .filter_map(|it| it.split('›').next())
        .collect()
}

pub fn is_pooled(variable: &str) -> bool {
    POOL.contains(&variable.split(':').next().unwrap_or_default())
}
