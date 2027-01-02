//! Compares our objects with the answers of Rattle's interpreter, which `just mir` wrote, by the tests of `generated/`.
//!
//! `just ci` runs the part `gate`, and `just llvm` all of them, in a shell with the pinned LLVM. Other arguments pick parts and
//! crates: `answers`, `sanitizers` and `targets`, and `spike` or any other. `c` is the part of the gate where C calls us and we call
//! C, and `shims` the one where we call Rust. By themselves they take seconds.

#![allow(clippy::disallowed_methods, reason = "tests pick their own programs")]

#[allow(dead_code, reason = "`emit.rs` uses the rest")]
mod kit;

#[path = "hosted/check.rs"]
mod hosted;

use kit::platforms::{self, Programs};
use kit::replay::{self, SUBJECTS, Subject};
use kit::tools::Runtimes;
use kit::{Crate, Foreign, caller, cases, lines, packaged, shims, tools};
use mir2llvm::library::{self, Built, Library};
use mir2llvm::node::Host;
use mir2llvm::python::{Abi, Entry};
use mir2llvm::{
    Arm64Cpu, Arm64Feature, Binding, Facts, Feature, Lto, Machine, Module, NativeOptions,
    NativeTarget, Processor, Request, X64Cpu, X64Feature, units,
};
use rattle_ir::interface::Interface;
use rattle_ir::pkg::Package;
use rattle_ir::proof;
use rattle_lower::lines::{Lines, Parameter, Written};
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

/// A crate whose tests are built, and wait for an object of ours.
struct Replay {
    subject: &'static Subject,
    own: Crate,
    exports: Vec<String>,
    /// Their programs, each after its place in the subject's.
    tests: Vec<(usize, PathBuf)>,
    runtimes: Arc<Runtimes>,
}

/// One way to make an object.
#[derive(Clone)]
struct Variant {
    name: String,
    level: u32,
    options: NativeOptions,
    /// As this many modules, or as one that has everything.
    units: Option<NonZeroUsize>,
}

impl Variant {
    fn new(name: &str, level: u32, facts: Facts) -> Variant {
        Variant {
            name: format!("{name}-O{level}"),
            level,
            options: NativeOptions {
                facts,
                ..NativeOptions::new(tools::host())
            },
            units: None,
        }
    }

    /// The same as this many modules.
    fn split(self, count: usize) -> Variant {
        Variant {
            name: format!("units{count}-{}", self.name),
            units: NonZeroUsize::new(count),
            ..self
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
    if let Some(("platforms", wanted)) = words.split_first().map(|it| (it.0.as_str(), it.1)) {
        return run_platforms(root, wanted);
    }
    if words == ["bits"] {
        return bits(&root.join(".tmp/mir2llvm/bits")).map(|_| ());
    }
    let parts = [
        "gate",
        "hosted",
        "c",
        "lines",
        "shims",
        "answers",
        "sanitizers",
        "targets",
    ];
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
    let mut picked: Vec<&'static Subject> =
        SUBJECTS.iter().filter(|it| has(&names, it.name)).collect();
    if ["c", "lines", "shims", "hosted"]
        .iter()
        .any(|it| words == [*it])
    {
        // It has none of them.
        picked.clear();
    }
    let folder = root.join(".tmp/mir2llvm");
    let runtimes = Arc::new(Runtimes::new(folder.join("runtime")));
    let rust = shims::Rust::new(root, folder.join("shims"));
    let replays = prepare(root, &folder, &picked, &runtimes)?;
    let mut jobs: Vec<Job> = Vec::new();
    if has(&parts, "c") || has(&parts, "gate") {
        jobs.extend(foreign(root, &runtimes));
        jobs.extend(ships(root));
    }
    if ["lines", "c", "gate"].iter().any(|it| has(&parts, it)) {
        jobs.extend(traces(root));
    }
    if matches!(
        tools::host(),
        NativeTarget::LinuxX64 | NativeTarget::LinuxArm64 | NativeTarget::MacArm64
    ) && (has(&parts, "gate") || has(&parts, "hosted"))
    {
        jobs.push(Job {
            name: "hosted".into(),
            run: Box::new(hosted::check),
        });
        for level in [0, 1, 3] {
            jobs.push(Job {
                name: format!("stops-hosted-O{level}"),
                run: Box::new(move |folder| hosted::stops(folder, level)),
            });
        }
        for level in [0, 3] {
            jobs.push(Job {
                name: format!("global-allocator-hosted-O{level}"),
                run: Box::new(move |folder| hosted::global_allocator(folder, level)),
            });
        }
    }
    if has(&parts, "shims") || has(&parts, "gate") {
        jobs.extend(rust_jobs(&rust, &runtimes));
    }
    if has(&parts, "gate") {
        jobs.extend(gate(&replays, &runtimes));
    }
    for (part, of) in [
        ("answers", answers as fn(&Replay) -> Vec<Job>),
        ("sanitizers", sanitizers),
        ("targets", targets),
    ] {
        if has(&parts, part) {
            jobs.extend(replays.iter().flat_map(of));
        }
    }
    // The gate has some of the others.
    let mut seen = BTreeSet::new();
    jobs.retain(|it| seen.insert(it.name.clone()));
    // The last crates are the largest. What takes longest starts first, so that no lane waits for it at the end.
    jobs.reverse();
    run_all(&folder, jobs)?;
    // Platform builds and failed runs keep their artifacts for inspection.
    let variants = folder.join("variants");
    if std::env::var("KEEP").as_deref() != Ok("1") && variants.is_dir() {
        std::fs::remove_dir_all(&variants).map_err(|it| format!("{}: {it}", variants.display()))?;
    }
    Ok(())
}

/// Makes the programs for the systems with these names, such as `windows-x64@HOST:/d/src` for one that another host runs in a folder
/// below that one. Without a name it takes all, and runs those that this host can.
fn run_platforms(root: &Path, wanted: &[String]) -> Result<()> {
    let mut all = Vec::new();
    for it in wanted {
        let (name, host) = match it.split_once('@') {
            Some((name, host)) => (name, Some(host)),
            None => (it.as_str(), None),
        };
        all.push((NativeTarget::named(name)?, host));
    }
    if all.is_empty() {
        all = NativeTarget::ALL.map(|it| (it, None)).into();
    }
    let folder = root.join(".tmp/mir2llvm/platforms");
    let jobs = all.into_iter().map(|(target, host)| Job {
        name: target.name().into(),
        run: Box::new(move |folder| {
            let programs = Programs::build(root, folder, target)?;
            match programs.place(host)? {
                Some(place) => Ok(format!(" ({})", programs.run(root, &place)?)),
                None => Ok(" (only compiled)".into()),
            }
        }),
    });
    run_all(&folder, jobs.collect())
}

/// Writes and builds the packages. Each links to a library whose functions do nothing, in whose place the variants go.
fn prepare(
    root: &Path,
    folder: &Path,
    picked: &[&'static Subject],
    runtimes: &Arc<Runtimes>,
) -> Result<Vec<Replay>> {
    let mut replays = Vec::new();
    if picked.is_empty() {
        return Ok(replays);
    }
    // They take seconds to read and translate, and none needs another.
    let packages = std::thread::scope(|scope| {
        let all = picked.iter().map(|&subject| {
            scope.spawn(move || -> Result<Replay> {
                let mut own = Crate::read(&root.join("rattle").join(subject.name))?;
                // Rust's modules can't stand in here, and Rattle's own crates give the same answers.
                own.stand_ins.clear();
                let package = folder.join(subject.name);
                let exports = replay::write(&own, subject, root, &package)?;
                let library = package.join("lib");
                std::fs::create_dir_all(&library).map_err(|it| it.to_string())?;
                stub(&exports, &library)?;
                Ok(Replay {
                    subject,
                    own,
                    exports,
                    tests: Vec::new(),
                    runtimes: Arc::clone(runtimes),
                })
            })
        });
        let all: Vec<_> = all.collect();
        let joined = all.into_iter().map(|it| it.join());
        joined.collect::<std::thread::Result<Vec<_>>>()
    });
    for it in packages.map_err(|_| "a thread that writes a package panicked")? {
        replays.push(it?);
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
        "[workspace]\nmembers = [{}]\nresolver = \"3\"\n\n[profile.dev]\ndebug = false\n",
        present.join(", ")
    );
    std::fs::write(folder.join("Cargo.toml"), manifest).map_err(|it| it.to_string())?;
    // The same versions as everywhere else.
    std::fs::copy(root.join("Cargo.lock"), folder.join("Cargo.lock"))
        .map_err(|it| it.to_string())?;
    // Nothing else has to have built these packages here, and only the locked versions may come. It needs no network once they have.
    let mut fetch = Command::new("cargo");
    fetch
        .args(["fetch", "--locked", "--target", "host-tuple"])
        .current_dir(root);
    tools::run_within(&mut fetch, Duration::from_secs(1200))?;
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
    let messages = tools::run_within(cargo.current_dir(folder), Duration::from_secs(1200))?;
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
            let name = replay.subject.name;
            let mut tests = replay.subject.tests.iter();
            if let Some(at) = tests.position(|it| file.starts_with(&format!("{name}_{it}-"))) {
                replay.tests.push((at, path.clone()));
            }
        }
    }
    for replay in &mut replays {
        // Cargo builds them in any order.
        replay.tests.sort();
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

/// Makes a library that has the names of the exports, and none of their code.
fn stub(exports: &[String], folder: &Path) -> Result<()> {
    let source = folder.join("stub.c");
    let text = exports.iter().map(|it| mir2llvm::symbol(it));
    let text: String = text.map(|it| format!("void {it}(void) {{}}\n")).collect();
    std::fs::write(&source, text).map_err(|it| it.to_string())?;
    let options = NativeOptions::new(tools::host());
    tools::link(folder, &[source], &options)
}

/// Makes the library of one variant in this folder.
fn make(replay: &Replay, variant: &Variant, folder: &Path) -> Result<()> {
    let options = &variant.options;
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let mut objects = match variant.units {
        None => {
            let text = replay.own.translate(&replay.exports, options)?;
            let module = tools::save(folder.join("module.ll"), &text)?;
            vec![tools::object(&module, variant.level, options)?]
        }
        Some(count) => {
            let modules = replay.own.units(&replay.exports, options, count)?;
            let jobs = shims::LANES;
            units::objects(&modules, folder, variant.level, options, jobs, tools::LIMIT)?
        }
    };
    objects.push(
        replay
            .runtimes
            .get(options.target(), options.is_sanitized)?,
    );
    tools::link(folder, &objects, options)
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
    let default = std::thread::available_parallelism().map_or(2, |it| (it.get() / 2).clamp(2, 24));
    let lanes = test_workers(default).min(count.max(1));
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

fn test_workers(default: usize) -> usize {
    let value = |name: &str| {
        std::env::var(name)
            .ok()
            .and_then(|it| it.parse::<usize>().ok())
            .filter(|it| *it > 0)
    };
    if let Some(jobs) = value("SNEK_JOBS") {
        return jobs;
    }
    ["QUEST_WORKERS", "CARGO_BUILD_JOBS"]
        .into_iter()
        .filter_map(value)
        .fold(default, usize::min)
        .max(1)
}

/// Makes a variant and runs the crate's tests with it.
fn replay(replay: &Replay, variant: &Variant, folder: &Path) -> Result<()> {
    make(replay, variant, folder)?;
    for (_, test) in &replay.tests {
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
            sanitize(&mut command)?;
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

/// What `just ci` runs. Each crate is run without optimizations, where the program tests each fact and AddressSanitizer looks at
/// each access and for leaks, and most also at `-O3`, where LLVM is told the facts.
fn gate<'t>(replays: &'t [Replay], runtimes: &'t Runtimes) -> Vec<Job<'t>> {
    let mut jobs = vec![Job {
        name: "small".into(),
        run: Box::new(|folder| {
            small(folder, false, runtimes)?;
            small(&folder.join("debug"), true, runtimes).map(|_| String::new())
        }),
    }];
    jobs.push(Job {
        name: "bits".into(),
        run: Box::new(bits),
    });
    jobs.push(Job {
        name: "helpers".into(),
        run: Box::new(helpers),
    });
    jobs.push(Job {
        name: "shifts".into(),
        run: Box::new(shifts),
    });
    for variant in [
        tested(),
        Variant::new("all", 2, Facts::ALL),
        Variant::new("all", 3, Facts::ALL),
    ] {
        jobs.push(Job {
            name: format!("stops-{}", variant.name),
            run: Box::new(move |folder| stops(folder, &variant, runtimes)),
        });
    }
    for level in [0, 1, 3] {
        jobs.push(Job {
            name: format!("stops-library-O{level}"),
            run: Box::new(move |folder| linked_stops(folder, level)),
        });
    }
    for level in [0, 3] {
        jobs.push(Job {
            name: format!("pointers-O{level}"),
            run: Box::new(move |folder| pointers(folder, level, runtimes).map(|_| String::new())),
        });
    }
    jobs.push(Job {
        name: "processors".into(),
        run: Box::new(processors),
    });
    jobs.push(Job {
        name: "wide".into(),
        run: Box::new(wide),
    });
    jobs.push(Job {
        name: "thinlto".into(),
        run: Box::new(thinlto),
    });
    for it in replays {
        jobs.push(job(it, tested()));
        if it.subject.is_optimized {
            jobs.push(job(it, Variant::new("all", 3, Facts::ALL)));
        }
        // The largest one of these, whose functions use most of each other.
        if it.subject.name == "moq_wire" {
            for variant in [tested(), Variant::new("all", 3, Facts::ALL)] {
                jobs.push(job(it, variant.split(64)));
            }
        }
        // What differs is the data layout and the runtime, which are the same for each crate.
        if it.subject.name == "spike" {
            jobs.extend(targets(it));
        }
    }
    jobs
}

/// What C and we have to say to each other: random functions on every target, and a library that a C program calls.
fn foreign<'t>(root: &'t Path, runtimes: &'t Runtimes) -> Vec<Job<'t>> {
    let all = || Variant::new("all", 3, Facts::ALL);
    let mut jobs = vec![Job {
        name: "crossings".into(),
        run: Box::new(|folder| crossings(folder, runtimes)),
    }];
    // The second has what async functions need.
    for own in ["slab_node", "tasks_node"] {
        for target in NativeTarget::ALL {
            jobs.push(Job {
                name: format!("node-abi-{own}-{}", target.name()),
                run: Box::new(move |folder| node_abi(root, folder, own, target)),
            });
        }
    }
    for variant in [tested(), all()] {
        jobs.push(Job {
            name: format!("c_abi-{}", variant.name),
            run: Box::new(move |folder| linked(root, folder, &variant, |_| ())),
        });
    }
    for variant in [tested(), all()] {
        jobs.push(Job {
            name: format!("ffi_cases-{}", variant.name),
            run: Box::new(move |folder| used(root, folder, &variant)),
        });
    }
    // Nothing of ours can know that C has no such function, but the linker does.
    jobs.push(seen(
        "c_abi-no-such-import",
        "c_abi_second",
        move |folder| {
            linked(root, folder, &all(), |it| {
                let imports = &mut it.binding.imports;
                imports.insert("c_abi_raw::first".into(), "c_abi_second".into());
            })
        },
    ));
    for variant in [tested(), all()] {
        jobs.push(Job {
            name: format!("cpython-{}", variant.name),
            run: Box::new(move |folder| python(root, folder, &variant, |_| ())),
        });
    }
    jobs.push(Job {
        name: "cpython-safe".into(),
        run: Box::new(move |_| {
            // With it, the crate could forge what the types of `cpython_raw` stand for.
            let source = root.join("rattle/cpython_bytes/src/lib.rt");
            let text = std::fs::read_to_string(&source).map_err(|it| it.to_string())?;
            match text.contains("unsafe") {
                true => Err("`cpython_bytes` has `unsafe`".into()),
                false => Ok(String::new()),
            }
        }),
    });
    // `boundary_py` calls every import of an extension that `snek ffi` writes.
    for program in ["cpython_models", "boundary_py"] {
        jobs.push(Job {
            name: format!("cpython-header-{program}"),
            run: Box::new(move |folder| header(root, program, folder, |_| ())),
        });
    }
    for variant in [tested(), all()] {
        jobs.push(Job {
            name: format!("cpython_cases-{}", variant.name),
            run: Box::new(move |folder| {
                let own = root.join("rattle/cpython_cases");
                let program = "cpython_cases.py";
                loaded(
                    root,
                    &own,
                    "cpython_cases",
                    program,
                    &[],
                    folder,
                    &variant,
                    |_| (),
                )
            }),
        });
    }
    // `mir2llvm` declares some of CPython's functions by itself.
    for abi in [Abi::Abi3, Abi::Abi3t] {
        let name = format!("{abi:?}").to_lowercase();
        jobs.push(Job {
            name: format!("cpython-tables-header-{name}"),
            run: Box::new(move |folder| tables_header(root, folder, abi)),
        });
        for target in NativeTarget::ALL {
            jobs.push(Job {
                name: format!("cpython-{name}-{}", target.name()),
                run: Box::new(move |folder| extension(root, folder, target, abi)),
            });
        }
    }
    jobs.push(seen(
        "cpython-another",
        "CPython's PyErr_Occurred is `-> ptr`, and not `-> void`",
        move |folder| {
            header(root, "cpython_models", folder, |it| {
                let imports = &mut it.binding.imports;
                imports.insert("cpython_raw::PyErr_Clear".into(), "PyErr_Occurred".into());
            })
        },
    ));
    jobs.push(seen("cpython-unlisted", "PyBytes_Size", move |folder| {
        python(root, folder, &all(), |it| {
            it.host.remove("PyBytes_Size");
        })
    }));
    jobs.push(seen(
        "cpython-uncalled",
        "`host` has PyBytes_AsString, which no import is",
        move |folder| {
            python(root, folder, &all(), |it| {
                it.host.insert("PyBytes_AsString".into());
            })
        },
    ));
    jobs
}

/// The runtime on this host, and what each target's system and packagers ask of a library. `platforms` runs more, and elsewhere.
fn ships(root: &Path) -> Vec<Job<'_>> {
    let mut jobs = vec![Job {
        name: "runtime".into(),
        run: Box::new(move |folder| {
            let programs = Programs::of_library(root, folder, tools::host())?;
            let place = programs.place(None)?.ok_or("this host runs nothing")?;
            Ok(format!(" ({})", programs.run(root, &place)?))
        }),
    }];
    let package = move |folder: &Path, target: NativeTarget| {
        // Without optimizations, it still calls the runtime.
        let mut options = tested().options;
        (options.machine, options.is_sanitized) = (target.into(), false);
        let (built, exports) = platforms::shipped(root, "ours", folder, 0, &options)?;
        packaged::check(target, &built, &exports).map(|_| String::new())
    };
    jobs.extend(NativeTarget::ALL.map(|target| Job {
        name: format!("package-{}", target.name()),
        run: Box::new(move |folder| package(folder, target)),
    }));
    jobs.push(seen(
        "package-sanitized",
        "only a library for this host",
        move |folder| {
            let mut options = tested().options;
            let is_other = |it: &NativeTarget| *it != options.target();
            let other = NativeTarget::ALL.into_iter().find(is_other);
            options.machine = other.ok_or("one target")?.into();
            platforms::shipped(root, "ours", folder, 0, &options).map(|_| String::new())
        },
    ));
    jobs
}

/// A program that calls Rust, as one module and as several, which all have to say the same.
fn rust_jobs<'t>(rust: &'t shims::Rust, runtimes: &'t Runtimes) -> Vec<Job<'t>> {
    let mut lines = tested();
    (lines.name, lines.options.has_debug) = ("debug-O0".into(), true);
    let mut jobs = vec![Job {
        name: "shims-signatures".into(),
        run: Box::new(|_| shims::signatures(rust)),
    }];
    for variant in [tested(), lines, Variant::new("all", 3, Facts::ALL)] {
        let split = [1, 4, 64].map(|it| variant.clone().split(it));
        for it in split.into_iter().chain([variant]) {
            jobs.push(Job {
                name: format!("shims-{}", it.name),
                run: Box::new(move |folder| {
                    shims::check(rust, folder, it.level, &it.options, it.units, runtimes)
                }),
            });
        }
    }
    jobs
}

/// Debug information on each target.
fn traces(root: &Path) -> Vec<Job<'_>> {
    let mut jobs = Vec::new();
    for target in NativeTarget::ALL {
        let name = format!("lines-{}", target.name());
        jobs.push(Job {
            name,
            run: Box::new(move |folder| lines::check(root, folder, target)),
        });
    }
    jobs
}

/// A job that has to fail like this.
fn seen<'t>(
    name: &str,
    message: &'static str,
    run: impl Fn(&Path) -> Result<String> + Send + Sync + 't,
) -> Job<'t> {
    Job {
        name: name.into(),
        run: Box::new(move |folder| match run(folder) {
            Err(error) if error.contains(message) => Ok(" (seen)".into()),
            Err(error) => Err(format!("it failed for another reason: {error}")),
            Ok(_) => Err("no test sees it".into()),
        }),
    }
}

/// The library of `c_abi`, shared and static, and a C program that makes the recorded calls again. That is what `just c` makes.
fn linked(
    root: &Path,
    folder: &Path,
    variant: &Variant,
    changes: impl Fn(&mut Foreign),
) -> Result<String> {
    let own = root.join("rattle/c_abi_models");
    let (built, interface, foreign) = library(&own, "c_abi", folder, variant, changes)?;
    let options = &variant.options;
    let calls = proof::read(&own.join("mir/calls.txt"))?;
    let (text, count) = caller::program(&interface, &foreign.binding, &calls)?;
    let source = folder.join("calls.c");
    std::fs::write(&source, text).map_err(|it| it.to_string())?;
    for (kind, program) in programs(&source, &built, folder, options)? {
        tools::run(&mut Command::new(&program)).map_err(|it| format!("{kind}: {it}"))?;
    }
    Ok(format!(" ({count} calls)"))
}

/// This C program with the shared library and with the static one.
fn programs(
    source: &Path,
    built: &Built,
    folder: &Path,
    options: &NativeOptions,
) -> Result<[(&'static str, PathBuf); 2]> {
    let all = [
        ("shared", folder.join("shared")),
        ("static", folder.join("static")),
    ];
    for ((_, program), library) in all.iter().zip([&built.shared, &built.archive]) {
        let mut clang = tools::clang(options.target())?;
        clang.args(["-std=c23", "-O1", "-Wall", "-Wextra", "-Werror"]);
        clang.arg(source).arg(library).arg("-lm");
        clang.arg(format!("-Wl,-rpath,{}", folder.display()));
        if options.is_sanitized {
            let sanitizer = PathBuf::from(mir2llvm::tools::address_sanitizer()?);
            let sanitizer = sanitizer.parent().ok_or("it is in no folder")?;
            clang.args(["-fsanitize=address", "-shared-libasan"]);
            clang.arg(format!("-Wl,-rpath,{}", sanitizer.display()));
        }
        tools::run(clang.arg("-o").arg(program))?;
    }
    Ok(all)
}

/// A C program uses `ffi_runtime` through the library of `ffi_cases`.
fn used(root: &Path, folder: &Path, variant: &Variant) -> Result<String> {
    let own = root.join("rattle/ffi_cases");
    let (built, _, _) = library(&own, "ffi_cases", folder, variant, |_| ())?;
    for (kind, program) in programs(&own.join("test.c"), &built, folder, &variant.options)? {
        let mut program = Command::new(&program);
        program.env("ASAN_OPTIONS", "detect_leaks=1");
        tools::run(&mut program).map_err(|it| format!("{kind}: {it}"))?;
    }
    Ok(String::new())
}

/// Makes the library of a crate with a `[c]`, as it is after these changes. If it has tables for CPython, those are of the ABI with a
/// GIL.
fn library(
    own: &Path,
    name: &str,
    folder: &Path,
    variant: &Variant,
    changes: impl Fn(&mut Foreign),
) -> Result<(Built, Interface, Foreign)> {
    let options = &variant.options;
    let (mut module, package, foreign) = bound(own, options, changes)?;
    let tables = foreign.python.as_ref().map(|tables| {
        mir2llvm::python::add(
            tables,
            &mut module,
            options.target(),
            &foreign.binding,
            &package,
            &foreign.host,
            Abi::Abi3,
        )
    });
    let mut library = Library {
        name,
        root: root_of(own),
        modules: vec![module],
        sources: foreign.sources.clone(),
        drivers: Default::default(),
        exports: foreign.binding.exports.values().cloned().collect(),
        host: foreign.host.clone(),
        may_take: BTreeSet::new(),
        dlls: BTreeMap::new(),
        level: variant.level,
        limit: tools::LIMIT,
    };
    if let Some(entry) = tables {
        // Whether each is called is what `header` checks.
        library.host.clear();
        library.extend(entry?).map_err(|it| it.to_string())?;
    }
    let built = library.build(options, folder)?;
    Ok((built, package.interface, foreign))
}

/// The checkout that a crate's folder in rattle/ is in.
fn root_of(own: &Path) -> &Path {
    own.ancestors().nth(2).unwrap_or(own)
}

/// The module of a crate with a `[c]`, as it is after these changes.
fn bound(
    own: &Path,
    options: &NativeOptions,
    changes: impl Fn(&mut Foreign),
) -> Result<(Module, Package, Foreign)> {
    let mut foreign = kit::foreign(own)?;
    let Package { program, interface } = proof::package(own)?;
    library::check_axioms(own, &foreign.binding, &interface)?;
    changes(&mut foreign);
    let binding = kit::checked(&foreign.binding, &program, &interface)?;
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    let module = mir2llvm::translate(kit::proven(&program), &request, options)?;
    Ok((module, Package { program, interface }, foreign))
}

/// CPython loads the library of `cpython_bytes` and makes the recorded calls again. What that calls is CPython's own.
fn python(
    root: &Path,
    folder: &Path,
    variant: &Variant,
    changes: impl Fn(&mut Foreign),
) -> Result<String> {
    let own = root.join("rattle/cpython_models");
    let calls = own.join("mir/calls.txt");
    loaded(
        root,
        &own,
        "cpython_bytes",
        "cpython.py",
        &[&calls],
        folder,
        variant,
        |it| {
            cpython_model_test_exports(it);
            changes(it);
        },
    )
}

/// CPython runs this program of ours with the library of a crate.
#[allow(clippy::too_many_arguments)]
fn loaded(
    root: &Path,
    own: &Path,
    name: &str,
    program: &str,
    arguments: &[&Path],
    folder: &Path,
    variant: &Variant,
    changes: impl Fn(&mut Foreign),
) -> Result<String> {
    let (built, _, _) = library(own, name, folder, variant, changes)?;
    let mut python = Command::new("python3");
    python
        .arg("-I")
        .arg(root.join("mir2llvm/tests").join(program));
    python.arg(&built.shared).args(arguments);
    if variant.options.is_sanitized {
        sanitize(&mut python)?;
        // Or the sanitizer sees only the blocks that hold many of CPython's.
        python.env("PYTHONMALLOC", "malloc");
    }
    let said = tools::run(&mut python)?;
    Ok(format!(" ({})", said.trim()))
}

/// Compares how we call each of CPython's functions with what `clang` makes of the declarations in CPython's own header.
fn header(
    root: &Path,
    program: &str,
    folder: &Path,
    changes: impl Fn(&mut Foreign),
) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = tested().options;
    let own = root.join("rattle").join(program);
    let (module, _, foreign) = bound(&own, &options, |it| {
        if program == "cpython_models" {
            cpython_model_test_exports(it);
        }
        changes(it);
    })?;
    let names: BTreeSet<&str> = foreign
        .binding
        .imports
        .values()
        .map(String::as_str)
        // `mir2llvm` writes these itself.
        .filter(|it| !it.starts_with("mir2llvm_py_"))
        .collect();
    let theirs = declared(&names.iter().map(|it| it.to_string()).collect(), folder)?;
    let ours = cases::signatures(&module.text, |it| names.contains(it));
    let mut uncalled = Vec::new();
    for it in &names {
        let Some(header) = theirs.get(*it) else {
            return Err(format!("CPython's header has no {it}"));
        };
        let Some(own) = ours.get(*it) else {
            uncalled.push(*it);
            continue;
        };
        if !cases::are_same(options.target(), own, header) {
            let (own, header) = (own.join(", "), header.join(", "));
            return Err(format!("CPython's {it} is `{header}`, and not `{own}`"));
        }
    }
    // What nothing calls has a contract for nothing.
    match uncalled.is_empty() {
        true => Ok(format!(" ({} functions)", names.len())),
        false => Err(format!("{program} never calls {}", uncalled.join(", "))),
    }
}

/// The replay and header tests call these model helpers directly. They stay out of the manifest so
/// `snek c --python` rejects exports that its Python tables do not consume.
fn cpython_model_test_exports(it: &mut Foreign) {
    it.binding.exports.insert(
        "cpython_bytes::is_kept".into(),
        "cpython_bytes_is_kept".into(),
    );
    it.binding.exports.insert(
        "cpython_bytes::length_or".into(),
        "cpython_bytes_length_or".into(),
    );
}

/// How `clang` calls each of these functions of CPython's on this host, by CPython's own header.
fn declared(names: &BTreeSet<String>, folder: &Path) -> Result<BTreeMap<String, Vec<String>>> {
    let print = "import sysconfig; print(sysconfig.get_path('include'))";
    let include = tools::run(Command::new("python3").args(["-I", "-c", print]))?;
    let mut text = "#define Py_LIMITED_API 0x030b0000\n#include <Python.h>\n".to_string();
    for it in names {
        text += &format!("void *address_of_{it}(void) {{ return (void *){it}; }}\n");
    }
    let source = folder.join("header.c");
    std::fs::write(&source, text).map_err(|it| it.to_string())?;
    let mut clang = tools::clang(tools::host())?;
    clang.args(["-S", "-emit-llvm", "-O0", "-o", "-", "-isystem"]);
    clang.arg(include.trim()).arg(&source);
    let text = tools::run(&mut clang)?;
    Ok(cases::signatures(&text, |it| names.contains(it)))
}

/// The module of `boundary_py`, which calls every import of an extension, as it is before and after its tables.
fn tables(root: &Path, options: &NativeOptions, abi: Abi) -> Result<(String, Module, Entry)> {
    let own = root.join("rattle/boundary_py");
    let (mut module, package, foreign) = bound(&own, options, |_| ())?;
    let before = module.text.clone();
    let tables = foreign.python.as_ref().ok_or("no tables")?;
    let (target, binding) = (options.target(), &foreign.binding);
    let entry = mir2llvm::python::add(
        tables,
        &mut module,
        target,
        binding,
        &package,
        &foreign.host,
        abi,
    )?;
    Ok((before, module, entry))
}

/// Compares what `mir2llvm` declares of CPython's functions by itself with CPython's own header.
fn tables_header(root: &Path, folder: &Path, abi: Abi) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = tested().options;
    let (_, module, entry) = tables(root, &options, abi)?;
    // The header of the CPython here has the rest of what an extension without a GIL calls.
    let mut names = entry.functions;
    if abi == Abi::Abi3t {
        names.retain(|it| it != "PyObject_GetTypeData" && it != "Py_TYPE");
    }
    let theirs = declared(&names, folder)?;
    let ours = cases::signatures(&module.text, |it| names.contains(it));
    for it in &names {
        let own = ours.get(it).ok_or(format!("nothing declares {it}"))?;
        let header = theirs.get(it).ok_or(format!("no header has {it}"))?;
        if !cases::are_same(options.target(), own, header) {
            return Err(format!("CPython's {it} is {header:?}, and not {own:?}"));
        }
    }
    Ok(format!(" ({} functions)", names.len()))
}

/// Makes the extension for a target, and compares each call of what `mir2llvm` defines itself with the definition: LLVM lets the two
/// differ, and the program then does anything.
fn extension(root: &Path, folder: &Path, target: NativeTarget, abi: Abi) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = NativeOptions {
        facts: Facts::ALL,
        ..NativeOptions::new(target)
    };
    let (before, module, entry) = tables(root, &options, abi)?;
    let text = tools::save(folder.join("module.ll"), &module.text)?;
    tools::run(&mut mir2llvm::tools::passes(
        "verify",
        &text,
        &folder.join("module.bc"),
    ))?;

    let mut defined = BTreeMap::new();
    for line in module.text.lines().filter(|it| it.starts_with("define ")) {
        if let Some((name, signature)) = own_signature(line, "mir2llvm_py_") {
            defined.insert(name, signature);
        }
    }
    let mut called = BTreeSet::new();
    for line in before.lines().chain(module.text.lines()) {
        if line.starts_with("define ") {
            continue;
        }
        let Some((name, signature)) = own_signature(line, "mir2llvm_py_") else {
            continue;
        };
        let own = defined
            .get(&name)
            .ok_or(format!("nothing defines {name}"))?;
        if *own != signature {
            return Err(format!("{name} is {own:?}, and `{line}` has {signature:?}"));
        }
        called.insert(name);
    }
    // So that the test isn't empty: each shape of a result has a call.
    for it in [
        "text",
        "items_u8",
        "is",
        "is_float",
        "is_bytes",
        "type_flags",
    ] {
        if !called.contains(&format!("mir2llvm_py_{it}")) {
            return Err(format!("nothing calls mir2llvm_py_{it}"));
        }
    }
    // No crate has a buffer of each number, whose functions differ in nothing that C sees.
    let mut items = defined.iter().filter(|it| it.0.contains("_items_"));
    let one = &defined["mir2llvm_py_items_u8"];
    if items.clone().count() != 12 || !items.all(|it| it.1 == one) {
        return Err(format!("the functions of a buffer differ: {defined:?}"));
    }

    // `clang` knows how long a `long` is, and nothing here needs CPython's header of another system.
    let source = "unsigned long PyType_GetFlags(void *);\nvoid *f(void) { return (void *)PyType_GetFlags; }\n";
    let source = tools::save(folder.join("long.c"), source)?;
    let mut clang = tools::clang(target)?;
    let theirs = tools::run(clang.args(["-S", "-emit-llvm", "-o", "-"]).arg(source))?;
    let is_flags = |it: &str| it == "PyType_GetFlags";
    let (ours, theirs) = (
        cases::signatures(&module.text, is_flags),
        cases::signatures(&theirs, is_flags),
    );
    let long = if target.is_windows() { "i32" } else { "i64" };
    let call = format!("%flags = call {long} @PyType_GetFlags(ptr %class)");
    let is_wide = module.text.contains("zext i32 %flags to i64");
    // `are_same` allows any number of one register for some, and this is about how much of it counts.
    if ours != theirs || !module.text.contains(&call) || is_wide != target.is_windows() {
        return Err(format!("PyType_GetFlags is {ours:?}, and not {theirs:?}"));
    }

    let mut library = Library {
        name: "extension",
        root,
        modules: vec![module],
        sources: Vec::new(),
        drivers: Default::default(),
        exports: BTreeSet::new(),
        host: BTreeSet::new(),
        may_take: BTreeSet::new(),
        dlls: BTreeMap::new(),
        level: 1,
        limit: tools::LIMIT,
    };
    library.extend(entry).map_err(|it| it.to_string())?;
    let built = library.build(&options, folder)?;
    if target.is_windows() {
        let mut read = Command::new("llvm-readobj");
        let shown = tools::run(read.arg("--coff-imports").arg(&built.shared))?;
        let dll = format!("Name: {}\n", abi.dll());
        let own = shown.split("Import {").find(|it| it.contains(&dll));
        let own = own.ok_or(format!("it takes nothing of {}", abi.dll()))?;
        for it in ["PyType_GetFlags", "PyBytes_Type", "_Py_NoneStruct"] {
            if !own.contains(&format!("Symbol: {it} (")) {
                return Err(format!("it doesn't take {it} of {}", abi.dll()));
            }
        }
    }
    Ok(format!(" ({} functions)", called.len()))
}

/// Makes the Node-API addon for every target and checks every helper declaration, call and definition against one another.
fn node_abi(root: &Path, folder: &Path, name: &str, target: NativeTarget) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let own = root.join("rattle").join(name);
    let foreign = kit::foreign(&own)?;
    let addon = (foreign.node.as_ref()).ok_or_else(|| format!("{name} has no [c.node]"))?;
    let Package { program, interface } = proof::package(&own)?;
    let options = NativeOptions {
        facts: Facts::ALL,
        ..NativeOptions::new(target)
    };
    let binding = kit::checked(&foreign.binding, &program, &interface)?;
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    let mut module = mir2llvm::translate(kit::proven(&program), &request, options)?;
    let before = module.text.clone();
    mir2llvm::node::add(
        addon,
        &mut module,
        target,
        &foreign.binding,
        &interface,
        Host::Process,
    )?;
    let text = tools::save(folder.join("node.ll"), &module.text)?;
    tools::run(&mut mir2llvm::tools::passes(
        "verify",
        &text,
        &folder.join("node.bc"),
    ))?;

    let mut defined = BTreeMap::new();
    for line in module.text.lines().filter(|it| it.starts_with("define ")) {
        if let Some((name, signature)) = own_signature(line, "mir2llvm_node_") {
            defined.insert(name, signature);
        }
    }
    let mut called = BTreeSet::new();
    for line in before.lines().chain(module.text.lines()) {
        if line.starts_with("define ") {
            continue;
        }
        let Some((name, signature)) = own_signature(line, "mir2llvm_node_") else {
            continue;
        };
        let own = defined
            .get(&name)
            .ok_or(format!("nothing defines {name} for {}", target.name()))?;
        if *own != signature {
            return Err(format!(
                "{}: {name} is {own:?}, and `{line}` has {signature:?}",
                target.name()
            ));
        }
        called.insert(name);
    }
    for name in ["boolean", "get_boolean", "bigint", "get_bigint", "bytes"] {
        if !defined.contains_key(&format!("mir2llvm_node_{name}")) {
            return Err(format!(
                "{} defines no Node-API {name} helper",
                target.name()
            ));
        }
    }
    Ok(format!(" ({} helpers)", called.len()))
}

/// The result and the parameters of the `mir2llvm_py_NAME` that a line declares, defines or calls, with all attributes and no names.
fn own_signature(line: &str, prefix: &str) -> Option<(String, Vec<String>)> {
    let marker = format!("@{prefix}");
    let (before, after) = line.split_once(&marker)?;
    let (name, rest) = after.split_once('(')?;
    let is_plain = |it: char| it.is_ascii_alphanumeric() || it == '_';
    if !name.chars().all(is_plain) {
        return None;
    }
    let result = before.split_once('=').map_or(before, |it| it.1).trim();
    let result = ["declare ", "define ", "call "]
        .iter()
        .find_map(|it| result.strip_prefix(it))?;
    let (mut parts, mut depth) = (vec![String::new()], 0);
    for it in rest.chars() {
        match it {
            '(' | '[' | '{' => depth += 1,
            ')' if depth == 0 => break,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(String::new());
                continue;
            }
            _ => {}
        }
        parts.last_mut()?.push(it);
    }
    // What an argument is: a register, a variable, a number or `null`.
    let is_value = |it: &str| {
        it.starts_with(['%', '@', '-'])
            || it.starts_with(|it: char| it.is_ascii_digit())
            || ["null", "true", "false"].contains(&it)
    };
    let mut all = vec![result.trim().to_string()];
    for part in parts.iter().filter(|it| !it.trim().is_empty()) {
        let mut words: Vec<&str> = part.split_whitespace().collect();
        // The number after `align` is no value.
        let is_after_align = words.len() > 1 && words[words.len() - 2] == "align";
        if !is_after_align && words.last().is_some_and(|it| is_value(it)) {
            words.pop();
        }
        all.push(words.join(" "));
    }
    Some((format!("{prefix}{name}"), all))
}

/// Loads AddressSanitizer before a program that wasn't built with it.
fn sanitize(command: &mut Command) -> Result<()> {
    let preload = match cfg!(target_os = "macos") {
        true => "DYLD_INSERT_LIBRARIES",
        false => "LD_PRELOAD",
    };
    command.env(preload, mir2llvm::tools::address_sanitizer()?);
    command.env("ASAN_OPTIONS", "detect_leaks=1");
    Ok(())
}

/// The variant that looks for the most.
fn tested() -> Variant {
    let mut variant = Variant::new("tested", 0, Facts::ALL);
    variant.options.is_checked = true;
    variant.options.is_sanitized = true;
    variant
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
    NativeTarget::ALL
        .into_iter()
        .map(|target| Job {
            name: format!("{}-{}", replay.subject.name, target.name()),
            run: Box::new(move |folder| {
                std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
                let options = NativeOptions {
                    facts: Facts::ALL,
                    ..NativeOptions::new(target)
                };
                let layout = tools::data_layout(target, folder)?;
                if layout != target.data_layout() {
                    return Err(format!("its data layout is {layout}"));
                }
                let module = folder.join("module.ll");
                let text = replay.own.translate(&replay.exports, &options)?;
                std::fs::write(&module, text).map_err(|it| it.to_string())?;
                tools::object(&module, 3, &options)?;
                let modules = replay.own.units(&replay.exports, &options, shims::LANES)?;
                units::objects(&modules, folder, 3, &options, shims::LANES, tools::LIMIT)?;
                replay.runtimes.get(target, false)?;
                Ok(" (only compiled)".into())
            }),
        })
        .collect()
}

/// Compares how our functions are called with what `clang` makes of the same C, on each target, and runs them here.
fn crossings(folder: &Path, runtimes: &Runtimes) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let cases = cases::Cases::new(1, cases::COUNT);
    let (mir, interface, binding) = (cases.mir(), cases.interface(), cases.binding());
    let source = folder.join("cases.c");
    std::fs::write(&source, cases.c()).map_err(|it| it.to_string())?;
    let binding = kit::checked(&binding, &rattle_ir::parse::parse(&mir)?, &interface)?;
    let translate = |options: &NativeOptions| {
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        kit::translate(&mir, &request, options)
    };
    let mut wrong = Vec::new();
    for target in NativeTarget::ALL {
        let options = NativeOptions::new(target);
        let ours = cases::signatures(&translate(&options)?, cases::is_own);
        let mut clang = tools::clang(target)?;
        clang.args(["-std=c23", "-S", "-emit-llvm", "-O0", "-o", "-"]);
        let theirs = cases::signatures(&tools::run(clang.arg(&source))?, cases::is_own);
        if ours.len() != 2 * cases.count() || !ours.keys().eq(theirs.keys()) {
            return Err(format!("{} has other functions", target.name()));
        }
        for (name, own) in &ours {
            if !cases::are_same(target, own, &theirs[name]) {
                let theirs = theirs[name].join(", ");
                let own = own.join(", ");
                wrong.push(format!("{} {name}:\n  {own}\n  {theirs}", target.name()));
            }
        }
    }
    if let Some(first) = wrong.first() {
        let count = wrong.len();
        return Err(format!(
            "clang calls {count} functions in another way, such as {first}"
        ));
    }
    for level in [0, 3] {
        let options = NativeOptions {
            facts: Facts::ALL,
            is_checked: level == 0,
            is_sanitized: level == 0,
            ..NativeOptions::new(tools::host())
        };
        let module = folder.join(format!("cases{level}.ll"));
        std::fs::write(&module, translate(&options)?).map_err(|it| it.to_string())?;
        let program = folder.join(format!("cases{level}"));
        let mut clang = tools::clang(options.target())?;
        clang.args(["-std=c23", &format!("-O{level}")]).arg(&source);
        if options.is_sanitized {
            clang.arg("-fsanitize=address");
        }
        clang.arg(tools::object(&module, level, &options)?);
        clang.arg(runtimes.get(options.target(), options.is_sanitized)?);
        tools::run(clang.arg("-lm").arg("-o").arg(&program))?;
        tools::run(&mut Command::new(&program))?;
    }
    Ok(format!(
        " ({} functions, on {} targets)",
        2 * cases.count(),
        NativeTarget::ALL.len()
    ))
}

/// Runs what `small.c` has to say about `small.mir`.
fn small(folder: &Path, has_debug: bool, runtimes: &Runtimes) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = NativeOptions {
        facts: Facts::ALL,
        has_debug,
        ..NativeOptions::new(tools::host())
    };
    let exports = [
        "small::constants",
        "small::exclusive",
        "small::saturated",
        "small::steps",
        "small::through",
    ]
    .map(String::from);
    // The table that this function gets last has it written twice, and with debug information its parameters too.
    let steps = Written {
        file: "small.rt".into(),
        line: Some(1),
        parameters: vec![Parameter {
            name: "count".into(),
            is_mutable: false,
        }],
        statements: Vec::new(),
    };
    let lines = Lines([("small::steps".to_owned(), steps)].into());
    let request = Request {
        exports: &exports,
        lines: has_debug.then_some(&lines),
        ..Request::default()
    };
    let module = folder.join("module.ll");
    let text = kit::translate(include_str!("small.mir"), &request, options)?;
    std::fs::write(&module, text).map_err(|it| it.to_string())?;
    let (source, program) = (folder.join("small.c"), folder.join("small"));
    std::fs::write(&source, include_str!("small.c")).map_err(|it| it.to_string())?;
    for level in [0, 3] {
        let mut clang = tools::clang(options.target())?;
        clang
            .arg(&source)
            .arg(tools::object(&module, level, &options)?);
        clang.arg(runtimes.get(options.target(), false)?);
        tools::run(clang.arg("-o").arg(&program))?;
        tools::run(&mut Command::new(&program))?;
    }
    Ok(())
}

/// Has this do something with what C can call of `stops.mir`.
fn with_stops<T>(imports: bool, then: impl FnOnce(&Request) -> Result<T>) -> Result<T> {
    let lent = |name: &str, ty: &str| {
        format!(
            "public_fn stops::{name} {{\nparameter it \"{ty}\" \"stops::Lent\"\nresult \"usize\"\n}}\n"
        )
    };
    let shift = |name: &str, amount: &str| {
        format!(
            "public_fn stops::{name} {{\nparameter high \"u32\"\nparameter low \"u32\"\nparameter amount \"{amount}\"\nresult \"u32\"\n}}\n"
        )
    };
    let room = |name: &str| {
        format!(
            "public_fn stops::{name} {{\nparameter heap \"&u8\"\nparameter size \"usize\"\nresult \"bool\"\n}}\n"
        )
    };
    let text = [
        "public_fn stops::slice {\nparameter it \"&[u32]\"\nresult \"usize\"\n}\n".to_string(),
        "public_fn stops::flags {\nparameter it \"&[bool]\"\nresult \"usize\"\n}\n".to_string(),
        "public_fn stops::flag {\nparameter it \"bool\"\nresult \"usize\"\n}\n".to_string(),
        "public_fn stops::reference {\nparameter it \"&u32\"\nresult \"usize\"\n}\n".to_string(),
        "public_type stops::Err {\nfield \"set\" \"()\" private\n}\n".to_string(),
        "public_fn stops::result_ref {\nparameter it \"Result<&u32, Err>\"\nresult \"usize\"\n}\n".to_string(),
        "public_fn stops::from_c {\nparameter it \"&'static mut [bool]\"\nresult \"usize\"\n}\n".to_string(),
        "public_import stops::write_flags {\nunsafe\nparameter it \"&'static mut [bool]\"\nresult \"()\"\n}\n".to_string(),
        "public_import stops::read_flag {\nunsafe\nresult \"&'static bool\"\n}\n".to_string(),
        "public_import stops::read_optional {\nunsafe\nresult \"Option<&'static bool>\"\n}\n".to_string(),
        "public_import stops::read_result {\nunsafe\nresult \"Result<&'static u32, Err>\"\n}\n".to_string(),
        "public_type stops::Bool {\nrepr \"C\"\nfield \"value\" \"bool\" public\n}\n".to_string(),
        "public_fn stops::invalid_bool {\nparameter it \"Bool\" \"stops::Bool\"\nresult \"usize\"\n}\n".to_string(),
        lent("lent", "&Lent"),
        lent("passed", "Lent"),
        shift("left", "u64"),
        shift("right", "i32"),
        room("has_room"),
        room("has_zeros"),
        room("has_page"),
        "public_fn stops::has_huge {\nparameter heap \"&u8\"\nresult \"bool\"\n}\n".to_string(),
        "public_type stops::Lent {\nfield \"a\" \"u8\" private\n}\n".to_string(),
    ];
    let interface = rattle_fixtures::interface("stops", &text.concat())?;
    let names = [
        "slice",
        "flags",
        "flag",
        "reference",
        "result_ref",
        "invalid_bool",
        "lent",
        "passed",
        "left",
        "right",
        "has_room",
        "has_zeros",
        "has_page",
        "has_huge",
    ];
    let mut binding = Binding {
        exports: names
            .map(|it| (format!("stops::{it}"), it.to_string()))
            .into(),
        borrows: ["stops::Lent".to_string()].into(),
        ..Binding::default()
    };
    // The standalone caller supplies the imports. The linked library has no driver.
    if imports {
        binding
            .exports
            .insert("stops::from_c".into(), "from_c".into());
        binding.imports = ["write_flags", "read_flag", "read_optional", "read_result"]
            .map(|it| (format!("stops::{it}"), it.to_string()))
            .into();
    }
    let program = rattle_ir::parse::parse(include_str!("stops.mir"))?;
    let binding = kit::checked(&binding, &program, &interface)?;
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    then(&request)
}

/// Runs what `stops.c` has to say about `stops.mir`: what C may not pass ends the process, and an allocation that can't work fails.
fn stops(folder: &Path, variant: &Variant, runtimes: &Runtimes) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = &variant.options;
    let module = folder.join("module.ll");
    let text = with_stops(true, |it| {
        kit::translate(include_str!("stops.mir"), it, options)
    })?;
    // Both instantiations of read_flag have one C declaration.
    if text.matches("declare ptr @read_flag(").count() != 1 {
        return Err("expected a single declaration of read_flag".into());
    }
    std::fs::write(&module, text).map_err(|it| it.to_string())?;
    // Exercise the actual JNI entry points with the native calling convention.
    // None of these functions calls into the JVM.
    let jni = with_stops(false, |request| {
        let binding = Binding {
            jni: true,
            exports: [
                "slice",
                "flags",
                "flag",
                "reference",
                "result_ref",
                "invalid_bool",
            ]
            .map(|it| (format!("stops::{it}"), format!("Java_stops_{it}")))
            .into(),
            ..Binding::default()
        };
        let program = rattle_ir::parse::parse(include_str!("stops.mir"))?;
        let interface = request.interface.ok_or("no interface")?;
        let binding = kit::checked(&binding, &program, interface)?;
        let request = Request {
            binding: Some(&binding),
            ..*request
        };
        kit::translate(include_str!("stops.mir"), &request, options)
    })?;
    let jni = tools::save(folder.join("jni.ll"), &jni)?;
    let (source, program) = (folder.join("stops.c"), folder.join("stops"));
    std::fs::write(&source, include_str!("stops.c")).map_err(|it| it.to_string())?;
    let mut clang = tools::clang(options.target())?;
    clang
        .arg("-DTEST_JNI")
        .arg(tools::object(&jni, variant.level, options)?);
    clang.args(["-std=c23", "-Wall", "-Wextra", "-Werror"]);
    if options.is_sanitized {
        clang.arg("-fsanitize=address");
    }
    clang
        .arg(&source)
        .arg(tools::object(&module, variant.level, options)?);
    clang.arg(runtimes.get(options.target(), options.is_sanitized)?);
    tools::run(clang.arg("-o").arg(&program))?;
    // It ends the process otherwise, where C gives a null.
    let is_quiet = ("ASAN_OPTIONS", "allocator_may_return_null=1");
    tools::run(Command::new(&program).env(is_quiet.0, is_quiet.1))?;
    let mut cases = vec![("slice", ""), ("lent", ""), ("passed", "")];
    cases.extend(
        [
            "invalid_bool",
            "bad-bit",
            "bad-element",
            "misaligned-slice",
            "oversized-slice",
            "misaligned-result",
            "written-element",
            "returned-null",
            "returned-flag",
            "returned-optional",
            "returned-result",
            "null-ref",
            "misaligned-ref",
            "jni-bit",
            "jni-element",
            "jni-null-slice",
            "jni-misaligned-slice",
            "jni-oversized-slice",
            "jni-misaligned-result",
            "jni-null-ref",
            "jni-misaligned-ref",
            "jni-null-out",
            "jni-misaligned-out",
            "jni-null-buffer",
            "jni-bad-buffer",
        ]
        .map(|name| (name, "")),
    );
    if options.is_checked {
        let shifts = ["left", "left-wide", "right", "right-negative"];
        cases.extend(shifts.map(|it| (it, "a fact doesn't hold")));
    }
    for (case, message) in &cases {
        match tools::run(Command::new(&program).arg(case)) {
            Ok(_) => return Err(format!("`{case}` goes on")),
            Err(error) if error.contains("SIGABRT") && error.contains(message) => {}
            Err(error) => return Err(format!("`{case}` ends in another way: {error}")),
        }
    }
    Ok(format!(" ({} stop)", cases.len()))
}

/// The same allocations through a library, in which LLVM optimizes our module and the runtime as one.
fn linked_stops(folder: &Path, level: u32) -> Result<String> {
    let options = NativeOptions {
        facts: Facts::ALL,
        ..NativeOptions::new(tools::host())
    };
    let (module, exports) = with_stops(false, |it| {
        let program = rattle_ir::parse::parse(include_str!("stops.mir"))?;
        let exports = it.binding.map(|it| it.exports.values().cloned().collect());
        Ok((
            mir2llvm::translate(kit::proven(&program), it, options)?,
            exports.unwrap_or_default(),
        ))
    })?;
    let library = Library {
        name: "stops",
        root: folder,
        modules: vec![module],
        sources: Vec::new(),
        drivers: Default::default(),
        exports,
        host: BTreeSet::new(),
        may_take: BTreeSet::new(),
        dlls: BTreeMap::new(),
        level,
        limit: tools::LIMIT,
    };
    let built = library.build(&options, folder)?;
    let source = tools::save(folder.join("stops.c"), include_str!("stops.c"))?;
    for (kind, program) in programs(&source, &built, folder, &options)? {
        tools::run(&mut Command::new(&program)).map_err(|it| format!("{kind}: {it}"))?;
    }
    Ok(String::new())
}

/// Compares each atomic on an address with what Rattle's interpreter gave for the same MIR. No source of Rattle makes one, so it was run on
/// MIR that was put together by hand, once, at the pinned commit.
fn pointers(folder: &Path, level: u32, runtimes: &Runtimes) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = NativeOptions {
        facts: Facts::ALL,
        ..NativeOptions::new(tools::host())
    };
    let names = ["add", "sub", "and", "or", "xor", "nand", "min", "max"];
    let exports = names.map(|it| format!("pointers::{it}"));
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    let module = folder.join("module.ll");
    let text = kit::translate(include_str!("pointers.mir"), &request, options)?;
    std::fs::write(&module, text).map_err(|it| it.to_string())?;
    let (source, answers) = (folder.join("pointers.c"), folder.join("pointers.txt"));
    std::fs::write(&source, include_str!("pointers.c")).map_err(|it| it.to_string())?;
    std::fs::write(&answers, include_str!("pointers.txt")).map_err(|it| it.to_string())?;
    let program = folder.join("pointers");
    let mut clang = tools::clang(options.target())?;
    clang
        .arg(&source)
        .arg(tools::object(&module, level, &options)?);
    clang.arg(runtimes.get(options.target(), false)?);
    tools::run(clang.arg("-o").arg(&program))?;
    tools::run(Command::new(&program).arg(&answers)).map(|_| ())
}

/// Compares what our lists say that a processor has with what `clang` says for the same one: each by itself, the least one with each
/// feature, and the newest without each. A feature may bring nothing that is on no list, as a hosted program's start only tests for those.
fn processors(_: &Path) -> Result<String> {
    let (x64, arm64) = (NativeTarget::LinuxX64, NativeTarget::LinuxArm64);
    // The least of each goes first.
    let mut all = vec![(x64, "", String::new()), (arm64, "", String::new())];
    let mut least: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let names = X64Cpu::ALL.iter().map(|it| it.name());
    all.extend(names.map(|it| (x64, it, String::new())));
    let names = Arm64Cpu::ALL.iter().map(|it| it.name());
    all.extend(names.map(|it| (arm64, it, String::new())));
    for it in X64Feature::ALL.iter().map(|it| it.name()) {
        all.extend([
            (x64, "", format!("+{it}")),
            (x64, "znver4", format!("-{it}")),
        ]);
    }
    for it in Arm64Feature::ALL.iter().map(|it| it.name()) {
        all.extend([
            (arm64, "", format!("+{it}")),
            (arm64, "apple-m1", format!("-{it}")),
        ]);
    }
    for (target, cpu, features) in &all {
        let machine = Machine::parse(*target, cpu, features)?;
        let mut clang = tools::plain_clang(*target);
        if !cpu.is_empty() {
            let flag = if target.is_arm() { "mcpu" } else { "march" };
            clang.arg(format!("-{flag}={cpu}"));
        }
        // What LLVM's text says, and not what the command line did.
        let told = machine.processor().features();
        for it in told.split(',').filter(|it| !it.is_empty()) {
            clang.args(["-Xclang", "-target-feature", "-Xclang", it]);
        }
        clang.args(["-S", "-emit-llvm", "-o", "-", "-x", "c"]);
        let source = tempfile::NamedTempFile::new().map_err(|it| it.to_string())?;
        std::fs::write(&source, "void f(void) {}").map_err(|it| it.to_string())?;
        let text = tools::run(clang.arg(source.path()))?;
        let list = text.split_once("\"target-features\"=\"");
        let list = list.and_then(|(_, it)| it.split_once('"'));
        let (list, _) = list.ok_or("a function without features")?;
        let seen: BTreeSet<&str> = list
            .split(',')
            .filter_map(|it| it.strip_prefix('+'))
            .collect();
        let (known, own): (Vec<&str>, Vec<&str>) = match machine.processor() {
            Processor::X64(_, own) => (
                X64Feature::ALL.iter().map(|it| it.name()).collect(),
                own.iter().map(|it| it.name()).collect(),
            ),
            Processor::Arm64(_, own) => (
                Arm64Feature::ALL.iter().map(|it| it.name()).collect(),
                own.iter().map(|it| it.name()).collect(),
            ),
        };
        let base = least
            .entry(target.name())
            .or_insert_with(|| seen.iter().map(|it| it.to_string()).collect());
        if cpu.is_empty() {
            // `crc32` is a part of SSE4.2, with the same bit of CPUID. `clang` alone adds `xsave` to `avx`, and LLVM only writes
            // an instruction of either that a program names.
            let unknown = seen.iter().find(|it| {
                !base.contains(**it) && !known.contains(it) && !["crc32", "xsave"].contains(it)
            });
            if let Some(it) = unknown {
                return Err(format!("`{features}` brings `{it}`, which is on no list"));
            }
        }
        for it in known {
            // `clang` alone takes `sse4.2` to bring `popcnt`, and LLVM's backend doesn't.
            if it == "popcnt" && own.contains(&"sse4.2") && !own.contains(&it) {
                continue;
            }
            if seen.contains(it) != own.contains(&it) {
                return Err(format!(
                    "`{cpu}` with `{features}` has {own:?} here, and `clang` disagrees on `{it}`"
                ));
            }
        }
    }
    Ok(format!(" ({} alike)", all.len()))
}

/// No target's shifts of 128 bits call a function, which would be the host's `libgcc` or nobody's.
fn shifts(folder: &Path) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let mut mir = String::new();
    let mut exports = Vec::new();
    for (name, ty, operator) in [
        ("shl", "u128", "shl"),
        ("lshr", "u128", "shr"),
        ("ashr", "i128", "shr"),
    ] {
        mir += &format!(
            "fn t::{name}(_0: {ty}, _1: u32) -> {ty} {{ let _2: {ty} _2 = {operator}.wrapping {ty} _0, _1 return _2 }}\n"
        );
        exports.push(format!("t::{name}"));
    }
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    for target in NativeTarget::ALL {
        let options = NativeOptions::new(target);
        let text = kit::translate(&mir, &request, options)?;
        for it in [" = shl i128 ", " = lshr i128 ", " = ashr i128 "] {
            if !text.contains(it) {
                return Err(format!("no `{it}` for {}: {text}", target.name()));
            }
        }
        for level in [0, 3] {
            let module = tools::save(folder.join(format!("{}-{level}.ll", target.name())), &text)?;
            let object = tools::object(&module, level, &options)?;
            let mut nm = Command::new("llvm-nm");
            nm.args(["--undefined-only", "--format=just-symbols"]);
            let called = tools::run(nm.arg(&object))?;
            if !called.trim().is_empty() {
                return Err(format!("{} calls {called}", module.display()));
            }
        }
    }
    Ok(" (only compiled)".into())
}

/// All that a target may do with 128 bits calls nothing but the proven helpers, at the least and the highest level. Another name
/// would come from the host's `compiler-rt` or `libgcc`, or from nobody. The helpers themselves call nothing.
fn wide(folder: &Path) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let mut statements = Vec::new();
    for (ty, own) in [("u128", "_2"), ("i128", "_3")] {
        for name in ["add", "sub", "mul"] {
            for kind in ["wrapping", "strict", "saturating"] {
                if (ty, name, kind) != ("i128", "mul", "saturating") {
                    statements.push(format!("{own} = {name}.{kind} {ty} {own}, {own}"));
                }
            }
        }
        for name in ["div", "rem"] {
            statements.push(format!("{own} = {name}.wrapping {ty} {own}, {own}"));
        }
        for name in ["shl", "shr"] {
            statements.push(format!("{own} = {name}.wrapping {ty} {own}, _1"));
        }
        for (float, to) in [("f32", "_4"), ("f64", "_5")] {
            statements.push(format!("{to} = rounding_cast.strict {ty} -> {float} {own}"));
        }
    }
    let mut mir = String::new();
    let mut exports = Vec::new();
    for (index, statement) in statements.iter().enumerate() {
        mir += &format!(
            "fn t::f{index}(_0: non_null, _1: u32) -> u32 {{ let _2: u128 let _3: i128 let _4: f32 let _5: f64
             _2 = load *(_0: u128) _3 = load *(_0: i128) _4 = load *(_0: f32) _5 = load *(_0: f64) {statement}
             store *(_0: u128) = _2 store *(_0: i128) = _3 store *(_0: f32) = _4 store *(_0: f64) = _5 return 0:u32 }}\n"
        );
        exports.push(format!("t::f{index}"));
    }
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    let listed = |object: &Path, which: &str| -> Result<BTreeSet<String>> {
        let mut nm = Command::new("llvm-nm");
        let shown = tools::run(nm.args([which, "--format=just-symbols"]).arg(object))?;
        Ok(shown.lines().map(String::from).collect())
    };
    for target in NativeTarget::ALL {
        let options = NativeOptions {
            facts: Facts::ALL,
            ..NativeOptions::new(target)
        };
        let made = kit::module(&mir, &request, options)?;
        if !made.needs_wide {
            return Err(format!("{} asks for no helpers", target.name()));
        }
        let helpers = mir2llvm::wide(options)?.text;
        for level in [0, 3] {
            let save = |name: &str, text: &str| {
                let module = folder.join(format!("{}-{name}{level}.ll", target.name()));
                tools::object(&tools::save(module, text)?, level, &options)
            };
            let own = listed(&save("own", &made.text)?, "--undefined-only")?;
            let helpers = save("helpers", &helpers)?;
            let mut given = listed(&helpers, "--defined-only")?;
            if target.is_windows() {
                // Ours too, in place of the compiler's own library there.
                let source = tools::save(folder.join("windows.c"), mir2llvm::WINDOWS)?;
                let support = folder.join(format!("{}-windows{level}.o", target.name()));
                let mut compile = mir2llvm::tools::compile(&source, target, false, &support);
                tools::run(&mut compile)?;
                given.extend(listed(&support, "--defined-only")?);
            }
            let own = &own | &listed(&helpers, "--undefined-only")?;
            let left: Vec<&String> = own.difference(&given).collect();
            if !left.is_empty() {
                return Err(format!("{} at -O{level} calls {left:?}", target.name()));
            }
        }
    }
    Ok(" (only compiled)".into())
}

/// ThinLTO of units that each define one weak function, as headers in C++ and the helpers do, in a folder that some tools would split.
fn thinlto(folder: &Path) -> Result<String> {
    let mir = "fn t::f(_0: u32) -> u32 { let _1: u32 _1 = call t::g(_0) return _1 }
               fn t::g(_0: u32) -> u32 { hint inline_never return _0 }";
    let program = rattle_ir::parse::parse(mir)?;
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    let two = NonZeroUsize::new(2).ok_or("two")?;
    for target in NativeTarget::ALL {
        let options = NativeOptions::new(target);
        let mut units = mir2llvm::translate_units(&program, &request, &options, two)?;
        for it in &mut units {
            it.text += "define weak i32 @twice() { ret i32 1 }\n";
        }
        let work = folder.join(format!("{}, with a \"comma\"", target.name()));
        let build = |units: &[Module]| {
            units::objects_with_lto(units, &work, 2, &options, two, tools::LIMIT, Lto::Thin)
        };
        let mut nm = Command::new("llvm-nm");
        nm.args(["--extern-only", "--defined-only", "--format=just-symbols"]);
        let shown = tools::run(nm.args(build(&units)?))?;
        for name in ["t_f", "twice"] {
            let is_own = |it: &&str| it.strip_prefix('_').unwrap_or(it) == name || *it == name;
            let count = shown.lines().filter(is_own).count();
            if count != 1 {
                return Err(format!("{} has {count} of {name}: {shown}", target.name()));
            }
        }
        for it in &mut units {
            it.text = it.text.replace("define weak", "define");
        }
        if build(&units).is_ok() {
            return Err(format!("{} takes two strong definitions", target.name()));
        }
    }
    Ok(" (only linked)".into())
}

/// Every target's helpers for wide integers as an object of their own, which shows only what LLVM calls. An image may have two.
fn helpers(folder: &Path) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let mut expected = BTreeSet::from(["roundeven", "roundevenf"]);
    expected.extend(["__udivti3", "__umodti3", "__divti3", "__modti3"]);
    expected.extend([
        "__floatuntidf",
        "__floatuntisf",
        "__floattidf",
        "__floattisf",
    ]);
    for target in NativeTarget::ALL {
        let name = target.name();
        let options = NativeOptions::new(target);
        let text = mir2llvm::wide(options)?.text;
        let mut objects = Vec::new();
        for index in 0..2 {
            let module = tools::save(folder.join(format!("{name}-{index}.ll")), &text)?;
            objects.push(tools::object(&module, 2, &options)?);
        }
        let mut nm = Command::new("llvm-nm");
        nm.args(["--extern-only", "--defined-only", "--format=just-symbols"]);
        let shown = tools::run(nm.arg(&objects[0]))?;
        let prefix = if target.is_apple() { "_" } else { "" };
        let shown = shown
            .lines()
            .map(|it| it.strip_prefix(prefix).unwrap_or(it))
            // Constants of floats, of which a linker for Windows keeps one of each.
            .filter(|it| {
                !(target.is_windows() && (it.starts_with("__real@") || it.starts_with("__xmm@")))
            });
        let shown: BTreeSet<&str> = shown.collect();
        if shown != expected {
            return Err(format!("the helpers for {name} show {shown:?}"));
        }
        let mut linker = mir2llvm::system::linker(&options);
        linker.args(&objects);
        match target {
            _ if target.is_apple() => linker.arg("-dylib"),
            _ if target.is_windows() => {
                let source = tools::save(folder.join(format!("{name}.c")), mir2llvm::WINDOWS)?;
                let support = folder.join(format!("{name}-windows.o"));
                tools::run(&mut mir2llvm::tools::compile(
                    &source, target, false, &support,
                ))?;
                linker.arg(support).args(["/dll", "/noentry"])
            }
            _ => linker.arg("-shared"),
        };
        let image = folder.join(name);
        match target.is_windows() {
            true => linker.arg(format!("/out:{}", image.display())),
            false => linker.arg("-o").arg(&image),
        };
        tools::run(&mut linker)?;
    }
    Ok(" (only linked)".into())
}

/// Compile both instruction sets on every host, and run the objects this CPU supports.
fn bits(folder: &Path) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let program = rattle_ir::parse::parse(include_str!("bits.mir"))?;
    let exports: Vec<String> = program.functions.keys().cloned().collect();
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    let host = tools::host();
    #[cfg(target_arch = "aarch64")]
    let accelerated = std::arch::is_aarch64_feature_detected!("sha2")
        && std::arch::is_aarch64_feature_detected!("aes")
        && std::arch::is_aarch64_feature_detected!("pmull");
    #[cfg(target_arch = "x86_64")]
    let accelerated = std::is_x86_feature_detected!("sha")
        && std::is_x86_feature_detected!("pclmulqdq")
        && std::is_x86_feature_detected!("bmi2");
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let accelerated = false;
    let main = folder.join("bits.rs");
    let driver = include_str!("kit/bits_main.in");
    let mut others = String::new();
    for ty in ["i8", "i16", "i32", "i64", "i128", "u128"] {
        for name in ["deposit", "extract_bits", "product"] {
            others += &format!("pub fn {name}_{ty}(x:*mut u8,y:*mut u8,out:*mut u8);\n");
        }
    }
    std::fs::write(
        &main,
        format!(
            "
        mod mir {{
            unsafe extern \"C\" {{
                pub fn rounds(state:*mut u8, sums:*mut u8);
                pub fn schedule(block:*mut u8, words:*mut u8);
                pub fn deposit(x:u32,y:u32)->u32;
                pub fn extract_bits(x:u32,y:u32)->u32;
                pub fn product(x:u32,y:u32)->u32;
                pub fn wide(x:u64,y:u64,high:*mut u8)->u64;
                pub fn left(x:u32,y:u32,n:u8)->u32;
                pub fn right(x:u32,y:u32,n:u8)->u32;
                {others}
            }}
        }}
        fn main() {{ unsafe {{ {driver} }} }}
    "
        ),
    )
    .map_err(|it| it.to_string())?;
    let arm = if host.is_arm() {
        host
    } else {
        NativeTarget::LinuxArm64
    };
    let x86 = if host.is_arm() {
        NativeTarget::LinuxX64
    } else {
        host
    };
    for (name, target, features) in [
        ("scalar", host, ""),
        ("arm", arm, "+sha2,+aes"),
        ("x86", x86, "+sha,+pclmulqdq,+bmi2"),
    ] {
        let options = NativeOptions {
            facts: Facts::ALL,
            ..NativeOptions::new(Machine::parse(target, "", features)?)
        };
        let text = mir2llvm::translate(kit::proven(&program), &request, options)?.text;
        let module = folder.join(format!("{name}.ll"));
        std::fs::write(&module, text).map_err(|it| it.to_string())?;
        let object = tools::object(&module, 3, &options)?;
        if target == host && (features.is_empty() || accelerated) {
            let program = folder.join(name);
            tools::run(
                Command::new("rustc")
                    .arg(&main)
                    .arg("--edition=2024")
                    .arg(format!("-Clink-arg={}", object.display()))
                    .arg("-o")
                    .arg(&program),
            )?;
            tools::run(&mut Command::new(program))?;
        }
    }
    Ok(format!(
        " (native {}, accelerated {accelerated})",
        host.name()
    ))
}
