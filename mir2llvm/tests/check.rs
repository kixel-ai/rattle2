//! Compares our objects with the answers of Rattle's interpreter, which `just mir` wrote, by the tests of `generated/`.
//!
//! `just llvm` runs it in a shell with the pinned LLVM. Its arguments pick parts and crates: `answers`, `sanitizers`, `mistakes`
//! and `targets`, and `spike` or any other.

#[allow(dead_code, reason = "`emit.rs` uses the rest")]
mod kit;

use kit::replay::{self, SUBJECTS, Subject};
use kit::{Crate, tools};
use mir2llvm::{Facts, Mistake, Options, Request, Target};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

type Result<T> = std::result::Result<T, String>;

/// A crate whose tests are built, and wait for an object of ours.
struct Replay {
    subject: &'static Subject,
    own: Crate,
    exports: Vec<String>,
    tests: Vec<PathBuf>,
}

/// One way to make an object.
#[derive(Clone)]
struct Variant {
    name: String,
    level: u32,
    options: Options,
}

impl Variant {
    fn new(name: &str, level: u32, facts: Facts) -> Variant {
        Variant {
            name: format!("{name}-O{level}"),
            level,
            options: Options {
                target: tools::host(),
                facts,
                ..Options::default()
            },
        }
    }
}

fn main() -> std::process::ExitCode {
    match check() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn check() -> Result<()> {
    let root = std::env::current_dir().map_err(|it| it.to_string())?;
    let root = root.ancestors().find(|it| it.join("snek.toml").exists());
    let root = root.ok_or("no folder above this has a snek.toml")?;
    let words: Vec<String> = std::env::args().skip(1).collect();
    let parts = ["answers", "sanitizers", "mistakes", "targets"];
    let unknown = |it: &&String| {
        !parts.contains(&it.as_str()) && !SUBJECTS.iter().any(|own| own.name == it.as_str())
    };
    if let Some(it) = words.iter().find(unknown) {
        return Err(format!("there is no part and no crate `{it}`"));
    }
    let has = |all: &[&str], name: &str| {
        !words.iter().any(|it| all.contains(&it.as_str())) || words.iter().any(|it| it == name)
    };
    let names = SUBJECTS.each_ref().map(|it| it.name);
    let picked: Vec<&'static Subject> = SUBJECTS.iter().filter(|it| has(&names, it.name)).collect();
    let folder = root.join(".tmp/mir2llvm");
    let replays = prepare(root, &folder, &picked)?;
    let mut jobs: Vec<Job> = Vec::new();
    if has(&parts, "answers") {
        jobs.push(Job {
            name: "small".into(),
            run: Box::new(|folder| small(folder, None).map(|_| String::new())),
        });
        for replay in &replays {
            jobs.extend(answers(replay));
        }
    }
    if has(&parts, "sanitizers") {
        for replay in &replays {
            jobs.extend(sanitizers(replay));
        }
    }
    if has(&parts, "targets") {
        for replay in &replays {
            jobs.extend(targets(replay));
        }
    }
    if has(&parts, "mistakes") {
        jobs.extend(mistakes(&replays));
    }
    run_all(&folder, jobs)
}

/// Writes and builds the packages. Each links to an object without facts, in whose place the variants go.
fn prepare(root: &Path, folder: &Path, picked: &[&'static Subject]) -> Result<Vec<Replay>> {
    let mut replays = Vec::new();
    for &subject in picked {
        let mut own = Crate::read(&root.join("rattle").join(subject.name))?;
        // Rust's modules can't stand in here, and Rattle's own crates give the same answers.
        own.stand_ins.clear();
        let package = folder.join(subject.name);
        let exports = replay::write(&own, subject, root, &package)?;
        let library = package.join("lib");
        std::fs::create_dir_all(&library).map_err(|it| it.to_string())?;
        let options = Options {
            target: tools::host(),
            ..Options::default()
        };
        make(&own, &exports, &options, 0, &library)?;
        replays.push(Replay {
            subject,
            own,
            exports,
            tests: Vec::new(),
        });
    }
    let members: Vec<String> = SUBJECTS.iter().map(|it| format!("{:?}", it.name)).collect();
    let present = members.iter().filter(|it| {
        folder
            .join(it.trim_matches('"'))
            .join("Cargo.toml")
            .exists()
    });
    let present: Vec<&str> = present.map(String::as_str).collect();
    let manifest = format!(
        "[workspace]\nmembers = [{}]\nresolver = \"3\"\n",
        present.join(", ")
    );
    std::fs::write(folder.join("Cargo.toml"), manifest).map_err(|it| it.to_string())?;
    // The same versions as everywhere else.
    std::fs::copy(root.join("Cargo.lock"), folder.join("Cargo.lock"))
        .map_err(|it| it.to_string())?;
    let mut cargo = Command::new("cargo");
    cargo.args([
        "test",
        "--no-run",
        "--offline",
        "--message-format=json-render-diagnostics",
    ]);
    for replay in &replays {
        cargo.args(["-p", replay.subject.name]);
    }
    let messages = tools::run(cargo.current_dir(folder))?;
    for line in messages.lines() {
        let Some((_, rest)) = line.split_once("\"executable\":\"") else {
            continue;
        };
        let path = PathBuf::from(rest.split('"').next().unwrap_or_default());
        let file = path
            .file_name()
            .and_then(|it| it.to_str())
            .unwrap_or_default();
        for replay in &mut replays {
            let is_test = |it: &&str| file.starts_with(&format!("{}_{it}-", replay.subject.name));
            if replay.subject.tests.iter().any(is_test) {
                replay.tests.push(path.clone());
            }
        }
    }
    for replay in &replays {
        if replay.tests.len() != replay.subject.tests.len() {
            return Err(format!(
                "{} has other tests: {:?}",
                replay.subject.name, replay.tests
            ));
        }
    }
    Ok(replays)
}

/// Makes the library of one variant in this folder.
fn make(
    own: &Crate,
    exports: &[String],
    options: &Options,
    level: u32,
    folder: &Path,
) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let module = folder.join("module.ll");
    std::fs::write(&module, own.translate(exports, options)?).map_err(|it| it.to_string())?;
    let object = tools::object(&module, level, options)?;
    let runtime = tools::runtime(folder, options.target, options.is_sanitized)?;
    tools::link(folder, &[object, runtime], options)
}

/// What to do in a folder of its own.
type Run<'t> = dyn Fn(&Path) -> Result<String> + Send + Sync + 't;

struct Job<'t> {
    name: String,
    run: Box<Run<'t>>,
}

/// Runs them all, some at a time, and fails if any does.
fn run_all(folder: &Path, jobs: Vec<Job>) -> Result<()> {
    let count = jobs.len();
    let next = Mutex::new(jobs.into_iter());
    let failed = Mutex::new(Vec::new());
    let lanes = std::thread::available_parallelism().map_or(2, |it| (it.get() / 4).clamp(2, 8));
    std::thread::scope(|scope| {
        for _ in 0..lanes {
            scope.spawn(|| {
                loop {
                    let job = next.lock().map(|mut it| it.next());
                    let Ok(Some(job)) = job else { return };
                    let own = folder.join("variants").join(&job.name);
                    let outcome = (job.run)(&own);
                    match &outcome {
                        Ok(text) => println!("ok    {}{text}", job.name),
                        Err(error) => println!("FAILED {}: {error}", job.name),
                    }
                    if outcome.is_err() {
                        failed.lock().expect("no lane panics").push(job.name);
                    }
                }
            });
        }
    });
    let failed = failed.into_inner().map_err(|it| it.to_string())?;
    println!("{} of {count} passed", count - failed.len());
    match failed.is_empty() {
        true => Ok(()),
        false => Err(format!("failed: {}", failed.join(", "))),
    }
}

/// Makes a variant and runs the crate's tests with it.
fn replay(replay: &Replay, variant: &Variant, folder: &Path) -> Result<()> {
    make(
        &replay.own,
        &replay.exports,
        &variant.options,
        variant.level,
        folder,
    )?;
    for test in &replay.tests {
        let mut command = Command::new(test);
        command.args(["--test-threads", "2"]);
        command.current_dir(&replay.own.folder);
        let search = if cfg!(target_os = "macos") {
            "DYLD_LIBRARY_PATH"
        } else {
            "LD_LIBRARY_PATH"
        };
        command.env(search, folder);
        if variant.options.is_sanitized {
            let runtime = tools::address_sanitizer()?;
            let preload = if cfg!(target_os = "macos") {
                "DYLD_INSERT_LIBRARIES"
            } else {
                "LD_PRELOAD"
            };
            command.env(preload, runtime);
            command.env("ASAN_OPTIONS", "detect_leaks=1");
        }
        tools::run(&mut command)?;
    }
    Ok(())
}

fn job<'t>(it: &'t Replay, variant: Variant) -> Job<'t> {
    Job {
        name: format!("{}-{}", it.subject.name, variant.name),
        run: Box::new(move |folder| replay(it, &variant, folder).map(|_| String::new())),
    }
}

/// Without facts, with each kind alone, and with all.
fn answers(replay: &Replay) -> Vec<Job<'_>> {
    let none = Facts::default();
    let mut jobs = Vec::new();
    for level in [0, 3] {
        for (name, facts) in [
            ("none", none),
            (
                "wraps",
                Facts {
                    wraps: true,
                    ..none
                },
            ),
            (
                "casts",
                Facts {
                    casts: true,
                    ..none
                },
            ),
            (
                "values",
                Facts {
                    values: true,
                    ..none
                },
            ),
            ("all", Facts::ALL),
        ] {
            jobs.push(job(replay, Variant::new(name, level, facts)));
        }
    }
    jobs
}

/// AddressSanitizer looks at each access, and in another variant the program tests each fact in place of telling LLVM.
fn sanitizers(replay: &Replay) -> Vec<Job<'_>> {
    let mut jobs = Vec::new();
    for level in [0, 3] {
        let mut checked = Variant::new("checked", level, Facts::ALL);
        checked.options.is_checked = true;
        jobs.push(job(replay, checked));
    }
    let mut sanitized = Variant::new("asan", 1, Facts::ALL);
    sanitized.options.is_sanitized = true;
    jobs.push(job(replay, sanitized));
    jobs
}

/// Compiles for each target. Only this host's run, above.
fn targets(replay: &Replay) -> Vec<Job<'_>> {
    Target::ALL
        .into_iter()
        .map(|target| Job {
            name: format!("{}-{}", replay.subject.name, kit::name(target)),
            run: Box::new(move |folder| {
                std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
                let options = Options {
                    target,
                    facts: Facts::ALL,
                    ..Options::default()
                };
                let layout = tools::data_layout(target, folder)?;
                if layout != target.data_layout() {
                    return Err(format!("its data layout is {layout}"));
                }
                let module = folder.join("module.ll");
                let text = replay.own.translate(&replay.exports, &options)?;
                std::fs::write(&module, text).map_err(|it| it.to_string())?;
                tools::object(&module, 3, &options)?;
                tools::runtime(folder, target, false)?;
                Ok(" (only compiled)".into())
            }),
        })
        .collect()
}

/// Runs what `small.c` has to say about `small.mir`.
fn small(folder: &Path, mistake: Option<Mistake>) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = Options {
        target: tools::host(),
        facts: Facts::ALL,
        mistake,
        ..Options::default()
    };
    let exports = ["small::exclusive".to_string()];
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    let module = folder.join("module.ll");
    let text = mir2llvm::translate(include_str!("small.mir"), &request, &options)?;
    std::fs::write(&module, text).map_err(|it| it.to_string())?;
    let (source, program) = (folder.join("small.c"), folder.join("small"));
    std::fs::write(&source, include_str!("small.c")).map_err(|it| it.to_string())?;
    let mut clang = tools::clang(options.target);
    clang.arg(&source).arg(tools::object(&module, 3, &options)?);
    clang.arg(tools::runtime(folder, options.target, false)?);
    tools::run(clang.arg("-o").arg(&program))?;
    tools::run(&mut Command::new(&program)).map(|_| ())
}

/// Each mistake, in the crate where a test should see it.
fn mistakes(replays: &[Replay]) -> Vec<Job<'_>> {
    let all = [
        (Mistake::LessOrEqual, "spike", "values"),
        (Mistake::FieldOffset, "varint", "values"),
        (Mistake::LaneOrder, "h264_transform", "values"),
        (Mistake::SignedWrap, "boundary", "values"),
        (Mistake::ExactDivision, "boundary", "values"),
        (Mistake::ShortRange, "moq_wire", "values"),
        (Mistake::Bounds, "spike", "values"),
        (Mistake::Leak, "boundary", "asan"),
    ];
    let mut jobs = vec![Job {
        name: "small-NoAlias".into(),
        run: Box::new(|folder| match small(folder, Some(Mistake::NoAlias)) {
            Err(error) if error.contains("exit status: 2") => Ok(" (seen)".into()),
            outcome => Err(format!("no test sees it: {outcome:?}")),
        }),
    }];
    for (mistake, name, way) in all {
        let Some(it) = replays.iter().find(|it| it.subject.name == name) else {
            continue;
        };
        let mut variant = Variant::new("mistake", 3, Facts::ALL);
        variant.options.mistake = Some(mistake);
        variant.options.is_sanitized = way == "asan";
        jobs.push(Job {
            name: format!("{name}-{mistake:?}"),
            run: Box::new(move |folder| match replay(it, &variant, folder) {
                Err(error)
                    if error.contains("test result: FAILED")
                        || error.contains("signal")
                        || error.contains("Sanitizer") =>
                {
                    Ok(" (seen)".into())
                }
                Err(error) => Err(format!("it failed for another reason: {error}")),
                Ok(()) => Err("no test sees it".into()),
            }),
        });
    }
    jobs
}
