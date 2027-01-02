//! Shared coverage gate for repository fixtures and `snek tv`.

use crate::subject::{Build, Subject};
use crate::verdict::{self, Kind, Verdict};
use mir2llvm::{NativeTarget, Target};
use rattle_ir::pkg::Package;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::num::NonZeroUsize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;

pub mod complete;

type Result<T> = std::result::Result<T, String>;

const LINUX_X64: Target = Target::Native(NativeTarget::LinuxX64);
const LINUX_ARM64: Target = Target::Native(NativeTarget::LinuxArm64);
const WINDOWS_X64: Target = Target::Native(NativeTarget::WindowsX64);

pub const TARGETS: [Target; 4] = [LINUX_X64, LINUX_ARM64, WINDOWS_X64, Target::Wasm32];

fn all_targets() -> impl Iterator<Item = Target> + Clone {
    let native = NativeTarget::ALL.into_iter().map(Target::Native);
    native.chain([Target::Wasm32])
}
pub const SECONDS: u64 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Plain,
    C,
    Web,
}

/// What the list says of a crate, or of a file of MIR, for one target.
#[derive(Clone)]
pub struct Entry {
    build: Build,
    pub path: String,
    target: Target,
    /// Only for a file.
    exports: Vec<String>,
    /// Exports that `mir2llvm` refuses.
    untranslated: Vec<String>,
    /// Unreached LLVM symbols and refused MIR paths.
    others: BTreeSet<(Kind, String)>,
    mode: Mode,
}

impl Entry {
    fn name(&self) -> String {
        format!("{} for {}", self.path, self.configuration())
    }

    fn configuration(&self) -> String {
        let target = self.target.name();
        match self.build {
            Build::Plain => target.into(),
            Build::X86V3 => format!("{target} --cpu x86-64-v3"),
            Build::Simd128 => format!("{target} --features +simd128"),
            Build::Units(n) => format!("{target} --units {n}"),
        }
    }

    fn new(path: &str, target: Target) -> Entry {
        Entry {
            build: Build::Plain,
            path: path.into(),
            target,
            exports: Vec::new(),
            untranslated: Vec::new(),
            others: BTreeSet::new(),
            mode: Mode::Plain,
        }
    }

    fn read(path: &str, target: Target, own: &toml::Table) -> Result<Entry> {
        let mut entry = Self::new(path, target);
        entry.mode = if own
            .get("web")
            .and_then(toml::Value::as_bool)
            .unwrap_or(false)
        {
            Mode::Web
        } else if own.get("c").and_then(toml::Value::as_bool).unwrap_or(false) {
            Mode::C
        } else {
            Mode::Plain
        };
        for (key, value) in own {
            if key == "web" || key == "c" {
                if value.as_bool() != Some(true) {
                    return Err(format!("{path}: {key} must be true"));
                }
                continue;
            }
            let names: Option<Vec<String>> = value
                .as_array()
                .and_then(|it| it.iter().map(|it| it.as_str().map(String::from)).collect());
            let names = names.ok_or_else(|| format!("{path}: {key} isn't a list of paths"))?;
            let kind = match key.as_str() {
                "exports" => {
                    entry.exports = names;
                    continue;
                }
                "untranslated" => {
                    entry.untranslated = names;
                    continue;
                }
                "unreached" => Kind::Unreached,
                "refused" => Kind::Refused,
                _ => return Err(format!("{path}: there is no list {key}")),
            };
            entry.others.extend(names.into_iter().map(|it| (kind, it)));
        }
        Ok(entry)
    }
}

/// Repository builds share native exceptions. Explicit `snek tv` ARM64 selections
/// keep their independent list. wasm32 always has its own exceptions.
fn entries(file: &Path, targets: &[Target]) -> Result<Vec<Entry>> {
    std::fs::read_to_string(file)
        .map_err(|it| it.to_string())
        .and_then(|text| parse(&text, targets))
        .map_err(|it| format!("{file:?}: {it}"))
}

fn parse(text: &str, targets: &[Target]) -> Result<Vec<Entry>> {
    let mut all: toml::Table = text.parse().map_err(|it| format!("{it}"))?;
    let mut entries = Vec::new();
    let gate = targets == TARGETS.as_slice();
    let sweep = targets.is_empty();
    let repository = gate || sweep;
    for key in complete::KEYS {
        if all.remove(key).is_some() && !repository {
            return Err(format!("only snek's own gate reads {key}"));
        }
    }
    for (path, own) in all {
        let toml::Value::Table(mut own) = own else {
            return Err(format!("{path} is no table"));
        };
        // Refuse what this run would not check, instead of passing without it.
        let ignored: &[&str] = if repository {
            &["linux-arm64"]
        } else {
            &["native", "simd", "units"]
        };
        if let Some(key) = ignored.iter().find(|key| own.contains_key(**key)) {
            return Err(match repository {
                true => format!("{path}: only `snek tv` reads {key}"),
                false => format!("{path}: only snek's own gate reads {key}"),
            });
        }
        let mut wasm = match own.remove("wasm32") {
            None => toml::Table::new(),
            Some(toml::Value::Table(it)) => it,
            Some(_) => return Err(format!("{path}: wasm32 is no table")),
        };
        let mut arm = match own.remove("linux-arm64") {
            None => toml::Table::new(),
            Some(toml::Value::Table(it)) => it,
            Some(_) => return Err(format!("{path}: linux-arm64 is no table")),
        };
        if let Some(exports) = own.get("exports")
            && wasm.insert("exports".into(), exports.clone()).is_some()
        {
            return Err(format!("{path}: wasm32 has the same exports"));
        }
        if let Some(exports) = own.get("exports")
            && arm.insert("exports".into(), exports.clone()).is_some()
        {
            return Err(format!("{path}: linux-arm64 has the same exports"));
        }
        let mut extra = vec![];
        if let Some(value) = own.remove("native") {
            for name in value.as_array().ok_or("native must list targets")? {
                let target = Target::named(name.as_str().ok_or("expected a target name")?)?;
                if matches!(target, Target::Wasm32 | LINUX_X64) || extra.contains(&target) {
                    return Err(format!("{path}: invalid extra native target {target:?}"));
                }
                extra.push(target);
            }
        }
        let simd = match own.remove("simd") {
            Some(toml::Value::Boolean(true)) => true,
            None => false,
            _ => return Err(format!("{path}: simd must be true")),
        };
        let units = own
            .remove("units")
            .map(|v| {
                v.as_integer()
                    .and_then(|n| usize::try_from(n).ok())
                    .and_then(NonZeroUsize::new)
                    .ok_or_else(|| format!("{path}: expected a positive unit count"))
            })
            .transpose()?;
        let native = Entry::read(&path, LINUX_X64, &own)?;
        if native.mode == Mode::Web {
            return Err(format!("{path}: web belongs in the wasm32 table"));
        }
        let is_c = native.mode == Mode::C;
        if is_c && (simd || units.is_some()) {
            return Err(format!(
                "{path}: SIMD and unit checks require plain exports"
            ));
        }
        for target in all_targets() {
            let selected = if gate {
                target == LINUX_X64
                    || target == Target::Wasm32
                    || extra.contains(&target)
                    || is_c && matches!(target, LINUX_ARM64 | WINDOWS_X64)
            } else {
                sweep || targets.contains(&target)
            };
            if !selected || is_c && target == Target::Wasm32 {
                continue;
            }
            let entry = match target {
                Target::Wasm32 => Entry::read(&path, target, &wasm)?,
                LINUX_ARM64 if !is_c && !repository => Entry::read(&path, target, &arm)?,
                _ => Entry {
                    target,
                    ..native.clone()
                },
            };
            if repository {
                if simd && matches!(target, LINUX_X64 | Target::Wasm32) {
                    entries.push(Entry {
                        build: if target == Target::Wasm32 {
                            Build::Simd128
                        } else {
                            Build::X86V3
                        },
                        ..entry.clone()
                    });
                }
                if let Some(count) = units
                    && matches!(target, LINUX_X64 | LINUX_ARM64)
                {
                    entries.push(Entry {
                        build: Build::Units(count),
                        ..entry.clone()
                    });
                }
            }
            entries.push(entry);
        }
    }
    Ok(entries)
}

fn compare(entry: &Entry, verdicts: &[Verdict], has_files: bool, listed: bool) -> bool {
    let mut is_fine = true;
    let mut found = BTreeSet::new();
    let mut counts = BTreeMap::from([
        (Kind::Validated, 0usize),
        (Kind::Unreached, 0),
        (Kind::Refused, 0),
        (Kind::Timeout, 0),
        (Kind::Failed, 0),
    ]);
    for it in verdicts {
        *counts.entry(it.kind).or_default() += 1;
        if it.kind == Kind::Validated || !listed && it.kind == Kind::Unreached {
            continue;
        }
        // Unreached functions are keyed by their complete LLVM symbol. The
        // source comment can be shared by several generic instantiations.
        let key = (
            it.kind,
            if it.kind == Kind::Unreached {
                it.name.clone()
            } else {
                it.path.clone()
            },
        );
        if !entry.others.contains(&key) {
            is_fine = false;
            println!("  {:?}: {} {}", it.kind, it.name, it.path);
            for finding in &it.findings {
                println!("    {:?}: {}", finding.kind, finding.why);
                if let Some(place) = &finding.place {
                    println!("      at {place}");
                }
                if let Some(goal) = finding.goal.as_ref().filter(|_| has_files) {
                    println!("      in {}", goal.file());
                }
            }
        }
        found.insert(key);
    }
    for (kind, path) in entry.others.difference(&found) {
        is_fine = false;
        println!("  no longer {kind:?}, so take it off the list: {path}");
    }
    let counts: Vec<String> = counts
        .iter()
        .map(|(kind, count)| format!("{count} {kind:?}"))
        .collect();
    println!(
        "{}: {}, {} untranslated",
        entry.name(),
        counts.join(", ").to_lowercase(),
        entry.untranslated.len()
    );
    is_fine
}

fn rows(entry: &Entry, verdict: &Verdict, has_files: bool) -> String {
    let row = |kind: Kind, why: &str, place: &str, file: &str| {
        let kind = format!("{kind:?}").to_lowercase();
        let why = why.split_whitespace().collect::<Vec<_>>().join(" ");
        let (name, path) = (&verdict.name, &verdict.path);
        format!(
            "{kind}\t{}\t{}\t{name}\t{path}\t{why}\t{place}\t{file}\n",
            entry.path,
            entry.configuration()
        )
    };
    if verdict.findings.is_empty() {
        return row(verdict.kind, "", "", "");
    }
    verdict
        .findings
        .iter()
        .map(|finding| {
            let place = finding
                .place
                .as_ref()
                .map_or_else(String::new, |it| it.to_string());
            let goal = finding.goal.as_ref().filter(|_| has_files);
            row(
                finding.kind,
                &finding.why,
                &place,
                &goal.map_or_else(String::new, |it| it.file()),
            )
        })
        .collect()
}

/// Inputs shared by a single invocation. Paths in the coverage file are relative to the repository root.
pub struct Run<'a> {
    pub root: &'a Path,
    pub targets: &'a [Target],
    pub coverage: Option<&'a Path>,
    pub report: Option<&'a Path>,
    pub dump_smt: Option<&'a Path>,
    pub seconds: u64,
    pub walk_jobs: usize,
    /// Explicit job count only. Without one the solver race uses its own defaults.
    pub solver_jobs: Option<NonZeroUsize>,
}

/// How many crates to walk at once: a core each, but no more than `QUEST_WORKERS` or `CARGO_BUILD_JOBS`. Each walk holds the terms of
/// its crate, so this bounds the memory too. An explicit `SNEK_JOBS` outranks them, as in `snek tv`.
pub fn walk_jobs() -> Result<usize> {
    let available = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    walk_jobs_for(available, |name| std::env::var_os(name))
}

fn walk_jobs_for(available: usize, value: impl Fn(&str) -> Option<OsString>) -> Result<usize> {
    let jobs = |name: &str| {
        let Some(it) = value(name) else {
            return Ok(None);
        };
        let number = it
            .to_str()
            .and_then(|it| it.trim().parse::<NonZeroUsize>().ok());
        number
            .map(|it| Some(it.get()))
            .ok_or_else(|| format!("{name} is not a positive number: {}", it.display()))
    };
    if let Some(explicit) = jobs("SNEK_JOBS")? {
        return Ok(explicit);
    }
    let shares = [jobs("QUEST_WORKERS")?, jobs("CARGO_BUILD_JOBS")?];
    Ok(shares.into_iter().flatten().fold(available, usize::min))
}

#[cfg(test)]
mod test;

impl Run<'_> {
    pub fn select(&self, wanted: &BTreeSet<String>) -> Result<Vec<Entry>> {
        let mut selected = Vec::new();
        if let Some(file) = self.coverage {
            selected = entries(file, self.targets)?;
            for path in wanted {
                if !selected.iter().any(|it| &it.path == path) {
                    return Err(format!("{} has no {path}", file.display()));
                }
            }
            selected.retain(|it| wanted.is_empty() || wanted.contains(&it.path));
        } else {
            for path in wanted {
                for &target in self.targets {
                    selected.push(Entry::new(path, target));
                }
            }
        }
        Ok(selected)
    }

    pub fn check(
        &self,
        entries: &[Entry],
        package: impl Fn(&str) -> Result<Package> + Sync,
    ) -> Result<bool> {
        if entries.is_empty() {
            return Err("no crates or MIR files to validate".into());
        }
        if let Some(folder) = self.dump_smt
            && std::fs::read_dir(folder).is_ok_and(|mut it| it.next().is_some())
        {
            return Err(format!(
                "--dump-smt needs a new or an empty folder, not {folder:?}"
            ));
        }
        let start = Instant::now();
        let walk = |entry: &Entry| {
            let path = self.root.join(&entry.path);
            let subject = if path.is_dir() {
                if !entry.exports.is_empty() && entry.mode != Mode::Web {
                    return Err("only MIR files may set exports in the coverage manifest".into());
                }
                let pkg = package(&entry.path)?;
                match entry.mode {
                    Mode::Web => {
                        Subject::of_web_crate(&path, pkg, &entry.untranslated, &entry.exports)?
                    }
                    Mode::Plain | Mode::C => {
                        Subject::of_crate(&path, pkg, entry.target, &entry.untranslated)?
                    }
                }
            } else {
                if entry.exports.is_empty() || !entry.untranslated.is_empty() {
                    return Err(format!(
                        "{} needs a crate directory or a MIR file with exports",
                        path.display()
                    ));
                }
                Subject::of_file(&path, entry.target, entry.exports.clone())?
            };
            subject.walk(entry.build)
        };
        // Each thread takes the next one, so that a large crate only keeps its own thread.
        let next = AtomicUsize::new(0);
        let has_failed = AtomicBool::new(false);
        let walks = || {
            let mut own = Vec::new();
            while !has_failed.load(Ordering::Relaxed) {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(entry) = entries.get(index) else {
                    break;
                };
                let result = catch_unwind(AssertUnwindSafe(|| walk(entry)))
                    .unwrap_or_else(|_| Err("the check panicked".into()))
                    .map_err(|why| format!("{}: {why}", entry.name()));
                has_failed.fetch_or(result.is_err(), Ordering::Relaxed);
                own.push((index, result));
            }
            own
        };
        let mut walked = std::thread::scope(|scope| {
            let jobs = self.walk_jobs.clamp(1, entries.len());
            let threads: Vec<_> = (0..jobs).map(|_| scope.spawn(walks)).collect();
            let mut all = Vec::new();
            for it in threads {
                all.extend(it.join().map_err(|_| "a check panicked".to_owned())?);
            }
            Ok::<_, String>(all)
        })?;
        walked.sort_by_key(|it| it.0);
        let reports: Vec<_> = walked.into_iter().map(|it| it.1).collect::<Result<_>>()?;
        let walked = start.elapsed();
        let (verdicts, work) = verdict::settle(&reports, self.seconds, self.solver_jobs)?;
        let solved = start.elapsed() - walked;
        let mut is_fine = true;
        let mut text = String::new();
        for (entry, own) in entries.iter().zip(&verdicts) {
            is_fine &= compare(entry, own, self.dump_smt.is_some(), self.coverage.is_some());
            if self.report.is_some() {
                text.extend(
                    own.iter()
                        .map(|it| rows(entry, it, self.dump_smt.is_some())),
                );
            }
        }
        if let Some(folder) = self.dump_smt {
            let count = verdict::dump(folder, &verdicts)?;
            println!("{count} goals that aren't proved, in {}", folder.display());
        }
        println!(
            "{} goals, {} of them different, in {walked:.1?} and {solved:.1?} for the solvers",
            work.goals, work.questions,
        );
        if let Some(path) = self.report {
            std::fs::write(path, text).map_err(|it| format!("{path:?}: {it}"))?;
        }
        Ok(is_fine)
    }
}
