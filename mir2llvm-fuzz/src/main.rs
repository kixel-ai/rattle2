//! Compares all that runs MIR on random programs. See docs/testing.md. **This is a test, and proves nothing**: Rattle's proof ends at
//! MIR, and what no seed reached is unknown.

mod backend;
mod check;
mod extremes;
mod mir;
mod rattle;
mod rng;
mod rt;
mod shrink;
#[cfg(test)]
mod test;
mod tree;

use backend::{Inputs, Result};
use check::{Failure, Setup, Task, Wrong};
use mir2llvm::tools;
use rattle::Rattle;
use rattle_ir::parse::parse;
use rng::Rng;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tree::{Case, Items};

const USAGE: &str = "usage: mir2llvm-fuzz --extremes | [--tier1 | --tier2] [--start SEED] [--seeds N] [--minutes M] [--functions N] [--validated]

  --tier1    MIR that this writes itself (the default)
  --tier2    Rattle that its compiler makes MIR from, which Rattle's interpreter also runs. It needs the toolchain
  --extremes  no random program: every pair of edges through Rattle's float `min` and `max` and MIR's `min`, `max`, `minimum` and
             `maximum`, scalar and SIMD, which Rattle's interpreter also runs. It needs the toolchain, and takes no other argument
  --start    the first seed, or 0
  --seeds    how many seeds, each a program of many functions. 1 if there is no --minutes, and else no limit
  --minutes  start no other seed after this time
  --functions  how many functions a program has, 96 if it isn't given and at most 256
  --validated  only functions that `mir2llvm-tv` can take, and each of them has to be validated";

/// How many functions a program has. LLVM and `rustc` take most of the time to start.
const FUNCTIONS: usize = 96;
/// How many inputs all of them get besides the edges.
const RANDOM_INPUTS: usize = 12;

struct Arguments {
    is_rattle: bool,
    start: u64,
    seeds: Option<u64>,
    time: Option<Duration>,
    functions: usize,
    is_strict: bool,
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.iter().any(|it| it == "--help" || it == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let done = match words.as_slice() {
        [only] if only == "--extremes" => extremes::run(),
        _ => arguments(&words).and_then(|it| campaign(&it)),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(it) => {
            eprintln!("error: {it}");
            ExitCode::FAILURE
        }
    }
}

fn arguments(words: &[String]) -> Result<Arguments> {
    let mut all = Arguments {
        is_rattle: false,
        start: 0,
        seeds: None,
        time: None,
        functions: FUNCTIONS,
        is_strict: false,
    };
    let mut words = words.iter();
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or(format!("{word} needs a value\n{USAGE}"));
        let number = |it: &String| {
            it.parse::<u64>()
                .map_err(|_| format!("{word} takes a number, not {it}"))
        };
        match word.as_str() {
            "--tier1" => all.is_rattle = false,
            "--tier2" => all.is_rattle = true,
            "--validated" => all.is_strict = true,
            "--start" => all.start = number(value()?)?,
            "--seeds" => {
                all.seeds = match number(value()?)? {
                    0 => return Err(format!("{word} takes at least 1")),
                    it => Some(it),
                }
            }
            "--functions" => {
                let count = usize::try_from(number(value()?)?).unwrap_or(usize::MAX);
                if !(1..=rt::FUNCTIONS).contains(&count) {
                    return Err(format!("{word} takes 1 to {}", rt::FUNCTIONS));
                }
                all.functions = count;
            }
            "--minutes" => {
                let minutes = value()?;
                let seconds = minutes.parse::<f64>().map(|it| it * 60.0);
                let time = seconds
                    .ok()
                    .and_then(|it| Duration::try_from_secs_f64(it).ok());
                all.time = Some(time.ok_or(format!("{word} takes a number, not {minutes}"))?);
            }
            _ => return Err(format!("unknown argument {word}\n{USAGE}")),
        }
    }
    if all.time.is_none() {
        all.seeds = all.seeds.or(Some(1));
    }
    Ok(all)
}

/// A folder for the files of this process.
fn own_folder() -> Result<PathBuf> {
    let folder = PathBuf::from(".tmp/fuzz").join(std::process::id().to_string());
    std::fs::create_dir_all(&folder).map_err(|it| format!("{folder:?}: {it}"))?;
    Ok(folder)
}

fn campaign(arguments: &Arguments) -> Result<()> {
    let folder = own_folder()?;
    let setup = Setup {
        folder: folder.clone(),
        // The harness for wasm32 only passes numbers, and these functions take bytes.
        has_wasm: !arguments.is_rattle,
        tamper: None,
        is_strict: arguments.is_strict,
        undecided: Default::default(),
    };
    let rattle = match arguments.is_rattle {
        true => Some(Rattle::find()?),
        false => None,
    };
    let start = Instant::now();
    let mut seeds = 0;
    let done = loop {
        let is_late = arguments
            .time
            .is_some_and(|it| seeds > 0 && start.elapsed() >= it);
        if is_late || arguments.seeds.is_some_and(|it| seeds >= it) {
            break Ok(());
        }
        let seed = arguments.start.wrapping_add(seeds);
        let done = match &rattle {
            Some(it) => tier2(&setup, it, seed, arguments.functions),
            None => tier1(&setup, seed, arguments.functions),
        };
        if let Err(it) = done {
            break Err(it);
        }
        seeds += 1;
    };
    // A report has all that it needs in its text.
    let _ = std::fs::remove_dir_all(&folder);
    done?;
    if arguments.is_strict {
        println!("`mir2llvm-tv` validated each function of these.");
    }
    println!(
        "{seeds} programs of {} functions had the same answers everywhere, in {:.1?}. This proves nothing. Of the \
         validator's verdicts, {} are open, as no solver answered in time.",
        arguments.functions,
        start.elapsed(),
        setup.undecided.load(Ordering::Relaxed),
    );
    Ok(())
}

fn inputs(seed: u64) -> Inputs {
    let mut rng = Rng::new(!seed);
    let edges = [
        0,
        1,
        0x7f,
        0x80,
        0xffff_ffff,
        0x8000_0000_8000_0000,
        u64::MAX,
        1 << 63,
    ];
    let random = (0..RANDOM_INPUTS).map(|it| {
        if it % 3 == 0 {
            rng.edge(64) as u64
        } else {
            rng.next()
        }
    });
    Inputs::Numbers(edges.into_iter().chain(random).collect())
}

/// How many functions to make for each that has to be validated.
const SPARE: usize = 8;

/// The functions of a seed. With `is_strict` they are the first that the validator can take, for each target that they run on.
fn picked(
    setup: &Setup,
    functions: usize,
    make: impl FnOnce(usize) -> Vec<Case>,
) -> Result<Vec<Case>> {
    if !setup.is_strict {
        return Ok(make(functions));
    }
    let mut cases = make((SPARE * functions).min(rt::FUNCTIONS));
    cases.retain(|it| {
        it.is_modeled
            && (!setup.has_wasm || it.wasm == tree::Wasm::Refused || it.is_modeled_on_wasm)
    });
    if cases.len() < functions {
        let count = cases.len();
        return Err(format!(
            "only {count} functions of this seed can be validated"
        ));
    }
    cases.truncate(functions);
    Ok(cases)
}

fn tier1(setup: &Setup, seed: u64, functions: usize) -> Result<()> {
    let mut items = mir::items();
    let cases = picked(setup, functions, |it| mir::cases(seed, it, &mut items))?;
    let inputs = inputs(seed);
    let probe = |cases: &[&Case], inputs: &Inputs, only: Option<&Wrong>| {
        check_mir(setup, cases, &items, inputs, only)
    };
    let text = |cases: &[&Case]| mir::program(cases, &items);
    settle(setup, "tier1", seed, &cases, &inputs, &probe, &text)
}

fn tier2(setup: &Setup, rattle: &Rattle, seed: u64, functions: usize) -> Result<()> {
    let mut items = rt::items();
    let cases = picked(setup, functions, |it| rt::cases(seed, it, &mut items))?;
    let mut rng = Rng::new(!seed);
    let mut inputs = Vec::new();
    // The first byte is the number of the function.
    let numbers = (0..rt::FUNCTIONS).filter(|&it| cases.iter().any(|own| own.name == rt::path(it)));
    for number in numbers {
        for length in [0, 1, 3, 8, 21] {
            let bytes = (0..length).map(|_| rng.edge(8) as u8);
            inputs.push(std::iter::once(number as u8).chain(bytes).collect());
        }
    }
    let probe = |cases: &[&Case], inputs: &Inputs, only: Option<&Wrong>| {
        let text = rt::program(cases, &items);
        let done = check_rattle(setup, rattle, cases, &text, inputs, only);
        done.map_err(|it| {
            // One function calls all, by the first byte.
            let called = match (inputs, it.input) {
                (Inputs::Bytes(all), Some(at)) => all[at].first().map(|&it| rt::path(it.into())),
                _ => None,
            };
            let case = cases
                .iter()
                .position(|it| Some(&it.name) == called.as_ref());
            Failure { case, ..it }
        })
    };
    let text = |cases: &[&Case]| rt::program(cases, &items);
    let inputs = Inputs::Bytes(inputs);
    settle(setup, "tier2", seed, &cases, &inputs, &probe, &text)
}

fn check_rattle(
    setup: &Setup,
    rattle: &Rattle,
    cases: &[&Case],
    text: &str,
    inputs: &Inputs,
    only: Option<&Wrong>,
) -> std::result::Result<(), Failure> {
    let folder = setup
        .work()
        .map_err(|it| Failure::new(Wrong::Frontend, it))?;
    let ran = rattle.run(&folder, text, inputs);
    let _ = std::fs::remove_dir_all(folder);
    let (program, answers) = ran?;
    setup.check(Task {
        program: &program,
        cases,
        exports: &[rt::ENTRY.to_string()],
        inputs,
        known: Some(&answers),
        only,
    })
}

/// Checks all of them at once, and looks for the smallest that fails if they do.
fn settle(
    setup: &Setup,
    tier: &str,
    seed: u64,
    cases: &[Case],
    inputs: &Inputs,
    probe: shrink::Probe,
    text: &dyn Fn(&[&Case]) -> String,
) -> Result<()> {
    let all: Vec<&Case> = cases.iter().collect();
    let Err(failure) = probe(&all, inputs, None) else {
        return Ok(());
    };
    eprintln!(
        "seed {seed} failed: {:?}: {}\nNow for a smaller one.",
        failure.wrong, failure.details
    );
    let shrunk = shrink::shrink(cases, inputs, &failure, probe);
    let options = match setup.is_strict {
        true => format!("--{tier} --validated"),
        false => format!("--{tier}"),
    };
    Err(report(
        &options, seed, cases, inputs, &failure, shrunk, text,
    ))
}

fn check_mir(
    setup: &Setup,
    cases: &[&Case],
    items: &Items,
    inputs: &Inputs,
    only: Option<&Wrong>,
) -> std::result::Result<(), Failure> {
    let text = mir::program(cases, items);
    let program = parse(&text).map_err(|it| Failure::new(Wrong::Frontend, it.to_string()))?;
    let exports: Vec<String> = cases.iter().map(|it| it.name.clone()).collect();
    setup.check(Task {
        program: &program,
        cases,
        exports: &exports,
        inputs,
        known: None,
        only,
    })
}

/// Writes the program of a failure to a file, and says how to run it again.
fn report(
    options: &str,
    seed: u64,
    cases: &[Case],
    inputs: &Inputs,
    failure: &Failure,
    shrunk: Option<shrink::Shrunk>,
    text: &dyn Fn(&[&Case]) -> String,
) -> String {
    let (program, failure, inputs) = match &shrunk {
        Some(it) => (text(&[&it.case]), &it.failure, &it.inputs),
        // Only all of them together fail.
        None => (text(&cases.iter().collect::<Vec<_>>()), failure, inputs),
    };
    let input = failure
        .input
        .map_or("all inputs".into(), |it| inputs.show(it));
    let name = format!(
        ".tmp/fuzz/{}-{seed}.txt",
        options.trim_start_matches('-').replace(" --", "-")
    );
    let head = format!(
        "{:?} at {input}: {}\nAgain: just fuzz-mir {options} --start {seed} --functions {}",
        failure.wrong,
        failure.details,
        cases.len()
    );
    let saved = tools::save(PathBuf::from(&name), &format!("{head}\n\n{program}"));
    let place = saved.map_or_else(|it| it, |_| format!("The program is in {name}"));
    match shrunk {
        Some(_) => format!("{head}\n{place}:\n{program}"),
        None => format!("{head}\nNo function fails alone. {place}"),
    }
}
