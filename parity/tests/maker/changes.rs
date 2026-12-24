//! Each input that a key can depend on, changed alone: both keys change alike, or neither does.

use crate::plan::{Crate, Kind, Mode, Plan};
use crate::simulate::{file, foreign, logic, tools};
use crate::world::{Added, World};
use crate::{modes, printing};
use std::collections::BTreeMap;

const ROOT: &str = include_str!("../../../snek.toml");

/// A crate with a file in each place that a step treats in its own way.
fn whole(name: &str, roots: &[&str]) -> Crate {
    let paths = [
        "src/inner.rt",
        "specs/Spec.antt",
        "specs/note.txt",
        "lemmas/Lemma.antt",
        "proofs/Impls.antt",
        "proofs/Impls/It.antt",
        "proofs/Lib.antt",
        "proofs/note.txt",
        "README.md",
    ];
    let paths = roots.iter().chain(&paths);
    let files = paths.map(|it| ((*it).to_owned(), file(&format!("{name}/{it}"))));
    Crate {
        folder: format!("rattle/{name}"),
        files: files.collect(),
        below: Vec::new(),
        is_foreign: false,
        of_program: ["src/main.rt".to_owned()].into(),
    }
}

/// `c` uses `b`, and `b` uses `a`, whose foreign functions it calls.
pub fn world(mode: Mode, is_printed: bool) -> World {
    let deps = [("a", ""), ("b", "\"a\""), ("c", "\"b\"")];
    let entries = deps.map(|(name, deps)| (name.to_owned(), format!("deps = [{deps}]\n")));
    let mut a = whole("a", &["src/lib.rt"]);
    a.is_foreign = true;
    let last = whole("c", &["src/lib.rt", "src/main.rt"]);
    World {
        logic: logic(),
        tools: tools(),
        root: ROOT.to_owned(),
        entries: entries.into(),
        is_asked: false,
        added: vec![Added {
            crates: vec![a, whole("b", &["src/lib.rt"]), last],
            has_own: false,
            mode,
            printing: is_printed.then(printing),
        }],
    }
}

/// The same world with one thing changed, each by its name.
fn changed(world: &World) -> Vec<(String, World)> {
    let mut all = Vec::new();
    let mut add = |name: String, change: &dyn Fn(&mut World)| {
        let mut it = world.clone();
        change(&mut it);
        all.push((name, it));
    };
    let edited = file("edited");
    for (index, one) in world.added[0].crates.iter().enumerate() {
        let name = one.name().to_owned();
        for path in one.files.keys() {
            add(format!("{name}/{path}"), &|it| {
                it.added[0].crates[index].files.insert(path.clone(), edited);
            });
            add(format!("{name} lacks {path}"), &|it| {
                it.added[0].crates[index].files.remove(path);
            });
            let new = path.replace("src/", "src/new_").replace(".antt", "2.antt");
            add(format!("{name} has {new} too"), &|it| {
                it.added[0].crates[index].files.insert(new.clone(), edited);
            });
            add(format!("{name} has {path} for its program"), &|it| {
                it.added[0].crates[index].of_program.insert(path.clone());
            });
        }
        add(format!("{name} is foreign, or isn't"), &|it| {
            it.added[0].crates[index].is_foreign ^= true;
        });
        add(format!("{name} is renamed"), &|it| {
            it.added[0].crates[index].folder += "_new";
            let entry = it.entries.remove(&name).expect("its own");
            for text in it.entries.values_mut() {
                *text = text.replace(&format!("\"{name}\""), &format!("\"{name}_new\""));
            }
            it.entries.insert(format!("{name}_new"), entry);
        });
        add(format!("{name} is elsewhere"), &|it| {
            it.added[0].crates[index].folder = format!("rattle/x/{name}");
            let entry = it.entries.remove(&name).expect("its own");
            for text in it.entries.values_mut() {
                *text = text.replace(&format!("\"{name}\""), &format!("\"x/{name}\""));
            }
            it.entries.insert(format!("x/{name}"), entry);
        });
    }
    add("c names a too".to_owned(), &|it| {
        it.entries
            .insert("c".to_owned(), "deps = [\"a\", \"b\"]\n".to_owned());
    });
    add("b names nothing".to_owned(), &|it| {
        it.entries.insert("b".to_owned(), String::new());
    });
    for which in 0..2 {
        fn list(it: &mut World, which: usize) -> &mut Vec<String> {
            if which == 0 {
                &mut it.logic.crates
            } else {
                &mut it.logic.linux
            }
        }
        add(format!("logic {which} has more"), &|it| {
            list(it, which).push("More".to_owned());
        });
        add(format!("logic {which} in another order"), &|it| {
            list(it, which).reverse();
        });
    }
    for which in 0..4 {
        fn files(it: &mut World, which: usize) -> &mut BTreeMap<String, snek::Digest> {
            let tools = &mut it.tools;
            [
                &mut tools.harness,
                &mut tools.printing,
                &mut tools.joining,
                &mut tools.marking,
            ]
            .into_iter()
            .nth(which)
            .expect("one of four")
        }
        let paths: Vec<_> = files(&mut world.clone(), which).keys().cloned().collect();
        for path in paths {
            add(format!("tool {which} {path}"), &|it| {
                files(it, which).insert(path.clone(), edited);
            });
            add(format!("no tool {which} {path}"), &|it| {
                files(it, which).remove(&path);
            });
            add(format!("tool {which} beside {path}"), &|it| {
                files(it, which).insert(format!("{path}.new"), edited);
            });
        }
    }
    of_mode(world, &mut add);
    if world.added[0].printing.is_some() {
        let lists = ["shown", "exports", "interpreted", "calls", "cases"];
        for (which, name) in lists.into_iter().enumerate() {
            add(format!("other {name}"), &|it| {
                let it = it.added[0].printing.as_mut().expect("some");
                let new = "a::new".to_owned();
                match which {
                    0 => it.wanted.shown.push(new),
                    1 => it.wanted.exports.push(new),
                    2 => it.wanted.interpreted.push(new),
                    3 => it.wanted.calls = Some(new),
                    _ => it.cases = edited,
                }
            });
            add(format!("fewer {name}"), &|it| {
                let it = it.added[0].printing.as_mut().expect("some");
                match which {
                    0 => it.wanted.shown.clear(),
                    1 => it.wanted.exports.clear(),
                    2 => it.wanted.interpreted.clear(),
                    3 => it.wanted.calls = None,
                    _ => {}
                }
            });
        }
    }
    all
}

/// What a mode has of its own.
fn of_mode(world: &World, add: &mut dyn FnMut(String, &dyn Fn(&mut World))) {
    let new = "new".to_owned();
    let edited = file("edited");
    let mut to = |name: &str, mode: Mode| {
        add(name.to_owned(), &|it| it.added[0].mode = mode.clone());
    };
    match &world.added[0].mode {
        Mode::Entry { .. } => to("another function", Mode::Entry { path: new }),
        Mode::Marks { .. } => to("other functions", Mode::Marks { functions: edited }),
        Mode::Trial { only } => {
            let only = only.iter().cloned().chain([new]).collect();
            to("another prefix", Mode::Trial { only });
        }
        Mode::Joined { image, axioms } => {
            let axioms = axioms.clone();
            let image = *image;
            to(
                "another image",
                Mode::Joined {
                    image: edited,
                    axioms: axioms.clone(),
                },
            );
            if let Some(mut axioms) = axioms {
                axioms.push(new);
                let axioms = Some(axioms);
                to("another axiom", Mode::Joined { image, axioms });
            }
        }
        Mode::Linked(foreign) => {
            let mut other = |name: &str, change: &dyn Fn(&mut crate::Foreign)| {
                let mut foreign = foreign.clone();
                change(&mut foreign);
                to(name, Mode::Linked(foreign));
            };
            other("another script", &|it| it.image = "new.sh".to_owned());
            other("another source", &|it| {
                it.sources.insert("new.c".to_owned(), edited);
            });
            other("an edited source", &|it| {
                it.sources.insert("native/udp.c".to_owned(), edited);
            });
            other("another list", &|it| {
                it.axioms.0 = "new.axioms".to_owned();
            });
            other("an edited list", &|it| it.axioms.1 = Some(edited));
            other("no list", &|it| it.axioms.1 = None);
            other("more stack", &|it| it.stack *= 2);
        }
        _ => {}
    }
}

/// The keys in the answer, which are what it ends with. A plan that needs no more than its steps say has none beside them.
fn keys(answer: &[u8], plan: &Plan) -> Vec<Vec<u8>> {
    let count = plan.steps().count();
    let keys = &answer[answer.len() - 32 * count..];
    keys.chunks(32).map(<[u8]>::to_vec).collect()
}

/// Changes that no step of a plan reads.
fn is_unseen(name: &str) -> bool {
    name.contains("README")
}

#[test]
fn both_change_the_same_keys() {
    let mut silent = Vec::new();
    for (index, mode) in modes(&foreign()).into_iter().enumerate() {
        for is_printed in [false, true] {
            // What is printed goes with a proof.
            if is_printed && !matches!(mode, Mode::Prove { .. }) {
                continue;
            }
            let world = world(mode.clone(), is_printed);
            let base = world.compare();
            assert!(base.are_planned[0], "{mode:?}");
            let before = keys(&base.answer, &base.plan);
            for (name, world) in changed(&world) {
                let made = world.compare();
                if !made.are_planned[0] {
                    continue;
                }
                let is_same = keys(&made.answer, &made.plan) == before;
                assert!(!is_unseen(&name) || is_same, "{name} in {mode:?}");
                if is_same && !is_unseen(&name) {
                    silent.push((index, is_printed, name));
                }
            }
        }
    }
    // An edited file changes some key of each proof of the crate and of a build of it, but for those that Rattle is never given.
    let is_read = |it: &&(usize, bool, String)| {
        let (index, _, name) = it;
        let edited = name.starts_with("a/") || name.starts_with("b/") || name.starts_with("c/");
        let is_proof = [0, 1, 2, 3, 8, 10].contains(index);
        let is_ours = name.contains("/src/") || is_proof;
        edited && is_ours && !(name == "c/src/main.rt" && *index == 3) && *index < 11
    };
    let silent: Vec<_> = silent.iter().filter(is_read).collect();
    assert!(silent.is_empty(), "{silent:?}");
}

/// Each step reads what tells it apart from any other: no two have one key.
#[test]
fn no_two_steps_have_one_key() {
    for mode in modes(&foreign()) {
        let made = world(mode, true).compare();
        let mut keys = keys(&made.answer, &made.plan);
        let tools = made.plan.steps().filter(|it| it.1.kind == Kind::Build);
        assert!(tools.count() <= keys.len());
        let count = keys.len();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), count);
    }
}
