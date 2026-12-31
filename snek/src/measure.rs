//! `snek bench`: measure native and hosted executables against the interpreter's answers.

use crate::measure_core::go;
use crate::repo::Tree;
#[cfg(feature = "rs")]
use crate::rs;
use crate::store::{Store, Trust};
use crate::{Host, drive};
use crate::{O3Options, Selection};
use anyhow::{Context, Result, bail, ensure};
use clap::Args;
use serde::Serialize;
use snek::Digest;
use snek::answers;
use snek::bench::{self, Cost, Measured, Programs};
use snek::cases;
use snek::manifest::module_name;
use snek::plan::{Kind, MEASURED, Mode, Plan, StepId};
use snek::session::{Found, Policy};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[cfg(test)]
mod test;

/// As much as rustc optimizes, in one unit, so that it sees through the same calls as Rattle does.
const FLAGS: [&str; 5] = [
    "--edition=2024",
    "-Awarnings",
    "-Copt-level=3",
    "-Ccodegen-units=1",
    "-Clto=fat",
];

#[derive(Args)]
pub struct Bench {
    /// Build the benchmark with tested mir2llvm, including the base commit
    #[arg(long, conflicts_with = "compare_rs")]
    pub hosted: bool,
    /// All programs that we translate, without one
    #[arg(value_name = "CRATE")]
    crates: Vec<String>,
    /// Compare them with those of this commit, which Rattle compiles the same way
    #[arg(long, value_name = "COMMIT")]
    base: Option<String>,
    /// Also build the same programs with `snek rs` and rustc, and say how Rattle's compiler compares with LLVM
    #[arg(long, conflicts_with = "base")]
    compare_rs: bool,
    /// Take the CPU time of all their threads on this host instead, which moves with its load
    #[arg(long)]
    wall: bool,
    /// Print everything as JSON
    #[arg(long)]
    pub json: bool,
    /// Print functions that Rattle's O3 optimizer declines
    #[arg(long)]
    pub notes: bool,
    /// Refuse Rattle's O3 fallback path
    #[arg(long)]
    pub no_fallback: bool,
}

/// What a cost is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Instructions,
    /// Of all threads together, for user and system.
    CpuNanoseconds,
}

impl Unit {
    pub fn word(self) -> &'static str {
        match self {
            Unit::Instructions => "instructions",
            Unit::CpuNanoseconds => "CPU ns",
        }
    }
}

/// One function that the interpreter runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Entry {
    path: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    hosted: bool,
    /// One pass over the recorded inputs.
    #[serde(flatten)]
    cost: Cost,
    /// The same of the commit, unless it lacks the function.
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<Cost>,
    /// Whether the commit gave other answers, so that it did other work.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    base_answers_differ: bool,
}

/// What one compiler makes of the programs. It says nothing of another's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Table {
    entries: Vec<Entry>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    unit: Unit,
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<String>,
    rattle_native: Table,
    #[serde(skip_serializing_if = "Option::is_none")]
    snek_rs_rustc: Option<Table>,
    /// The geometric mean over all entries of what native costs, divided by what LLVM costs.
    #[serde(skip_serializing_if = "Option::is_none")]
    native_to_llvm: Option<f64>,
    /// The executable backend used for the primary measurements.
    backend: &'static str,
}

/// A program of this checkout that Rattle can build and count.
struct Program {
    folder: String,
    entries: Vec<String>,
    /// The inputs of each.
    cases: Vec<Digest>,
    /// What the driver prints for each entry, from the interpreter's answers.
    totals: Vec<u64>,
    /// How Rattle built it here.
    native: Digest,
    hosted: bool,
    other: Option<Other>,
}

/// The same program from LLVM, or from a commit's sources.
struct Other {
    program: Digest,
    /// Whether Rattle's compiler built it.
    is_native: bool,
    /// Whether this is the selected base commit rather than an LLVM comparison.
    is_base: bool,
    /// Which entries it has.
    has: Vec<bool>,
}

impl Other {
    fn lacks(&self) -> impl Iterator<Item = usize> {
        let all = self.has.iter().enumerate();
        all.filter_map(|(index, has)| (!has).then_some(index))
    }
}

/// Which entries of a folder's program to build, by their numbers.
type Wanted = Vec<(String, Vec<Option<String>>)>;

pub fn run(host: &Host, words: &Bench) -> Result<Report> {
    let mut wanted = Wanted::new();
    for folder in crate::programs(&host.manifest, &words.crates)? {
        let rs = host.manifest.rs(&folder).context("it is a program")?;
        let entries: Vec<_> = rs.interpreted.iter().cloned().map(Some).collect();
        if !entries.is_empty() {
            wanted.push((folder, entries));
        } else if !words.crates.is_empty() {
            bail!(
                "{}/snek.toml has nothing `interpreted`, so there is nothing to run",
                host.repo.path(&folder)
            );
        }
    }
    ensure!(
        !words.compare_rs || !wanted.iter().any(|(folder, _)| host.hosted_for(folder)),
        "--compare-rs requires native Rattle benchmarks"
    );
    ensure!(
        !(words.notes || words.no_fallback)
            || !wanted.iter().any(|(folder, _)| host.hosted_for(folder)),
        "--notes and --no-fallback apply only to Rattle's x86-64 -O3 backend, not hosted mir2llvm"
    );
    let valgrind = (!words.wall).then(valgrind).transpose()?;
    let rustc = words.compare_rs.then(rustc).transpose()?;
    let mut programs = Vec::new();
    let built = build(
        host,
        &wanted,
        words.compare_rs,
        O3Options {
            notes: words.notes,
            no_fallback: words.no_fallback,
        },
    )?;
    for ((folder, _), built) in wanted.iter().zip(&built) {
        programs.push(program(host, folder, built.native)?);
    }
    if let Some(rustc) = &rustc {
        let mirs = programs.iter().zip(&built);
        let mirs = mirs.filter_map(|(it, built)| Some((entry(&it.folder), built.mir?)));
        let mirs: Vec<_> = mirs.collect();
        let compile = |it: &(String, Digest)| compile(&host.store, rustc, it.1, &it.0);
        for (it, compiled) in
            programs
                .iter_mut()
                .zip(at_once(&mirs, compile, crate::jobs::bounded(drive::JOBS)?))
        {
            it.other = Some(Other {
                program: compiled?,
                is_native: false,
                is_base: false,
                has: vec![true; it.entries.len()],
            });
        }
    }
    let mut base = None;
    if let Some(commit) = &words.base {
        let tree = Tree::of(&host.repo, Tree::commit(&host.repo, commit)?)?;
        at_base(&tree, &host.store, &mut programs, words.hosted)
            .with_context(|| format!("can't build {}, the commit to compare with", tree.commit))?;
        base = Some(tree.commit.clone());
    }
    let measured = measure(host, &programs, valgrind.as_deref())?;
    let unit = match valgrind {
        Some(_) => Unit::Instructions,
        None => Unit::CpuNanoseconds,
    };
    report(unit, base, &programs, &measured)
}

/// The function that the driver adds to the crate in this folder.
fn entry(folder: &str) -> String {
    format!("{}::{}", module_name(folder), bench::ENTRY)
}

fn program(host: &Host, folder: &str, native: Digest) -> Result<Program> {
    let rs = host.manifest.rs(folder).context("it is a program")?;
    let recorded = host.repo.cases(folder)?;
    let (mut cases, mut totals) = (Vec::new(), Vec::new());
    for path in &rs.interpreted {
        let function = answers::short(path);
        let own = recorded.iter().filter(|it| it.function == function);
        let answers: Option<Vec<_>> = own.map(|it| it.answer.clone()).collect();
        let answers = answers.filter(|it| !it.is_empty());
        let answers = answers.with_context(|| {
            format!(
                "{} hasn't an answer for each input of {function}",
                host.repo.path(folder)
            )
        })?;
        totals.push(bench::total(&answers.join("\n"))?);
        cases.push(
            host.store
                .add_bytes(cases::inputs(&recorded, function).as_bytes())?,
        );
    }
    Ok(Program {
        folder: folder.to_owned(),
        entries: rs.interpreted.clone(),
        cases,
        totals,
        native,
        hosted: host.hosted_for(folder),
        other: None,
    })
}

struct Built {
    native: Digest,
    mir: Option<Digest>,
}

/// Compiles each program with our `main`, and gives the MIR of what that runs too.
fn build(host: &Host, wanted: &Wanted, has_mir: bool, o3: O3Options) -> Result<Vec<Built>> {
    let (allocator, allocator_digest, cgus) =
        crate::hosted_codegen_config(wanted.iter().any(|(folder, _)| host.hosted_for(folder)))?;
    let (mut known, mut plan, mut names) = (
        BTreeMap::new(),
        Plan::new()
            .hosted_codegen(allocator, allocator_digest, cgus)
            .o3_options(o3.notes, o3.no_fallback),
        BTreeMap::new(),
    );
    for (folder, entries) in wanted {
        let mut crates = host.read(&host.chain(folder)?, &mut known)?;
        names.extend(
            crates
                .iter()
                .map(|it| (it.name().to_owned(), it.folder.clone())),
        );
        let last = crates.last_mut().context("a chain has a crate")?;
        let main = last
            .files
            .get_mut("src/main.rt")
            .context("it has no src/main.rt")?;
        let source = fs::read_to_string(host.store.file(*main)?)?;
        let source = bench::driver(&source, &module_name(folder), entries)
            .with_context(|| format!("can't measure {}", host.repo.path(folder)))?;
        *main = host.store.add_bytes(source.as_bytes())?;
        let hosted = host.hosted_for(folder);
        plan = plan.for_hosted(hosted);
        let mut add = |mode| plan.add(&crates, &mode, &host.logic, &host.tools, None);
        if hosted {
            add(Mode::Entry {
                path: format!("{}::main", module_name(folder)),
            })?;
        } else {
            add(Mode::Unproved)?;
        }
        if has_mir && !hosted {
            add(Mode::Entry {
                path: entry(folder),
            })?;
        }
    }
    let made = go(host, &plan, host.budget(), &names, o3.notes)?;
    let find = |folder: &str, kind: Kind| {
        let is_it = |it: &(StepId, &snek::plan::Step)| {
            it.1.kind == kind
                && it.1.crate_name == module_name(folder)
                && (!host.hosted_for(folder)
                    || kind != Kind::Build
                    || it.1.command.first().map(String::as_str) == Some(snek::plan::HOSTED_BUILD))
        };
        let step = plan.steps().find(is_it)?.0;
        made.get(&step)?.values().next().copied()
    };
    let built = wanted.iter().map(|(it, _)| {
        Some(Built {
            native: find(it, Kind::Build)?,
            mir: find(it, Kind::Entry),
        })
    });
    built
        .collect::<Option<_>>()
        .context("a step that passed has an output")
}

/// Compiles the programs that the commit has too, with its own sources and its own Rattle.
fn at_base(
    tree: &Tree,
    store: &Store,
    programs: &mut [Program],
    hosted_requested: bool,
) -> Result<()> {
    let host = Host::with(
        tree.repo()?,
        Policy::Reuse,
        &Selection::default(),
        false,
        hosted_requested,
    )?;
    let mut shared = Vec::new();
    let mut wanted = Wanted::new();
    for it in programs {
        let known = host
            .manifest
            .rs(&it.folder)
            .map(|it| it.interpreted.as_slice());
        let known = known.unwrap_or_default();
        let entries = it
            .entries
            .iter()
            .map(|it| Some(it.clone()).filter(|it| known.contains(it)));
        let entries: Vec<_> = entries.collect();
        if entries.iter().any(Option::is_some) {
            ensure!(
                host.hosted_for(&it.folder) == it.hosted,
                "the base of {} uses a different backend, pass --hosted to benchmark both with mir2llvm",
                it.folder
            );
            wanted.push((it.folder.clone(), entries));
            shared.push(it);
        }
    }
    let built = build(&host, &wanted, false, O3Options::default())?;
    for ((it, (_, entries)), built) in shared.into_iter().zip(wanted).zip(built) {
        // Its folder in the shared cache goes with that run, and this one still needs the file.
        let program = fs::read(host.store.file(built.native)?)?;
        it.other = Some(Other {
            program: store.add_bytes(&program)?,
            is_native: !it.hosted,
            is_base: true,
            has: entries.iter().map(Option::is_some).collect(),
        });
    }
    Ok(())
}

/// The `valgrind` on the path, which has to be Nix's for the sandbox to see it.
fn valgrind() -> Result<String> {
    let path = on_path("valgrind").filter(|it| it.starts_with("/nix/store"));
    let path = path.context(
        "no `valgrind` of Nix's is on the PATH, so use `just bench`, or `nix develop .#bench`",
    )?;
    Ok(path
        .to_str()
        .context("a path of Nix's is UTF-8")?
        .to_owned())
}

fn on_path(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths).find_map(|it| fs::canonicalize(it.join(name)).ok())
}

/// Which rustc this is.
fn rustc() -> Result<String> {
    crate::repo::output(Command::new("rustc").arg("-vV"))
}

/// Does this for each, a few at a time, and gives what came of them in the same order.
fn at_once<T: Sync, U: Send>(
    all: &[T],
    act: impl Fn(&T) -> Result<U> + Sync,
    worker_count: usize,
) -> Vec<Result<U>> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(it) = all.get(index) else {
                return done;
            };
            done.push((index, act(it)));
        }
    };
    let mut done: Vec<_> = thread::scope(|scope| {
        let workers: Vec<_> = (0..worker_count).map(|_| scope.spawn(work)).collect();
        let ended = workers.into_iter().map(|it| it.join());
        ended
            .flat_map(|it| it.unwrap_or_else(|it| std::panic::resume_unwind(it)))
            .collect()
    });
    done.sort_by_key(|it| it.0);
    done.into_iter().map(|it| it.1).collect()
}

/// Compiles the Rust that `snek rs` makes of this function.
fn compile(store: &Store, rustc: &str, mir: Digest, entry: &str) -> Result<Digest> {
    #[cfg(feature = "rs")]
    {
        const PROGRAM: &str = "program";
        let mir = fs::read(store.file(mir)?)?;
        let files = rs::program(&mir, entry).with_context(|| format!("can't translate {entry}"))?;
        let parts = files.iter().flat_map(|(name, text)| [*name, text.as_str()]);
        let key = parts.chain(FLAGS).chain(["snek rs bench", rustc]);
        let key = Digest::of_parts(key.map(str::as_bytes));
        if let Found::Whole(it) = store.look(key, Trust::Bytes)
            && let Some(digest) = it.get(PROGRAM)
        {
            return Ok(*digest);
        }
        let folder = tempfile::tempdir()?;
        for (name, text) in &files {
            fs::write(folder.path().join(name), text)?;
        }
        let mut command = Command::new("rustc");
        command.args(FLAGS).args(["-o", PROGRAM, "main.rs"]);
        crate::repo::output(command.current_dir(folder.path()))
            .with_context(|| format!("can't compile the Rust of {entry}"))?;
        let digest = store.add_bytes(&fs::read(folder.path().join(PROGRAM))?)?;
        store.keep(
            key,
            &format!("{entry}.rustc"),
            &[(PROGRAM.to_owned(), digest)].into(),
        )?;
        Ok(digest)
    }
    #[cfg(not(feature = "rs"))]
    {
        let _ = (store, rustc, mir, entry);
        bail!("snek was built without the rs feature, so benchmarking is unavailable")
    }
}

/// Of each program, what each entry costs in its native build and in the other one.
fn measure(
    host: &Host,
    programs: &[Program],
    valgrind: Option<&str>,
) -> Result<Vec<Vec<Measured>>> {
    let (mut plan, mut asked) = (Plan::new(), Vec::new());
    for it in programs {
        let own = [(it.native, !it.hosted)];
        let other = it.other.iter().map(|it| (it.program, it.is_native));
        let of = |programs| Programs {
            crate_name: module_name(&it.folder),
            programs,
            cases: it.cases.clone(),
            lacks: it.other.iter().flat_map(Other::lacks).collect(),
        };
        let builds = own.into_iter().chain(other);
        asked.push(match valgrind {
            Some(valgrind) => {
                let mut steps = Vec::new();
                for (mut program, is_native) in builds {
                    if is_native {
                        let grown = bench::grown(&fs::read(host.store.file(program)?)?)?;
                        program = host.store.add_bytes(&grown)?;
                    }
                    steps.push(plan.count(&of(vec![program]), valgrind));
                }
                steps
            }
            None => vec![plan.time(&of(builds.map(|it| it.0).collect()))],
        });
    }
    // While one program is timed, no other of ours takes the processor.
    let jobs = if valgrind.is_some() { host.budget() } else { 1 };
    let made = go(host, &plan, jobs, &BTreeMap::new(), false)?;
    let read = |steps: &Vec<StepId>| {
        let mut all = Vec::new();
        for (index, step) in steps.iter().enumerate() {
            let digest = made.get(step).and_then(|it| it.get(MEASURED));
            let path = host.store.file(*digest.context("a count has an output")?)?;
            for mut it in bench::measured(&fs::read_to_string(path)?)? {
                // A program that is counted by itself is the first of its step.
                it.program = it.program.max(index);
                all.push(it);
            }
        }
        Ok(all)
    };
    asked.iter().map(read).collect()
}

fn report(
    unit: Unit,
    base: Option<String>,
    programs: &[Program],
    measured: &[Vec<Measured>],
) -> Result<Report> {
    let (mut native, mut llvm) = (Vec::new(), Vec::new());
    for (program, measured) in programs.iter().zip(measured) {
        for (index, path) in program.entries.iter().enumerate() {
            let find = |of: usize| {
                measured
                    .iter()
                    .find(|it| (it.program, it.entry) == (of, index))
            };
            let own = find(0).with_context(|| format!("nothing measured {path}"))?;
            let total = program.totals.get(index);
            ensure!(
                total == Some(&own.total),
                "the benchmark gives other answers for {path} than Rattle's interpreter, which `snek prove --write {}` asks again",
                module_name(&program.folder)
            );
            let other = program.other.as_ref();
            let other = other
                .filter(|it| it.has.get(index) == Some(&true))
                .and_then(|it| Some((it.is_base, it.is_native, find(1)?)));
            let mut entry = Entry {
                path: path.clone(),
                hosted: program.hosted,
                cost: own.cost,
                base: None,
                base_answers_differ: false,
            };
            match other {
                Some((true, _, base)) => {
                    entry.base = Some(base.cost);
                    entry.base_answers_differ = base.total != own.total;
                }
                Some((false, _, it)) => {
                    ensure!(
                        it.total == own.total,
                        "LLVM's binary gives other answers for {path} than Rattle's"
                    );
                    llvm.push(Entry {
                        cost: it.cost,
                        ..entry.clone()
                    });
                }
                None => {}
            }
            native.push(entry);
        }
    }
    let native_to_llvm = (!llvm.is_empty()).then(|| {
        let pairs = native
            .iter()
            .zip(&llvm)
            .map(|(a, b)| (a.cost.cost, b.cost.cost));
        mean_ratio(pairs)
    });
    Ok(Report {
        unit,
        base,
        rattle_native: Table { entries: native },
        native_to_llvm: native_to_llvm.transpose()?,
        snek_rs_rustc: (!llvm.is_empty()).then_some(Table { entries: llvm }),
        backend: if programs.iter().all(|it| !it.hosted) {
            "rattle-native"
        } else if programs.iter().all(|it| it.hosted) {
            "mir2llvm"
        } else {
            "mixed"
        },
    })
}

/// The geometric mean of the first of each pair divided by the second.
pub fn mean_ratio(pairs: impl Iterator<Item = (u64, u64)>) -> Result<f64> {
    let (mut sum, mut count) = (0.0, 0.0);
    for (above, below) in pairs {
        ensure!(
            above > 0 && below > 0,
            "an entry costs nothing, so there is no ratio"
        );
        sum += (above as f64 / below as f64).ln();
        count += 1.0;
    }
    ensure!(count > 0.0, "there is nothing to compare");
    Ok((sum / count).exp())
}

impl Report {
    /// The tables for people, each with one compiler.
    pub fn text(&self) -> Result<String> {
        let mut text = String::new();
        for (hosted, title) in [(false, "Rattle-native"), (true, "tested (mir2llvm)")] {
            let mut entries = self
                .rattle_native
                .entries
                .iter()
                .filter(|entry| entry.hosted == hosted)
                .peekable();
            if entries.peek().is_some() {
                text.push_str(&self.table(title, entries)?);
            }
        }
        if let (Some(llvm), Some(ratio)) = (&self.snek_rs_rustc, self.native_to_llvm) {
            write!(
                text,
                "\n{}",
                self.table("`snek rs` → `rustc`", llvm.entries.iter())?
            )?;
            writeln!(
                text,
                "\nRattle-native / LLVM: {ratio:.2}, the geometric mean of {} entries. Above 1, Rattle-native is slower",
                llvm.entries.len()
            )?;
        }
        Ok(text)
    }

    fn table<'a>(&self, title: &str, entries: impl Iterator<Item = &'a Entry>) -> Result<String> {
        let unit = self.unit.word();
        let mut text = format!("{title}: {unit} of one pass over the recorded inputs");
        let has_clock = self.unit == Unit::CpuNanoseconds;
        let mut pairs = Vec::new();
        let mut rows = Vec::new();
        if let Some(base) = &self.base {
            writeln!(text, ", against {base:.12}")?;
            rows.push(row(
                ["entry", "base", "now", "change"],
                ["base", "now"],
                has_clock,
            ));
            for it in entries {
                let change = match (it.base_answers_differ, &it.base) {
                    (true, _) => "other answers".to_owned(),
                    (false, base) => change(it.cost, base.as_ref()),
                };
                let base = it.base.filter(|_| !it.base_answers_differ);
                pairs.extend(base.map(|base| (it.cost.cost, base.cost)));
                let mut row = vec![
                    it.path.clone(),
                    shown(it.base),
                    grouped(it.cost.cost),
                    change,
                ];
                row.extend(clock([it.base, Some(it.cost)], has_clock));
                rows.push(row);
            }
        } else {
            text.push('\n');
            rows.push(row(["entry", unit], ["ns"], has_clock));
            for it in entries {
                let mut row = vec![it.path.clone(), grouped(it.cost.cost)];
                row.extend(clock([Some(it.cost)], has_clock));
                rows.push(row);
            }
        }
        text.push_str(&columns(&rows));
        if !pairs.is_empty() {
            let ratio = mean_ratio(pairs.iter().copied())?;
            writeln!(
                text,
                "now / base: {ratio:.3}, the geometric mean of {} entries",
                pairs.len()
            )?;
        }
        Ok(text)
    }
}

/// The head of a table. What only the clock says comes last, and nothing is ranked by it.
pub fn row<const N: usize, const M: usize>(
    head: [&str; N],
    elapsed: [&str; M],
    has_clock: bool,
) -> Vec<String> {
    let elapsed = elapsed.iter().filter(|_| has_clock);
    let elapsed = elapsed.map(|it| format!("elapsed: {it}"));
    head.iter()
        .map(|it| (*it).to_owned())
        .chain(elapsed)
        .collect()
}

/// What the clock says of these, if they were timed.
pub fn clock<const N: usize>(
    of: [Option<Cost>; N],
    has_clock: bool,
) -> impl Iterator<Item = String> {
    let elapsed = of.into_iter().filter(move |_| has_clock);
    elapsed.map(|it| {
        let elapsed = it.and_then(|it| it.elapsed);
        elapsed.map_or_else(|| "-".to_owned(), grouped)
    })
}

/// A cost in a table.
pub fn shown(cost: Option<Cost>) -> String {
    cost.map_or_else(|| "-".to_owned(), |it| grouped(it.cost))
}

/// The first column to the left and the others to the right, each as wide as it has to be.
pub fn columns(rows: &[Vec<String>]) -> String {
    let width = |at: usize| {
        let cells = rows.iter().filter_map(|it| it.get(at));
        cells.map(|it| it.chars().count()).max().unwrap_or_default()
    };
    let mut text = String::new();
    for row in rows {
        let mut line = String::new();
        for (at, cell) in row.iter().enumerate() {
            let width = width(at);
            line.push_str(&match at {
                0 => format!("{cell:width$}"),
                _ => format!("  {cell:>width$}"),
            });
        }
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

/// By how much a cost changed.
pub fn change(now: Cost, before: Option<&Cost>) -> String {
    match before.map(|it| it.cost) {
        None => "new".to_owned(),
        Some(before) if before == now.cost => "same".to_owned(),
        Some(0) => "from 0".to_owned(),
        Some(before) => format!("{:+.1}%", (now.cost as f64 / before as f64 - 1.0) * 100.0),
    }
}

/// With a comma after each three digits, from the right.
pub fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && digits.len().saturating_sub(index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}
