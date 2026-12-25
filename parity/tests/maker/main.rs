//! Compares what makes a plan in Rattle with `snek`'s own: each step with its command, inputs, outputs and key, what those show and
//! what is kept of them, or why some crates have no plan.

extern crate alloc;

mod changes;
mod checkout;
mod damaged;
mod ours;
#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;
mod world;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};

use plan::{Foreign, Level, Mode, Printing};
use simulate::file;

/// Every mode, with this foreign code for the one that needs some.
fn modes(foreign: &Foreign) -> Vec<Mode> {
    let prove = |executable| Mode::Prove { executable };
    let list = |it: &str| it.split_whitespace().map(ToOwned::to_owned).collect();
    let image = file("image");
    vec![
        prove(None),
        prove(Some(Level::Default)),
        prove(Some(Level::O3)),
        Mode::Tests,
        Mode::Unproved,
        Mode::Entry {
            path: "a::f".to_owned(),
        },
        Mode::Marks {
            functions: file("functions"),
        },
        Mode::Foreign,
        Mode::Linked(foreign.clone()),
        Mode::Joined {
            image,
            axioms: None,
        },
        Mode::Joined {
            image,
            axioms: Some(list("a b::c")),
        },
        Mode::Trial { only: Vec::new() },
        Mode::Trial { only: list("f g") },
    ]
}

/// What one function of each kind asks of a program's answers.
fn printing() -> Printing {
    let list = |it: &str| it.split_whitespace().map(ToOwned::to_owned).collect();
    Printing {
        wanted: answers::Wanted {
            shown: list("a::s"),
            exports: list("a::f a::b::g"),
            interpreted: list("a::f a::b::h"),
            calls: Some("a::calls".to_owned()),
        },
        cases: file("cases"),
    }
}
