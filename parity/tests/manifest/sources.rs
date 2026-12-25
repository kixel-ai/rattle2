//! What crates say of the folders in parity/, of which many say the same and some something else.

use crate::files::{Faults, Files, Known, a_root, compare, is_some, one_of};
use crate::simulate::Random;
use crate::{Seen, check};

const PINS: [&str; 3] = ["moq.main", "moq.old", "b c.d.e"];
const HARNESSES: [&str; 3] = ["h", "i/j", "h/j"];
const PATHS: [&str; 3] = ["a", "a/b", "b"];

/// The hash of a file, which is mostly the same for the same commit.
fn hash(random: &mut Random, pin: &str, path: &str) -> String {
    let odd = random.below(30) / 29;
    let at = PINS.iter().position(|it| *it == pin).expect("one") + pin.len() + path.len() + odd;
    format!("{at:040x}")
}

fn a_crate(random: &mut Random) -> String {
    let mut out = String::new();
    if is_some(random, 40) {
        out += "[rs]\nexports = []\n";
        for _ in 0..1 + random.below(2) {
            out += &format!(
                "[[rs.benches]]\npackage = \"{}\"\n",
                one_of(random, &HARNESSES)
            );
            if is_some(random, 40) {
                out += &format!("harness = \"{}\"\n", one_of(random, &HARNESSES));
            }
            if is_some(random, 60) {
                // Most name one commit, so that not all differ.
                let pin = if is_some(random, 80) {
                    PINS[0]
                } else {
                    one_of(random, &PINS)
                };
                out += &format!("checkout = \"{pin}\"\n");
            }
        }
    }
    let harness = is_some(random, 60).then(|| one_of(random, &HARNESSES));
    if let Some(it) = harness {
        out += &format!("[oracle]\nharness = \"{it}\"\n");
        if is_some(random, 40) {
            out += &format!("checkout = \"{}\"\n", PINS[random.below(4) / 3]);
        } else {
            let pins: Vec<_> = PINS.iter().filter(|_| random.below(3) > 0).collect();
            let pins = if pins.is_empty() {
                vec![&PINS[0]]
            } else {
                pins
            };
            out += &format!("ported = {pins:?}\n");
        }
    }
    for pin in PINS {
        if is_some(random, 25) {
            out += &format!("[oracle.files.{pin:?}]\n");
            for path in PATHS {
                if is_some(random, 40) {
                    out += &format!("{path:?} = \"{}\"\n", hash(random, pin, path));
                }
            }
        }
    }
    out
}

#[test]
fn both_find_the_same_sources() {
    let mut random = Random(11);
    let mut seen = Seen::new();
    for _ in 0..6_000 {
        let count = 1 + random.below(4);
        let crates = ["a", "b", "x/c", "x/d"].into_iter().take(count);
        let crates = crates.map(|it| (it.to_owned(), a_crate(&mut random)));
        let files = Files {
            root: a_root(),
            crates: crates.collect(),
        };
        compare(&files, Faults::OneChange, &mut Known::new(), &mut seen);
    }
    check(
        &seen,
        &[
            ("read", 1_500),
            ("sources", 500),
            ("two commits", 200),
            ("the same", 900),
        ],
    );
}
