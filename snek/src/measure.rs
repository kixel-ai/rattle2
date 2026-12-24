//! `snek bench`: how fast Rattle's own x86-64 binary of each program is, against a commit's or against LLVM's.

use crate::repo::Repo;
use crate::store::Store;
use crate::{Host, drive, rs};
use anyhow::{Context, Result, bail, ensure};
use clap::Args;
use serde::Serialize;
use snek::Digest;
use snek::bench::{self, Measured, Programs};
use snek::manifest::name_of;
use snek::plan::{Kind, MEASURED, Mode, Plan, StepId};
use snek::session::{Found, Outputs, Policy, Session, State};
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
    /// All programs that we translate, without one
    #[arg(value_name = "CRATE")]
    crates: Vec<String>,
    /// Compare them with those of this commit, which Rattle compiles the same way
    #[arg(long, value_name = "COMMIT")]
    base: Option<String>,
    /// Also build the same programs with `snek rs` and rustc, and say how Rattle's compiler compares with LLVM
    #[arg(long, conflicts_with = "base")]
    compare_rs: bool,
    /// Time them on this host instead, which moves with its load
    #[arg(long)]
    wall: bool,
    /// Print everything as JSON
    #[arg(long)]
    pub json: bool,
}

/// What a cost is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Unit {
    Instructions,
    Nanoseconds,
}

impl Unit {
    fn word(self) -> &'static str {
        match self {
            Unit::Instructions => "instructions",
            Unit::Nanoseconds => "ns",
        }
    }
}

/// One function that the interpreter runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Entry {
    path: String,
    /// One pass over the recorded inputs.
    cost: u64,
    /// The same of the commit, unless it lacks the function.
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<u64>,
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
}

/// A program of this checkout that Rattle can build and count.
struct Program {
    folder: String,
    entries: Vec<String>,
    cases: Digest,
    /// What the driver prints for each entry, from the interpreter's answers.
    totals: Vec<u64>,
    /// How Rattle built it here.
    native: Digest,
    other: Option<Other>,
}

/// The same program from LLVM, or from a commit's sources.
struct Other {
    program: Digest,
    /// Whether Rattle's compiler built it.
    is_native: bool,
    /// Which entries it has.
    has: Vec<bool>,
}

/// Which entries of a folder's program to build, by their numbers.
type Wanted = Vec<(String, Vec<Option<String>>)>;

pub fn run(host: &Host, words: &Bench) -> Result<Report> {
    let valgrind = (!words.wall).then(valgrind).transpose()?;
    let rustc = words.compare_rs.then(rustc).transpose()?;
    let mut wanted = Wanted::new();
    for folder in crate::programs(&host.manifest, &words.crates)? {
        let rs = host.manifest.rs(&folder).context("it is a program")?;
        let entries: Vec<_> = rs.interpreted.iter().cloned().map(Some).collect();
        if !entries.is_empty() {
            wanted.push((folder, entries));
        } else if !words.crates.is_empty() {
            bail!(
                "rattle/{folder}/snek.toml has nothing `interpreted`, so there is nothing to run"
            );
        }
    }
    let mut programs = Vec::new();
    let built = build(host, &wanted, words.compare_rs)?;
    for ((folder, _), built) in wanted.iter().zip(&built) {
        programs.push(program(host, folder, built.native)?);
    }
    if let Some(rustc) = &rustc {
        let mirs = programs.iter().zip(&built);
        let mirs = mirs.filter_map(|(it, built)| Some((entry(&it.folder), built.mir?)));
        let mirs: Vec<_> = mirs.collect();
        let compile = |it: &(String, Digest)| compile(&host.store, rustc, it.1, &it.0);
        for (it, compiled) in programs.iter_mut().zip(at_once(&mirs, compile)) {
            it.other = Some(Other {
                program: compiled?,
                is_native: false,
                has: vec![true; it.entries.len()],
            });
        }
    }
    let mut base = None;
    if let Some(commit) = &words.base {
        let tree = Tree::of(&host.repo, commit)?;
        at_base(&tree, &host.store, &mut programs)
            .with_context(|| format!("can't build {}, the commit to compare with", tree.commit))?;
        base = Some(tree.commit.clone());
    }
    let measured = measure(host, &programs, valgrind.as_deref())?;
    let unit = match valgrind {
        Some(_) => Unit::Instructions,
        None => Unit::Nanoseconds,
    };
    report(unit, base, &programs, &measured)
}

/// The function that the driver adds to the crate in this folder.
fn entry(folder: &str) -> String {
    format!("{}::{}", name_of(folder), bench::ENTRY)
}

fn program(host: &Host, folder: &str, native: Digest) -> Result<Program> {
    let mir = host.repo.root.join("rattle").join(folder).join("mir");
    let read = |file: &str| {
        let path = mir.join(file);
        fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()))
    };
    let rs = host.manifest.rs(folder).context("it is a program")?;
    let cases = read("cases.txt")?;
    let mut totals = Vec::new();
    for path in &rs.interpreted {
        let file = format!("{}.txt", name_of(&path.replace("::", "/")));
        let answers = read(&file)?;
        ensure!(
            answers.lines().count() == cases.lines().count(),
            "rattle/{folder}/mir/{file} hasn't an answer for each input"
        );
        totals.push(bench::total(&answers)?);
    }
    Ok(Program {
        folder: folder.to_owned(),
        entries: rs.interpreted.clone(),
        cases: host.store.add_bytes(cases.as_bytes())?,
        totals,
        native,
        other: None,
    })
}

struct Built {
    native: Digest,
    mir: Option<Digest>,
}

/// Compiles each program with our `main`, and gives the MIR of what that runs too.
fn build(host: &Host, wanted: &Wanted, has_mir: bool) -> Result<Vec<Built>> {
    let (mut known, mut plan, mut names) = (BTreeMap::new(), Plan::new(), BTreeMap::new());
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
        let source = bench::driver(&source, name_of(folder), entries)
            .with_context(|| format!("can't measure rattle/{folder}"))?;
        *main = host.store.add_bytes(source.as_bytes())?;
        let mut add = |mode| plan.add(&crates, &mode, &host.logic, &host.tools, None);
        add(Mode::Unproved)?;
        if has_mir {
            add(Mode::Entry {
                path: entry(folder),
            })?;
        }
    }
    let made = go(host, &plan, drive::JOBS, &names)?;
    let find = |folder: &str, kind: Kind| {
        let is_it = |it: &(StepId, &snek::plan::Step)| {
            it.1.kind == kind && it.1.crate_name == name_of(folder)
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

/// Runs all steps, and gives what each made, or fails with what the first that failed says.
fn go(
    host: &Host,
    plan: &Plan,
    jobs: usize,
    folders: &BTreeMap<String, String>,
) -> Result<BTreeMap<StepId, Outputs>> {
    let mut session = Session::new(plan, host.toolchain.clone(), Policy::Reuse, jobs);
    let printed = drive::run(
        &mut session,
        &host.repo,
        &host.store,
        &host.sandbox,
        folders,
    );
    let mut made = BTreeMap::new();
    for (id, step) in plan.steps() {
        match session.state(id) {
            State::Reused(it) | State::Passed(it) => {
                made.insert(id, it.clone());
            }
            State::Refused => {
                let text = printed
                    .texts
                    .get(&id)
                    .map(String::as_str)
                    .unwrap_or_default();
                bail!("{} failed:\n{}", step.name(), text.trim_end());
            }
            State::Broken(why) => bail!("{} didn't run: {why}", step.name()),
            _ => {}
        }
    }
    Ok(made)
}

/// The files of a commit, in a folder that goes with this.
struct Tree {
    commit: String,
    folder: tempfile::TempDir,
}

impl Tree {
    fn of(repo: &Repo, commit: &str) -> Result<Self> {
        let git = |words: &[&str]| {
            crate::repo::output(Command::new("git").args(words).current_dir(&repo.root))
        };
        let commit = git(&[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{commit}^{{commit}}"),
        ])?;
        let commit = commit.trim().to_owned();
        let place = repo.root.join(".tmp/snek");
        fs::create_dir_all(&place)?;
        let folder = tempfile::Builder::new().prefix("base-").tempdir_in(place)?;
        let archive = folder.path().join("tree.tar");
        let to = archive
            .to_str()
            .context("the checkout's folder isn't UTF-8")?;
        git(&["archive", "--output", to, &commit])?;
        crate::repo::output(
            Command::new("tar")
                .arg("-xf")
                .arg(&archive)
                .current_dir(folder.path()),
        )?;
        Ok(Tree { commit, folder })
    }
}

/// Compiles the programs that the commit has too, with its own sources and its own Rattle.
fn at_base(tree: &Tree, store: &Store, programs: &mut [Program]) -> Result<()> {
    ensure!(
        tree.folder.path().join("snek.toml").exists(),
        "it is from before each crate had a snek.toml"
    );
    let host = Host::at(Repo {
        root: tree.folder.path().to_owned(),
    })?;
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
            wanted.push((it.folder.clone(), entries));
            shared.push(it);
        }
    }
    let built = build(&host, &wanted, false)?;
    for ((it, (_, entries)), built) in shared.into_iter().zip(wanted).zip(built) {
        // Its folder in the shared cache goes with that run, and this one still needs the file.
        let program = fs::read(host.store.file(built.native)?)?;
        it.other = Some(Other {
            program: store.add_bytes(&program)?,
            is_native: true,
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
fn at_once<T: Sync, U: Send>(all: &[T], act: impl Fn(&T) -> Result<U> + Sync) -> Vec<Result<U>> {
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
        let workers: Vec<_> = (0..drive::JOBS).map(|_| scope.spawn(work)).collect();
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
    const PROGRAM: &str = "program";
    let mir = fs::read_to_string(store.file(mir)?)?;
    let files = rs::program(&mir, entry).with_context(|| format!("can't translate {entry}"))?;
    let parts = files.iter().flat_map(|(name, text)| [*name, text.as_str()]);
    let key = parts.chain(FLAGS).chain(["snek rs bench", rustc]);
    let key = Digest::of_parts(key.map(str::as_bytes));
    if let Found::Whole(it) = store.look(key)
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

/// Of each program, what each entry costs in its native build and in the other one.
fn measure(
    host: &Host,
    programs: &[Program],
    valgrind: Option<&str>,
) -> Result<Vec<Vec<Measured>>> {
    let (mut plan, mut asked) = (Plan::new(), Vec::new());
    for it in programs {
        let own = [(it.native, true)];
        let other = it.other.iter().map(|it| (it.program, it.is_native));
        let of = |programs| Programs {
            crate_name: name_of(&it.folder).to_owned(),
            programs,
            cases: it.cases,
            entries: it.entries.len(),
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
    let jobs = if valgrind.is_some() { drive::JOBS } else { 1 };
    let made = go(host, &plan, jobs, &BTreeMap::new())?;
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
                "Rattle's own binary gives other answers for {path} than its interpreter, which `just mir {}` asks again",
                name_of(&program.folder)
            );
            let other = program.other.as_ref();
            let other = other
                .filter(|it| it.has.get(index) == Some(&true))
                .and_then(|it| Some((it.is_native, find(1)?)));
            let mut entry = Entry {
                path: path.clone(),
                cost: own.cost,
                base: None,
                base_answers_differ: false,
            };
            match other {
                Some((true, base)) => {
                    entry.base = Some(base.cost);
                    entry.base_answers_differ = base.total != own.total;
                }
                Some((false, it)) => {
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
        let pairs = native.iter().zip(&llvm).map(|(a, b)| (a.cost, b.cost));
        mean_ratio(pairs)
    });
    Ok(Report {
        unit,
        base,
        rattle_native: Table { entries: native },
        native_to_llvm: native_to_llvm.transpose()?,
        snek_rs_rustc: (!llvm.is_empty()).then_some(Table { entries: llvm }),
    })
}

/// The geometric mean of the first of each pair divided by the second.
fn mean_ratio(pairs: impl Iterator<Item = (u64, u64)>) -> Result<f64> {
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
        text.push_str(&self.table("Rattle-native", &self.rattle_native)?);
        if let (Some(llvm), Some(ratio)) = (&self.snek_rs_rustc, self.native_to_llvm) {
            write!(text, "\n{}", self.table("`snek rs` → `rustc`", llvm)?)?;
            writeln!(
                text,
                "\nRattle-native / LLVM: {ratio:.2}, the geometric mean of {} entries. Above 1, Rattle-native is slower",
                llvm.entries.len()
            )?;
        }
        Ok(text)
    }

    fn table(&self, title: &str, table: &Table) -> Result<String> {
        let unit = self.unit.word();
        let mut rows = vec![["entry", "base", unit, "change"].map(str::to_owned)];
        for it in &table.entries {
            let change = match it.base {
                Some(_) if it.base_answers_differ => "other answers".to_owned(),
                Some(base) if base == it.cost => "same".to_owned(),
                Some(0) => "from 0".to_owned(),
                Some(base) => format!("{:+.1}%", (it.cost as f64 / base as f64 - 1.0) * 100.0),
                None => "new".to_owned(),
            };
            let base = it.base.map_or_else(|| "-".to_owned(), grouped);
            rows.push([it.path.clone(), base, grouped(it.cost), change]);
        }
        let mut text = format!("{title}: {unit} of one pass over the recorded inputs");
        if let Some(base) = &self.base {
            write!(text, ", against {base:.12}")?;
        }
        text.push('\n');
        let path = rows.iter().map(|it| it[0].len()).max().unwrap_or_default();
        for [name, base, cost, change] in &rows {
            write!(text, "{name:path$}")?;
            if self.base.is_some() {
                writeln!(text, "{base:>16}{cost:>16}{change:>15}")?;
            } else {
                writeln!(text, "{cost:>16}")?;
            }
        }
        let same = table.entries.iter().filter(|it| !it.base_answers_differ);
        let pairs: Vec<_> = same.filter_map(|it| Some((it.cost, it.base?))).collect();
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

/// With a comma after each three digits, from the right.
fn grouped(number: u64) -> String {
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
