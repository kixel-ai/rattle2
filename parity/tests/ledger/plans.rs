//! Plans for the tests of the ledger and of the schedule.

use crate::plan::{Crate, Level, Mode, Plan};
use crate::simulate::{self, foreign, library, logic, printing, program, stacked, tools};

/// Every mode, with crates of one to three.
pub fn plans() -> Vec<Plan> {
    let mut calling = library("a");
    calling.is_foreign = true;
    let mut both = program("c");
    both.files.extend(library("c").files);
    let image = simulate::file("image");
    let only = |list: &[&str]| Mode::Trial {
        only: list.iter().map(ToString::to_string).collect(),
    };
    let prove = |executable| Mode::Prove { executable };
    let of_library = [
        prove(None),
        Mode::Tests,
        only(&[]),
        only(&["f", "g"]),
        Mode::Foreign,
    ];
    let of_program = [
        prove(None),
        prove(Some(Level::Default)),
        prove(Some(Level::O3)),
        Mode::Unproved,
        Mode::Entry {
            path: "c::f".to_owned(),
        },
        Mode::Marks { functions: image },
        Mode::Foreign,
        Mode::Linked(foreign()),
        Mode::Joined {
            image,
            axioms: Some(["a".to_owned()].into()),
        },
        Mode::Joined {
            image,
            axioms: None,
        },
        only(&["c::"]),
    ];
    let mut plans = Vec::new();
    let mut add = |crates: &[Crate], modes: &[Mode]| {
        for mode in modes {
            for printing in [None, Some(printing())] {
                let mut plan = Plan::new();
                let crates = stacked(crates);
                if plan
                    .add(&crates, mode, &logic(), &tools(), printing.as_ref())
                    .is_ok()
                {
                    plans.push(plan);
                }
            }
        }
    };
    for below in [library("a"), calling] {
        add(&[below.clone(), library("b")], &of_library);
        add(&[below.clone(), library("b"), both.clone()], &of_program);
        add(&[below, both.clone()], &of_library);
    }
    add(&[library("a")], &of_library);
    plans
}
