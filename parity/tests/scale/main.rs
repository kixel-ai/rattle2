//! Runs what the schedule, the ledger and the plan in Rattle decide of 500 made-up crates, about as many steps as a workspace of that size
//! has. Each has to be believed, and every step to be done. With `SNEK_SCALE=FOLDER` it also writes what each reads there, and prints how
//! long each takes in Rust, as `just snek-bench` has it, which times the same files in Rattle's own executable.

extern crate alloc;

use snek::{Digest, answers, ledger, plan, session};

#[path = "../plan/crates.rs"]
#[allow(dead_code, reason = "the plan's test uses the rest")]
mod crates;
#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;
#[path = "../ledger/transcript.rs"]
#[allow(dead_code, reason = "the ledger's test uses the rest")]
mod transcript;

use crates::{Subject, both, subject, tells};
use plan::{Aim, Crate, Mode, Plan};
use simulate::{Random, file, toolchain, tools};
use std::collections::BTreeSet;
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;
use transcript::{Told, Transcript};

const CRATES: usize = 500;
/// How often each is timed.
const ROUNDS: usize = 15;

/// A plan that proves a crate and its program, compiles that with no proof and tries its proofs, for each of so many crates. Each needs up to two of those not
/// long before it, and all that these need. With it come its claims that a crate is proven, and what each has to be of.
fn plan() -> (Plan, Vec<(Aim, Subject)>) {
    let mut random = Random(1);
    let mut all: Vec<Crate> = Vec::new();
    let mut plan = Plan::new();
    let mut claims = Vec::new();
    for at in 0..CRATES {
        let mut below = BTreeSet::new();
        for _ in 0..random.below(3).min(at) {
            let one = at - 1 - random.below(at.min(60));
            let names = all[one].below.iter();
            below.extend(names.map(|it| it[6..].parse::<usize>().expect("its number")));
            below.insert(one);
        }
        let mut it = both(&format!("scale_{at}"));
        it.below = below.iter().map(|it| format!("scale_{it}")).collect();
        let mut chain: Vec<Crate> = below.iter().map(|it| all[*it].clone()).collect();
        chain.push(it.clone());
        let before = plan.aims().len();
        let level = Some(plan::Level::Default);
        for mode in [
            Mode::Prove { executable: None },
            Mode::Prove { executable: level },
            Mode::Unproved,
            Mode::Trial { only: Vec::new() },
        ] {
            let printing = simulate::printing();
            plan.add(&chain, &mode, &simulate::logic(), &tools(), Some(&printing))
                .expect("a plan");
        }
        for aim in &plan.aims()[before..] {
            if aim.folder == it.folder && matches!(aim.claim, plan::Claim::Proven { .. }) {
                claims.push((aim.clone(), subject(&chain, aim)));
            }
        }
        all.push(it);
    }
    (plan, claims)
}

/// What the Rattle says of these bytes. Where that is wanted it is also timed, beside what has nearly as much to read and nothing to
/// decide, and both are written.
fn run(name: &str, read: &[u8], bytes: &[u8], of: fn(&[u8]) -> Vec<u8>) -> Vec<u8> {
    let Some(folder) = std::env::var_os("SNEK_SCALE") else {
        return of(bytes);
    };
    let folder = Path::new(&folder).join(name);
    std::fs::create_dir(&folder).expect("a new folder");
    std::fs::write(folder.join("read"), read).expect("a folder to write to");
    std::fs::write(folder.join("all"), bytes).expect("a folder to write to");
    let time = |bytes: &[u8]| {
        let start = Instant::now();
        black_box(of(black_box(bytes)));
        start.elapsed()
    };
    // By turns, so that both see the same of what else runs here.
    let both = |_| (time(read), time(bytes));
    let all: Vec<_> = (0..ROUNDS).map(both).collect();
    let reads = all.iter().map(|it| it.0).min().expect("some");
    let whole = all.iter().map(|it| it.1).min().expect("some");
    println!("{name} {} {}", reads.as_micros(), whole.as_micros());
    of(bytes)
}

#[test]
fn a_large_workspace_is_decided() {
    let (plan, claims) = plan();
    let steps = plan.steps().count();
    if std::env::var_os("SNEK_SCALE").is_some() {
        println!("steps {steps}");
        println!("claims {}", claims.len());
        let inputs: usize = plan.steps().map(|it| it.1.inputs.len()).sum();
        println!("inputs {inputs}");
    }

    let made = |step: &plan::Step| {
        step.outputs
            .iter()
            .map(|it| (it.clone(), file(it)))
            .collect()
    };
    let mut it = Transcript::new(&plan, &toolchain());
    let written = it.bytes.len();
    let plan_only = it.bytes.clone();
    for (id, step) in plan.steps() {
        it.tells(id, &Told::Passed(made(step)));
    }
    let told = it.bytes.len();
    // Of a ledger that was told nothing, each claim is only read.
    let untold = |it: &Transcript<'_>| [&plan_only, &it.bytes[told..]].concat();
    for (aim, _) in &claims {
        it.bytes.push(5);
        it.aim(aim);
    }
    run("ledger", &untold(&it), &it.bytes, snek_plan::replay);
    it.bytes.truncate(told);
    for (aim, of) in &claims {
        it.bytes.push(6);
        tells(&mut it, of);
        it.aim(aim);
    }
    // Each is proven, and has its key.
    let out = run("plan", &untold(&it), &it.bytes, snek_plan::replay);
    assert_eq!(out.len(), steps + 33 * claims.len());
    assert!(out[steps..].chunks(33).all(|it| it[0] == 10));

    for (name, policy, tag, mark) in [("warm", 0, 1, 5), ("afresh", 1, 3, 6)] {
        it.bytes.truncate(written);
        for at in 0..steps {
            it.number(0);
            it.number(1 + at % 3);
            it.bytes.push(1);
        }
        it.bytes.push(policy);
        it.number(8);
        let read = it.bytes.len();
        // The lowest is next each time, as all before it have ended.
        for (id, step) in plan.steps() {
            it.bytes.extend([0, tag]);
            it.id(id);
            it.files(&made(step));
        }
        it.bytes.extend([0, 6]);
        let out = run(
            &format!("schedule-{name}"),
            &it.bytes[..read],
            &it.bytes,
            snek_schedule::replay,
        );
        let states = &out[out.len() - 2 * steps..];
        assert!(states.chunks(2).all(|it| it == [mark, 1]));
    }
}
