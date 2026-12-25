//! Random crates, most of which something is wrong with.

use crate::plan::{Crate, Mode};
use crate::simulate::{Random, file, foreign, logic, tools};
use crate::world::{Added, World};
use crate::{modes, printing};
use std::collections::BTreeMap;

const FOLDERS: [&str; 14] = [
    "a", "b", "c", "x/a", "x/d", "y/x/b", "a_1", "_", "std", "core", "1a", "A", "", "a-b",
];

/// Some sort in another way by their folders than by their letters, and some are in no part of a crate or only seem to be.
const PATHS: [&str; 22] = [
    "README.md",
    "lemmas/L.antt",
    "lemmas/a/b.antt",
    "proofs/Impls.antt",
    "proofs/Impls/It.antt",
    "proofs/Impls/note",
    "proofs/Impls-2.antt",
    "proofs/Implsx.antt",
    "proofs/Lib.antt",
    "proofs/a.antt",
    "proofs/a/b.antt",
    "proofs/a-b.antt",
    "proofsx/a.antt",
    "specs",
    "specs/.antt",
    "specs/Spec/In.antt",
    "specs/specs/It.antt",
    "src/lib/a.rt",
    "src/lib.rt.antt",
    "src//a.rt",
    "src/é.rt",
    "srcs/lib.rt",
];

fn some(random: &mut Random, percent: usize) -> bool {
    random.below(100) < percent
}

fn one(folder: &str, is_last: bool, random: &mut Random) -> Crate {
    let mut paths: Vec<&str> = Vec::new();
    if !is_last || some(random, 50) {
        paths.push("src/lib.rt");
    }
    if is_last && some(random, 60) {
        paths.push("src/main.rt");
    }
    if some(random, 5) {
        paths.clear();
    }
    paths.extend(PATHS.iter().filter(|_| some(random, 40)));
    let of_program = paths.iter().filter(|_| some(random, 10));
    Crate {
        folder: format!("rattle/{folder}"),
        of_program: of_program.map(|it| (*it).to_owned()).collect(),
        files: paths
            .iter()
            .map(|it| ((*it).to_owned(), file(&format!("{folder}/{it}"))))
            .collect(),
        below: Vec::new(),
        is_foreign: some(random, 20),
    }
}

/// Crates that have a manifest, and are read in an order that need not go with that.
fn crates(random: &mut Random, entries: &BTreeMap<String, String>) -> Vec<Crate> {
    let good: Vec<&str> = entries.keys().map(String::as_str).collect();
    let mut chosen: Vec<&str> = Vec::new();
    for it in good {
        if some(random, 75) {
            chosen.push(it);
        }
    }
    if some(random, 15) {
        chosen.push(FOLDERS[random.below(FOLDERS.len())]);
    }
    if some(random, 10) {
        chosen.reverse();
    }
    let count = chosen.len();
    let mut out = Vec::new();
    for (index, folder) in chosen.into_iter().enumerate() {
        out.push(one(folder, index + 1 == count, random));
    }
    out
}

fn world(random: &mut Random) -> World {
    let names = ["a", "b", "x/d", "z"];
    let mut entries = BTreeMap::new();
    for (index, name) in names.iter().enumerate() {
        let deps = names[..index].iter().filter(|_| some(random, 60));
        let deps: Vec<_> = deps.map(|it| format!("{it:?}")).collect();
        let kept = [
            "",
            "[c.exports]\n\"z::f\" = \"f\"\n\"a::f\" = \"g\"\n\"m::f\" = \"a\"\n",
            "[rs]\nexports = [\"z::f\", \"a::f\"]\ncalls = \"z::calls\"\n",
            "[js]\ncalls = \"z::calls\"\n[js.exports]\n\"z::f\" = \"f\"\n\"a::f\" = \"g\"\n[js.vec]\nany = [\"z::g\", \"a::g\"]\nother = [\"b::g\"]\n",
            "[js.vec]\ncopy = [\"z::g\", \"a::g\"]\n",
        ][random.below(5)];
        let text = format!("deps = [{}]\n{kept}", deps.join(", "));
        entries.insert((*name).to_owned(), text);
    }
    let mut world = World {
        logic: logic(),
        tools: tools(),
        root: include_str!("../../../snek.toml").to_owned(),
        entries,
        is_asked: some(random, 30),
        added: Vec::new(),
    };
    for _ in 0..=random.below(3) {
        let mut crates = crates(random, &world.entries);
        let has_own = some(random, 40);
        if has_own {
            let names: Vec<_> = crates.iter().map(|it| it.name().to_owned()).collect();
            for (index, it) in crates.iter_mut().enumerate() {
                let is_last = index + 1 == names.len();
                let mut below = names[..index].to_vec();
                below.retain(|_| is_last || some(random, 60));
                if some(random, 5) {
                    below.pop();
                }
                if some(random, 5) {
                    below.push("no".to_owned());
                }
                it.below = below;
            }
        }
        let modes = modes(&foreign());
        world.added.push(Added {
            crates,
            has_own,
            mode: modes[random.below(modes.len())].clone(),
            printing: some(random, 40).then(printing),
        });
    }
    world
}

#[test]
fn both_plan_and_refuse_the_same_crates() {
    let mut random = Random(1);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..1_500 {
        let world = world(&mut random);
        let made = world.compare();
        for (added, is_planned) in world.added.iter().zip(&made.are_planned) {
            let name = match (is_planned, &added.mode) {
                (false, _) => "refused".to_owned(),
                (_, Mode::Prove { .. }) => "proved".to_owned(),
                (_, mode) => format!("{mode:?}")
                    .split(['(', ' '])
                    .next()
                    .unwrap_or("")
                    .to_owned(),
            };
            *seen.entry(name).or_default() += 1;
        }
    }
    // All crates here are made up, so no edit of ours changes these.
    assert!(seen["refused"] > 300, "{seen:?}");
    assert!(
        seen.len() >= 10 && seen.values().all(|it| *it > 10),
        "{seen:?}"
    );
}
