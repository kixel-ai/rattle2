//! Compares our objects with the answers of Rattle's interpreter, which `just mir` wrote, by the tests of `generated/`.
//!
//! `just ci` runs the part `gate`, and `just llvm` all of them, in a shell with the pinned LLVM. Other arguments pick parts and
//! crates: `answers`, `sanitizers` and `targets`, and `spike` or any other. `c` is the part of the gate where C calls us and we call
//! C, and by itself it takes seconds.

#[allow(dead_code, reason = "`emit.rs` uses the rest")]
mod kit;

use kit::replay::{self, SUBJECTS, Subject};
use kit::{Crate, caller, cases, tools};
use mir2llvm::library::{self, Library};
use mir2llvm::{Binding, Facts, Mistake, Options, Request, Target};
use rattle_ir::{interface, proof};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

/// A crate whose tests are built, and wait for an object of ours.
struct Replay {
    subject: &'static Subject,
    own: Crate,
    exports: Vec<String>,
    /// Their programs, each after its place in the subject's.
    tests: Vec<(usize, PathBuf)>,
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
    let parts = ["gate", "c", "answers", "sanitizers", "targets"];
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
    if words == ["c"] {
        // It has none of them.
        picked.clear();
    }
    let folder = root.join(".tmp/mir2llvm");
    let replays = prepare(root, &folder, &picked)?;
    let mut jobs: Vec<Job> = Vec::new();
    if has(&parts, "c") || has(&parts, "gate") {
        jobs.extend(foreign(root));
    }
    if has(&parts, "gate") {
        jobs.extend(gate(&replays));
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
    run_all(&folder, jobs)
}

/// Writes and builds the packages. Each links to a library whose functions do nothing, in whose place the variants go.
fn prepare(root: &Path, folder: &Path, picked: &[&'static Subject]) -> Result<Vec<Replay>> {
    let mut replays = Vec::new();
    if picked.is_empty() {
        return Ok(replays);
    }
    for &subject in picked {
        let mut own = Crate::read(&root.join("rattle").join(subject.name))?;
        // Rust's modules can't stand in here, and Rattle's own crates give the same answers.
        own.stand_ins.clear();
        let package = folder.join(subject.name);
        let exports = replay::write(&own, subject, root, &package)?;
        let library = package.join("lib");
        std::fs::create_dir_all(&library).map_err(|it| it.to_string())?;
        stub(&exports, &library)?;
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

/// What `just ci` runs. Each crate is run without optimizations, where the program tests each fact and AddressSanitizer looks at
/// each access and for leaks, and most also at `-O3`, where LLVM is told the facts.
fn gate(replays: &[Replay]) -> Vec<Job<'_>> {
    let mut jobs = vec![Job {
        name: "small".into(),
        run: Box::new(|folder| small(folder, None).map(|_| String::new())),
    }];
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
    jobs.extend(mistakes(replays));
    jobs
}

/// What C and we have to say to each other: random functions on every target, and a library that a C program calls.
fn foreign(root: &Path) -> Vec<Job<'_>> {
    let all = || Variant::new("all", 3, Facts::ALL);
    let mut jobs = vec![Job {
        name: "crossings".into(),
        run: Box::new(|folder| crossings(folder, None)),
    }];
    for variant in [tested(), all()] {
        jobs.push(Job {
            name: format!("c_abi-{}", variant.name),
            run: Box::new(move |folder| linked(root, folder, &variant, |_| ())),
        });
    }
    jobs.push(seen("crossings-OtherRules", "in another way", |folder| {
        crossings(folder, Some(Mistake::OtherRules))
    }));
    // How UndefinedBehaviorSanitizer stops the C that gets a length for an address, as that isn't aligned.
    let trap = match cfg!(target_arch = "x86_64") {
        true => "SIGILL",
        false => "SIGTRAP",
    };
    for (mistake, message) in [
        (Mistake::SwappedSlice, trap),
        (Mistake::WrongSymbol, "It lacks: c_abi_crowded"),
        (Mistake::NotHidden, "mir2llvm_abort"),
    ] {
        let mut variant = tested();
        variant.options.mistake = Some(mistake);
        jobs.push(seen(
            &format!("c_abi-{mistake:?}"),
            message,
            move |folder| linked(root, folder, &variant, |_| ()),
        ));
    }
    // Nothing of ours can know that C has no such function, but the linker does.
    jobs.push(seen(
        "c_abi-no-such-import",
        "c_abi_second",
        move |folder| {
            linked(root, folder, &all(), |it| {
                it.imports
                    .insert("c_abi_raw::first".into(), "c_abi_second".into());
            })
        },
    ));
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

/// Makes the libraries of `c_abi_models`, and has a C program make the recorded calls through each.
fn linked(
    root: &Path,
    folder: &Path,
    variant: &Variant,
    changes: impl Fn(&mut Binding),
) -> Result<String> {
    let own = root.join("rattle/c_abi_models");
    let (mut binding, sources) = kit::binding(&own)?;
    let interface = interface::parse("c_abi_models", &proof::interface(&own)?)?;
    library::check_axioms(&own, &binding, &interface)?;
    changes(&mut binding);
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    let options = &variant.options;
    let library = Library {
        name: "c_abi",
        modules: vec![mir2llvm::translate(&proof::mir(&own)?, &request, options)?],
        sources,
        exports: binding.exports.values().cloned().collect(),
        level: variant.level,
        limit: tools::LIMIT,
    };
    let built = library.build(options, folder)?;
    let calls = proof::read(&own.join("mir/calls.txt"))?;
    let (text, count) = caller::program(&interface, &binding, &calls)?;
    let source = folder.join("calls.c");
    std::fs::write(&source, text).map_err(|it| it.to_string())?;
    for (kind, library) in [("shared", &built.shared), ("static", &built.archive)] {
        let program = folder.join(kind);
        let mut clang = tools::clang(options.target);
        clang.args(["-std=c23", "-O1", "-Wall", "-Wextra", "-Werror"]);
        clang.arg(&source).arg(library).arg("-lm");
        clang.arg(format!("-Wl,-rpath,{}", folder.display()));
        if options.is_sanitized {
            let sanitizer = PathBuf::from(tools::address_sanitizer()?);
            let sanitizer = sanitizer.parent().ok_or("it is in no folder")?;
            clang.args(["-fsanitize=address", "-shared-libasan"]);
            clang.arg(format!("-Wl,-rpath,{}", sanitizer.display()));
        }
        tools::run(clang.arg("-o").arg(&program))?;
        tools::run(&mut Command::new(&program)).map_err(|it| format!("{kind}: {it}"))?;
    }
    Ok(format!(" ({count} calls)"))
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

/// How many random functions cross to C and back.
const CROSSINGS: usize = 400;

/// Compares how our functions are called with what `clang` makes of the same C, on each target, and runs them here.
fn crossings(folder: &Path, mistake: Option<Mistake>) -> Result<String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let cases = cases::Cases::new(1, CROSSINGS);
    let (mir, interface, binding) = (cases.mir(), cases.interface(), cases.binding());
    let source = folder.join("cases.c");
    std::fs::write(&source, cases.c()).map_err(|it| it.to_string())?;
    let translate = |options: &Options| {
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        mir2llvm::translate(&mir, &request, options)
    };
    let mut wrong = Vec::new();
    for target in Target::ALL {
        let options = Options {
            target,
            mistake,
            ..Options::default()
        };
        let ours = cases::signatures(&translate(&options)?);
        let mut clang = tools::clang(target);
        clang.args(["-std=c23", "-S", "-emit-llvm", "-O0", "-o", "-"]);
        let theirs = cases::signatures(&tools::run(clang.arg(&source))?);
        if ours.len() != 2 * cases.count() || !ours.keys().eq(theirs.keys()) {
            return Err(format!("{} has other functions", kit::name(target)));
        }
        for (name, own) in &ours {
            if !cases::are_same(target, own, &theirs[name]) {
                let theirs = theirs[name].join(", ");
                let own = own.join(", ");
                wrong.push(format!(
                    "{} {name}:\n  {own}\n  {theirs}",
                    kit::name(target)
                ));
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
        clang.arg(tools::runtime(
            folder,
            options.target,
            options.is_sanitized,
        )?);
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
fn small(folder: &Path, mistake: Option<Mistake>) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    let options = Options {
        target: tools::host(),
        facts: Facts::ALL,
        mistake,
        ..Options::default()
    };
    let exports = ["small::exclusive", "small::steps"].map(String::from);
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

/// Each mistake, in a small crate whose tests see it, in one of the variants that the gate has, and what the failure says.
fn mistakes(replays: &[Replay]) -> Vec<Job<'_>> {
    let told = || Variant::new("all", 3, Facts::ALL);
    let differs = "assertion `left == right` failed";
    let all = [
        (
            Mistake::LessOrEqual,
            "spike",
            tested(),
            "a fact doesn't hold",
        ),
        (Mistake::Bounds, "spike", tested(), "buffer-overflow"),
        (Mistake::FieldOffset, "varint", tested(), differs),
        (Mistake::ShortRange, "varint", told(), differs),
        (Mistake::LaneOrder, "h264_transform", tested(), differs),
        (Mistake::ExactDivision, "h264_transform", told(), differs),
        (Mistake::SignedWrap, "boundary", told(), differs),
        (Mistake::Leak, "boundary", tested(), "LeakSanitizer"),
    ];
    let mut jobs = vec![Job {
        name: "small-NoAlias".into(),
        run: Box::new(|folder| match small(folder, Some(Mistake::NoAlias)) {
            Err(error) if error.contains("exit status: 2") => Ok(" (seen)".into()),
            outcome => Err(format!("no test sees it: {outcome:?}")),
        }),
    }];
    for (mistake, name, mut variant, message) in all {
        let Some(it) = replays.iter().find(|it| it.subject.name == name) else {
            continue;
        };
        variant.options.mistake = Some(mistake);
        jobs.push(Job {
            name: format!("{name}-{mistake:?}"),
            run: Box::new(move |folder| match replay(it, &variant, folder) {
                Err(error) if error.contains(message) => Ok(" (seen)".into()),
                Err(error) => Err(format!("it failed for another reason: {error}")),
                Ok(()) => Err("no test sees it".into()),
            }),
        });
    }
    jobs
}
