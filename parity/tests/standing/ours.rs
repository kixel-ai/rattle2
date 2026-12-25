//! Every crate here.

use crate::checkout::{chain, crates, entries, fill, manifest, root_file};
use crate::crates::subject;
use crate::plan::{Mode, Plan};
use crate::question::over;
use crate::run::World;
use crate::session::Policy;
use crate::simulate::{Random, foreign, logic, toolchain, tools};
use crate::spoiled::role;

/// So that each of ours still is `proven` or `conditional` once what checks its plan decides.
#[test]
fn both_say_the_same_of_each_crate() {
    let entries = entries();
    let crates = crates(&entries);
    let manifest = manifest(&root_file(), &entries);
    let mut random = Random(1);
    for folder in crates.keys() {
        let mode = match manifest.foreign(folder) {
            Some(it) => {
                let mut foreign = foreign();
                foreign.image = it.image.clone();
                foreign.axioms = (it.axioms.clone(), None);
                foreign.stack = it.stack;
                Mode::Linked(foreign)
            }
            None => Mode::Prove { executable: None },
        };
        let mut crates = chain(&manifest, &crates, folder);
        fill(&manifest, &mut crates);
        let mut plan = Plan::new();
        plan.add(&crates, &mode, &logic(), &tools(), None)
            .expect("a plan");
        let world = World {
            toolchain: toolchain(),
            policy: Policy::Afresh,
            jobs: 5,
            cached: 2,
            failing: 1 << 20,
        };
        let mut asked = over(&plan, &world, &mut random);
        for aim in plan.aims() {
            let is_right = asked.settles(aim, &subject(&crates, aim), role(&mode, aim));
            assert!(is_right, "{} in the plan of {folder}", aim.folder);
        }
        asked.compare();
    }
}
