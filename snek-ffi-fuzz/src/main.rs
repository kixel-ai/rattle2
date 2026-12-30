//! Has every language that `snek ffi` and `snek js` write bindings for call random APIs of Rattle. See docs/testing.md. **This is a
//! test, and proves nothing**: no prover runs on what a seed makes, and what no seed reached is unknown.

mod bind;
mod check;
mod generate;
mod language;
mod model;
mod rattle;
#[path = "../../mir2llvm-fuzz/src/rng.rs"]
mod rng;
mod run;
mod shrink;
mod source;
#[cfg(test)]
mod test;

// What the tests of recorded calls write their programs with.
#[path = "../../snek-ffi/examples/replay/c.rs"]
mod c;
#[path = "../../snek-ffi/examples/replay/cpp.rs"]
mod cpp;
#[path = "../../snek-ffi/examples/replay/go.rs"]
mod go;
#[path = "../../snek-ffi/examples/replay/kotlin.rs"]
mod kotlin;
#[path = "../../snek-ffi/examples/replay/python.rs"]
mod python;
#[path = "../../snek-ffi/examples/replay/swift.rs"]
mod swift;
#[path = "../../snek-ffi/examples/replay/walk.rs"]
mod walk;

use check::Setup;
use generate::Size;
use language::Language;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

type Error = Box<dyn std::error::Error + Send + Sync>;

const USAGE: &str = "usage: snek-ffi-fuzz [--start SEED] [--seeds N] [--minutes M] [--lang LANGUAGE,...] [--whole]

  --start    the first seed, or 0
  --seeds    how many seeds, each a crate with a script of calls. 1 if there is no --minutes, and else no limit
  --minutes  start no other seed after this time
  --lang     only these of c, cpp, go, swift, python, kotlin, node and web. Without it, all
  --whole    look for no smaller case of a failure, which takes a minute or more";

/// What a seed has. Compilers take most of the time to start.
const SIZE: Size = Size {
    functions: 8,
    calls: 24,
};

struct Arguments {
    start: u64,
    seeds: Option<u64>,
    time: Option<Duration>,
    languages: Option<Vec<Language>>,
    is_whole: bool,
}

fn write(path: &Path, text: &str) -> Result<(), Error> {
    if let Some(it) = path.parent() {
        std::fs::create_dir_all(it)?;
    }
    Ok(std::fs::write(path, text).map_err(|it| format!("{}: {it}", path.display()))?)
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.iter().any(|it| it == "--help" || it == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match arguments(&words).and_then(campaign) {
        Ok(()) => ExitCode::SUCCESS,
        Err(it) => {
            eprintln!("error: {it}");
            ExitCode::FAILURE
        }
    }
}

fn arguments(words: &[String]) -> Result<Arguments, Error> {
    let mut all = Arguments {
        start: 0,
        seeds: None,
        time: None,
        languages: None,
        is_whole: false,
    };
    let mut words = words.iter();
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or(format!("{word} needs a value\n{USAGE}"));
        let number = |it: &String| {
            it.parse::<u64>()
                .map_err(|_| format!("{word} takes a number, not {it}"))
        };
        match word.as_str() {
            "--start" => all.start = number(value()?)?,
            "--seeds" => {
                all.seeds = match number(value()?)? {
                    0 => return Err(format!("{word} takes at least 1").into()),
                    it => Some(it),
                }
            }
            "--minutes" => {
                let minutes = value()?;
                let seconds = minutes.parse::<f64>().map(|it| it * 60.0);
                let time = seconds
                    .ok()
                    .and_then(|it| Duration::try_from_secs_f64(it).ok());
                all.time = Some(time.ok_or(format!("{word} takes a number, not {minutes}"))?);
            }
            "--whole" => all.is_whole = true,
            "--lang" => {
                let languages = value()?.split(',').map(Language::named);
                let mut languages = languages.collect::<Result<Vec<_>, _>>()?;
                languages.sort();
                languages.dedup();
                all.languages = Some(languages);
            }
            _ => return Err(format!("unknown argument {word}\n{USAGE}").into()),
        }
    }
    if all.time.is_none() {
        all.seeds = all.seeds.or(Some(1));
    }
    Ok(all)
}

fn campaign(arguments: Arguments) -> Result<(), Error> {
    let folder = PathBuf::from(".tmp/fuzz").join(std::process::id().to_string());
    let languages = arguments.languages.unwrap_or(Language::ALL.into());
    let setup = Setup::new(std::env::current_dir()?, folder.clone(), languages, None)?;
    let start = Instant::now();
    let seeds = AtomicUsize::new(0);
    let done = loop {
        let count = seeds.load(Ordering::Relaxed) as u64;
        let is_late = arguments
            .time
            .is_some_and(|it| count > 0 && start.elapsed() >= it);
        if is_late || arguments.seeds.is_some_and(|it| count >= it) {
            break Ok(());
        }
        if let Err(it) = one(
            &setup,
            arguments.start.wrapping_add(count),
            arguments.is_whole,
        ) {
            break Err(it);
        }
        seeds.fetch_add(1, Ordering::Relaxed);
    };
    let _ = std::fs::remove_dir_all(&folder);
    done?;
    let of = |it: &AtomicUsize| it.load(Ordering::Relaxed);
    let names: Vec<&str> = setup.languages.iter().map(|it| it.name()).collect();
    println!(
        "{} crates had the interpreter's answers in {}: {} steps, and {} calls that were refused, in {:.1?}. This proves nothing. \
         `mir2llvm-tv` validated {} functions of their glue, and {} are open: no solver answered in time, or they have too many ways through them.",
        of(&seeds),
        names.join(", "),
        of(&setup.seen.calls),
        of(&setup.seen.refused),
        start.elapsed(),
        of(&setup.seen.validated),
        of(&setup.seen.open),
    );
    Ok(())
}

fn one(setup: &Setup, seed: u64, is_whole: bool) -> Result<(), Error> {
    let case = generate::case(seed, SIZE);
    let Err(failure) = setup.check(&case, None) else {
        return Ok(());
    };
    eprintln!("seed {seed} failed: {failure}");
    let (case, failure) = match is_whole {
        true => (case, failure),
        false => {
            eprintln!("Now for a smaller one.");
            shrink::shrink(&case, failure, &|it, kind| setup.check(it, Some(kind)))
        }
    };
    let folder = PathBuf::from(format!(".tmp/fuzz/ffi-{seed}"));
    let _ = std::fs::remove_dir_all(&folder);
    // It fails again, and leaves all that it made for a person to look at.
    let again = setup.check_in(&case, Some(&failure.kind), &folder);
    let failure = again.err().unwrap_or(failure);
    let language = failure
        .kind
        .language
        .map_or(String::new(), |it| format!(" --lang {}", it.name()));
    let head = format!("{failure}\nAgain: just fuzz-ffi --start {seed} --seeds 1{language}");
    write(&folder.join("failure.txt"), &format!("{head}\n"))?;
    let text: Vec<String> = case
        .files()
        .into_iter()
        .filter(|it| it.0 != "snek.toml")
        .map(|it| it.1)
        .collect();
    Err(format!(
        "{head}\nAll of the smallest case is in {}, and this is its crate:\n{}",
        folder.display(),
        text.join("\n")
    )
    .into())
}
