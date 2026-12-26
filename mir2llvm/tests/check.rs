//! Compares our objects with the answers of Rattle's interpreter, which `just mir` wrote, by the tests of `generated/`.
//!
//! `just ci` runs the part `gate`, and `just llvm` all of them, in a shell with the pinned LLVM. Other arguments pick parts and
//! crates: `answers`, `sanitizers` and `targets`, and `spike` or any other. `c` is the part of the gate where C calls us and we call
//! C, and by itself it takes seconds.

#[allow(dead_code, reason = "`emit.rs` uses the rest")]
mod kit;

use kit::platforms::{self, Programs};
use kit::replay::{self, SUBJECTS, Subject};
use kit::tools::Runtimes;
use kit::{Crate, Foreign, caller, cases, lines, packaged, tools};
use mir2llvm::library::{self, Built, Library};
use mir2llvm::python::Abi;
use mir2llvm::{Binding, Facts, Module, Options, Request, Target};
use rattle_ir::interface::Interface;
use rattle_ir::pkg::Package;
use rattle_ir::proof;
use rattle_lower::lines::{Lines, Parameter, Written};
use std::collections::BTreeSet;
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
    if let Some(("platforms", wanted)) = words.split_first().map(|it| (it.0.as_str(), it.1)) {
        return run_platforms(root, wanted);
    }
    let parts = ["gate", "c", "lines", "answers", "sanitizers", "targets"];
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
    if words == ["c"] || words == ["lines"] {
        // It has none of them.
        picked.clear();
    }
    let folder = root.join(".tmp/mir2llvm");
    let runtimes = Arc::new(Runtimes::new(folder.join("runtime")));
    let replays = prepare(root, &folder, &picked, &runtimes)?;
    let mut jobs: Vec<Job> = Vec::new();
    if has(&parts, "c") || has(&parts, "gate") {
        jobs.extend(foreign(root, &runtimes));
        jobs.extend(ships(root));
    }
    if ["lines", "c", "gate"].iter().any(|it| has(&parts, it)) {
        jobs.extend(traces(root));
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
    run_all(&folder, jobs)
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
        all.push((Target::named(name)?, host));
    }
    if all.is_empty() {
        all = Target::ALL.map(|it| (it, None)).into();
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
    let options = Options {
        target: tools::host(),
        ..Options::default()
    };
    tools::link(folder, &[source], &options)
}

/// Makes the library of one variant in this folder.
fn make(replay: &Replay, variant: &Variant, folder: &Path) -> Result<()> {
    let options = &variant.options;
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let module = folder.join("module.ll");
    std::fs::write(&module, replay.own.translate(&replay.exports, options)?)
        .map_err(|it| it.to_string())?;
    let object = tools::object(&module, variant.level, options)?;
    let runtime = replay.runtimes.get(options.target, options.is_sanitized)?;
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
    let lanes = std::thread::available_parallelism().map_or(2, |it| (it.get() / 2).clamp(2, 24));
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
    for level in [0, 3] {
        jobs.push(Job {
            name: format!("pointers-O{level}"),
            run: Box::new(move |folder| pointers(folder, level, runtimes).map(|_| String::new())),
        });
    }
    jobs.push(Job {
        name: "pshufb".into(),
        run: Box::new(shuffles),
    });
    for it in replays {
        jobs.push(job(it, tested()));
        if it.subject.is_optimized {
            jobs.push(job(it, Variant::new("all", 3, Facts::ALL)));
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
        "doesn't take PyBytes_AsString from",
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
    let package = move |folder: &Path, target| {
        // Without optimizations, it still calls the runtime.
        let mut options = tested().options;
        (options.target, options.is_sanitized) = (target, false);
        let (built, exports) = platforms::shipped(root, "ours", folder, 0, &options)?;
        packaged::check(target, &built, &exports).map(|_| String::new())
    };
    jobs.extend(Target::ALL.map(|target| Job {
        name: format!("package-{}", target.name()),
        run: Box::new(move |folder| package(folder, target)),
    }));
    jobs.push(seen(
        "package-sanitized",
        "only a library for this host",
        move |folder| {
            let mut options = tested().options;
            let is_other = |it: &Target| *it != options.target;
            options.target = Target::ALL.into_iter().find(is_other).ok_or("one target")?;
            platforms::shipped(root, "ours", folder, 0, &options).map(|_| String::new())
        },
    ));
    jobs
}

/// Debug information on each target.
fn traces(root: &Path) -> Vec<Job<'_>> {
    let mut jobs = Vec::new();
    for target in Target::ALL {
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
    options: &Options,
) -> Result<[(&'static str, PathBuf); 2]> {
    let all = [
        ("shared", folder.join("shared")),
        ("static", folder.join("static")),
    ];
    for ((_, program), library) in all.iter().zip([&built.shared, &built.archive]) {
        let mut clang = tools::clang(options.target);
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
    let (mut module, interface, foreign) = bound(own, options, changes)?;
    let mut exports: BTreeSet<_> = foreign.binding.exports.values().cloned().collect();
    let mut may_take = BTreeSet::new();
    if let Some(tables) = &foreign.python {
        let entry = tables.add(&mut module, &foreign.binding, &interface, Abi::Abi3)?;
        exports.insert(entry.export);
        may_take = entry.host;
        // Of these, the crate lists what the host has.
        if !foreign.host.is_empty() {
            let all: BTreeSet<_> = foreign.binding.imports.values().collect();
            may_take.retain(|it| !all.contains(it));
        }
    }
    let library = Library {
        name,
        root: root_of(own),
        modules: vec![module],
        sources: foreign.sources.clone(),
        exports,
        host: foreign.host.clone(),
        may_take,
        level: variant.level,
        limit: tools::LIMIT,
    };
    let built = library.build(options, folder)?;
    Ok((built, interface, foreign))
}

/// The checkout that a crate's folder in rattle/ is in.
fn root_of(own: &Path) -> &Path {
    own.ancestors().nth(2).unwrap_or(own)
}

/// The module of a crate with a `[c]`, as it is after these changes.
fn bound(
    own: &Path,
    options: &Options,
    changes: impl Fn(&mut Foreign),
) -> Result<(Module, Interface, Foreign)> {
    let mut foreign = kit::foreign(own)?;
    let Package { program, interface } = proof::package(own)?;
    library::check_axioms(own, &foreign.binding, &interface)?;
    changes(&mut foreign);
    let request = Request {
        binding: Some(&foreign.binding),
        interface: Some(&interface),
        ..Request::default()
    };
    let module = mir2llvm::translate(&program, &request, options)?;
    Ok((module, interface, foreign))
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
        changes,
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
    let (module, _, foreign) = bound(&own, &options, changes)?;
    let names: BTreeSet<&str> = foreign
        .binding
        .imports
        .values()
        .map(String::as_str)
        // `mir2llvm` writes these itself.
        .filter(|it| !it.starts_with("mir2llvm_py_"))
        .collect();
    let print = "import sysconfig; print(sysconfig.get_path('include'))";
    let include = tools::run(Command::new("python3").args(["-I", "-c", print]))?;
    let mut text = "#define Py_LIMITED_API 0x030b0000\n#include <Python.h>\n".to_string();
    for it in &names {
        text += &format!("void *address_of_{it}(void) {{ return (void *){it}; }}\n");
    }
    let source = folder.join("header.c");
    std::fs::write(&source, text).map_err(|it| it.to_string())?;
    let mut clang = tools::clang(options.target);
    clang.args(["-S", "-emit-llvm", "-O0", "-o", "-", "-isystem"]);
    clang.arg(include.trim()).arg(&source);
    let theirs = cases::signatures(&tools::run(&mut clang)?, |it| names.contains(it));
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
        if !cases::are_same(options.target, own, header) {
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
    Target::ALL
        .into_iter()
        .map(|target| Job {
            name: format!("{}-{}", replay.subject.name, target.name()),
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
    let translate = |options: &Options| {
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        kit::translate(&mir, &request, options)
    };
    let mut wrong = Vec::new();
    for target in Target::ALL {
        let options = Options {
            target,
            ..Options::default()
        };
        let ours = cases::signatures(&translate(&options)?, cases::is_own);
        let mut clang = tools::clang(target);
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
        let options = Options {
            target: tools::host(),
            facts: Facts::ALL,
            is_checked: level == 0,
            is_sanitized: level == 0,
            ..Options::default()
        };
        let module = folder.join(format!("cases{level}.ll"));
        std::fs::write(&module, translate(&options)?).map_err(|it| it.to_string())?;
        let program = folder.join(format!("cases{level}"));
        let mut clang = tools::clang(options.target);
        clang.args(["-std=c23", &format!("-O{level}")]).arg(&source);
        if options.is_sanitized {
            clang.arg("-fsanitize=address");
        }
        clang.arg(tools::object(&module, level, &options)?);
        clang.arg(runtimes.get(options.target, options.is_sanitized)?);
        tools::run(clang.arg("-lm").arg("-o").arg(&program))?;
        tools::run(&mut Command::new(&program))?;
    }
    Ok(format!(
        " ({} functions, on {} targets)",
        2 * cases.count(),
        Target::ALL.len()
    ))
}

/// Runs what `small.c` has to say about `small.mir`.
fn small(folder: &Path, has_debug: bool, runtimes: &Runtimes) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = Options {
        target: tools::host(),
        facts: Facts::ALL,
        has_debug,
        ..Options::default()
    };
    let exports = ["small::exclusive", "small::steps", "small::through"].map(String::from);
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
    let text = kit::translate(include_str!("small.mir"), &request, &options)?;
    std::fs::write(&module, text).map_err(|it| it.to_string())?;
    let (source, program) = (folder.join("small.c"), folder.join("small"));
    std::fs::write(&source, include_str!("small.c")).map_err(|it| it.to_string())?;
    let mut clang = tools::clang(options.target);
    clang.arg(&source).arg(tools::object(&module, 3, &options)?);
    clang.arg(runtimes.get(options.target, false)?);
    tools::run(clang.arg("-o").arg(&program))?;
    tools::run(&mut Command::new(&program)).map(|_| ())
}

/// Runs what `stops.c` has to say about `stops.mir`: what C may not pass ends the process, and an allocation that can't work fails.
fn stops(folder: &Path, variant: &Variant, runtimes: &Runtimes) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = &variant.options;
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
        lent("lent", "&Lent"),
        lent("passed", "Lent"),
        shift("left", "u64"),
        shift("right", "i32"),
        room("has_room"),
        room("has_zeros"),
        "public_type stops::Lent {\nfield \"a\" \"u8\" private\n}\n".to_string(),
    ];
    let interface = rattle_fixtures::interface("stops", &text.concat())?;
    let names = [
        "slice",
        "lent",
        "passed",
        "left",
        "right",
        "has_room",
        "has_zeros",
    ];
    let binding = Binding {
        exports: names
            .map(|it| (format!("stops::{it}"), it.to_string()))
            .into(),
        borrows: ["stops::Lent".to_string()].into(),
        ..Binding::default()
    };
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    let module = folder.join("module.ll");
    let text = kit::translate(include_str!("stops.mir"), &request, options)?;
    std::fs::write(&module, text).map_err(|it| it.to_string())?;
    let (source, program) = (folder.join("stops.c"), folder.join("stops"));
    std::fs::write(&source, include_str!("stops.c")).map_err(|it| it.to_string())?;
    let mut clang = tools::clang(options.target);
    clang.args(["-std=c23", "-Wall", "-Wextra", "-Werror"]);
    if options.is_sanitized {
        clang.arg("-fsanitize=address");
    }
    clang
        .arg(&source)
        .arg(tools::object(&module, variant.level, options)?);
    clang.arg(runtimes.get(options.target, options.is_sanitized)?);
    tools::run(clang.arg("-o").arg(&program))?;
    tools::run(&mut Command::new(&program))?;
    let mut cases = vec![("slice", ""), ("lent", ""), ("passed", "")];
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

/// Compares each atomic on an address with what Rattle's interpreter gave for the same MIR. No source of Rattle makes one, so it was run on
/// MIR that was put together by hand, once, at the pinned commit.
fn pointers(folder: &Path, level: u32, runtimes: &Runtimes) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = Options {
        target: tools::host(),
        facts: Facts::ALL,
        ..Options::default()
    };
    let names = ["add", "sub", "and", "or", "xor", "nand", "min", "max"];
    let exports = names.map(|it| format!("pointers::{it}"));
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    let module = folder.join("module.ll");
    let text = kit::translate(include_str!("pointers.mir"), &request, &options)?;
    std::fs::write(&module, text).map_err(|it| it.to_string())?;
    let (source, answers) = (folder.join("pointers.c"), folder.join("pointers.txt"));
    std::fs::write(&source, include_str!("pointers.c")).map_err(|it| it.to_string())?;
    std::fs::write(&answers, include_str!("pointers.txt")).map_err(|it| it.to_string())?;
    let program = folder.join("pointers");
    let mut clang = tools::clang(options.target);
    clang
        .arg(&source)
        .arg(tools::object(&module, level, &options)?);
    clang.arg(runtimes.get(options.target, false)?);
    tools::run(clang.arg("-o").arg(&program))?;
    tools::run(Command::new(&program).arg(&answers)).map(|_| ())
}

/// LLVM stops at a `pshufb` for a processor that it takes to have none, so it has to agree with us on who has one.
fn shuffles(folder: &Path) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let mir = "fn t::f(_0: non_null, _1: non_null) -> u32 {
        term t0 = simd [u8; 16] let _2: t0 let _3: t0
        _2 = load *(_0: t0) _3 = load *(_1: t0) _2 = vector swizzle _2, _3 store *(_0: t0) = _2 return 0:u32 }";
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    let all = [
        ("x86-64-v2", ""),
        ("core2", ""),
        ("haswell", ""),
        ("skylake", ""),
        ("znver4", ""),
        ("", "+ssse3"),
        ("x86-64", "+avx2"),
        ("haswell", "-ssse3,+avx"),
    ];
    for (index, (cpu, features)) in all.into_iter().enumerate() {
        let options = Options {
            target: Target::LinuxX64,
            cpu: cpu.into(),
            features: features.into(),
            ..Options::default()
        };
        let text = kit::translate(mir, &request, &options)?;
        if !text.contains("@llvm.x86.ssse3.pshuf.b.128(") {
            return Err(format!("`{cpu}` with `{features}` has no `pshufb`"));
        }
        let module = folder.join(format!("module{index}.ll"));
        std::fs::write(&module, text).map_err(|it| it.to_string())?;
        tools::object(&module, 3, &options)?;
    }
    Ok(" (only compiled)".into())
}
