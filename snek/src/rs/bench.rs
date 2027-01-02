//! `snek rs bench`: what the Rust of a port costs through LLVM, beside its original or a commit's port.
//!
//! `swole` counts or times it. This says which benchmarks belong to which crate, and which to compare.

use crate::measure::{Unit, change, clock, columns, mean_ratio, row, shown};
use crate::mir::{Kind, Mirs, Releases};
use crate::repo::{Repo, Tree, output};
use crate::store::{Store, Trust};
use crate::upstream;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde::{Deserialize, Serialize};
use snek::Digest;
use snek::bench::{self, Cost};
use snek::manifest::{self, Manifest, module_name};
use snek::session::Found;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::SystemTime;

#[cfg(test)]
mod test;

#[derive(Args)]
pub struct Bench {
    /// All that have `[[rs.benches]]` in their snek.toml, without one
    #[arg(value_name = "CRATE")]
    crates: Vec<String>,
    /// Measure the self-contained compiler suite without preparing upstream sources
    #[arg(long, conflicts_with = "crates")]
    permanent: bool,
    /// Fail if any port's instruction count grows by more than PCT percent
    #[arg(long, requires = "base", conflicts_with = "wall", value_name = "PCT", value_parser = percent)]
    max_regression: Option<f64>,
    /// Admit a new benchmark by CRATE::BENCH or unique BENCH (repeatable)
    #[arg(long, requires = "max_regression", value_name = "BENCH")]
    allow_new: Vec<String>,
    /// Give CRATE::BENCH or unique BENCH a reviewed higher limit (repeatable)
    #[arg(long, requires = "max_regression", value_name = "BENCH=PCT", value_parser = waiver)]
    allow_regression: Vec<(String, f64)>,
    /// Also compare the ports with those of this commit
    #[arg(long, value_name = "COMMIT")]
    base: Option<String>,
    /// Take the CPU time of all their threads on this host instead, which moves with its load, also of those that run many
    #[arg(long)]
    wall: bool,
    /// Print everything as JSON
    #[arg(long)]
    pub json: bool,
}

// Require every suite member to have a manifest and at least one benchmark.
const PERMANENT: [&str; 5] = ["bit_loops", "loudness", "slab", "wait", "wire_simd"];

fn percent(text: &str) -> Result<f64, String> {
    text.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n >= 0.0)
        .ok_or_else(|| format!("expected a non-negative finite percentage, got {text}"))
}

fn waiver(text: &str) -> Result<(String, f64), String> {
    let (name, limit) = text.rsplit_once('=').ok_or("expected BENCH=PCT")?;
    Ok((name.to_owned(), percent(limit)?))
}

/// A benchmark of a port.
#[derive(Debug, Serialize)]
struct Row {
    #[serde(rename = "crate")]
    name: String,
    benchmark: String,
    #[serde(flatten)]
    cost: Cost,
    port_over_original: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    port_over_base: Option<f64>,
    /// With --base, keep the original alongside the comparison.
    #[serde(skip_serializing_if = "Option::is_none")]
    original: Option<Other>,
    /// The original's, or the same one of the commit unless it lacks that.
    #[serde(skip_serializing_if = "Option::is_none")]
    other: Option<Other>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Other {
    benchmark: String,
    #[serde(flatten)]
    cost: Cost,
}

#[derive(Debug, Serialize)]
pub struct Report {
    unit: Unit,
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<String>,
    benchmarks: Vec<Row>,
    text_bytes: BTreeMap<String, Size>,
    /// The programs that have nothing to compare.
    without: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Size {
    head: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<u64>,
}

/// One `[[bench]]` of a package, and the crates whose ports it runs.
pub(super) type Targets<'a> = BTreeMap<(&'a str, &'a str), Vec<(String, &'a manifest::Bench)>>;

/// Those of these crates, or of all without any, and which of them have none.
pub(super) fn targets<'a>(
    manifest: &'a Manifest,
    crates: &[String],
) -> Result<(Targets<'a>, Vec<String>)> {
    let (mut targets, mut without) = (Targets::new(), Vec::new());
    let programs = manifest.programs().map(|it| it.1);
    let chosen = crate::programs(manifest, crates)?;
    for folder in programs.filter(|it| chosen.iter().any(|chosen| chosen == it)) {
        let benches = manifest.rs(folder).map_or(&[][..], |it| &it.benches);
        ensure!(
            !benches.is_empty() || crates.is_empty(),
            "{}/snek.toml has no [[rs.benches]], so there is nothing to compare it with",
            manifest.path(folder)
        );
        if benches.is_empty() {
            without.push(module_name(folder));
        }
        for it in benches {
            let target = targets.entry((&it.package, &it.name)).or_default();
            target.push((module_name(folder), it));
        }
    }
    Ok((targets, without))
}

pub fn run(repo: &Repo, manifest: &Manifest, words: &Bench) -> Result<Report> {
    ensure!(
        cfg!(target_os = "linux"),
        "snek rs bench requires Linux for size -A"
    );
    let permanent = PERMANENT.map(str::to_owned);
    let selected = if words.permanent {
        &permanent[..]
    } else {
        &words.crates
    };
    let (targets, without) = targets(manifest, selected)?;
    let mut text_bytes = BTreeMap::new();
    let base = words
        .base
        .as_ref()
        .map(|it| Base::new(repo, it, words.wall, words.permanent));
    let mut base = base.transpose()?;
    let mut rows = Vec::new();
    for ((package, target), crates) in &targets {
        // What only threads have is empty without a clock.
        let mut wanted = Vec::new();
        for (name, it) in crates {
            let pairs = it.compared(name, words.wall);
            ensure!(
                !words.permanent || !pairs.is_empty(),
                "{name} has no permanent benchmarks for {target}"
            );
            if !pairs.is_empty() {
                wanted.push((name.clone(), pairs));
            }
        }
        if wanted.is_empty() {
            continue;
        }
        let harness = harness(crates)?;
        prepare(repo, manifest, package, harness, words.permanent)?;
        let here = Swole::new(&repo.root, package, target, words.wall)?;
        let mut pairs = Vec::new();
        for (name, wanted) in &wanted {
            let paired = bench::paired(&here.names, wanted)
                .with_context(|| format!("the benches of {name}, in {package}"))?;
            pairs.extend(paired.into_iter().map(|it| (name.clone(), it)));
        }
        let now = here.costs(&pairs.iter().flat_map(|(_, both)| both).collect())?;
        let ports = pairs.iter().map(|(_, [port, _])| port).collect();
        let names: BTreeSet<_> = wanted.iter().map(|(name, _)| name.as_str()).collect();
        let there = base
            .as_mut()
            .map(|base| base.measure(package, target, harness, &ports, &names))
            .transpose()?;
        for name in names {
            if !text_bytes.contains_key(name) {
                let head = code_size(&repo.root, name)?;
                let base = there
                    .as_ref()
                    .and_then(|it| it.text_bytes.get(name).copied());
                text_bytes.insert(name.to_owned(), Size { head, base });
            }
        }
        for (name, [port, original]) in pairs {
            let cost = |bench: &str| {
                now.get(bench)
                    .copied()
                    .with_context(|| format!("swole left out {bench}"))
            };
            let original = Other {
                cost: cost(&original)?,
                benchmark: original,
            };
            let prior = there.as_ref().and_then(|it| it.costs.get(&port)).copied();
            let cost = cost(&port)?;
            rows.push(Row::new(
                name,
                port,
                cost,
                original,
                prior,
                there.is_some(),
            )?);
        }
    }
    // One crate may be in several packages.
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Report {
        unit: if words.wall {
            Unit::CpuNanoseconds
        } else {
            Unit::Instructions
        },
        base: base.map(|it| it.commit.clone()),
        benchmarks: rows,
        text_bytes,
        without,
    })
}

fn prepare(
    repo: &Repo,
    manifest: &Manifest,
    package: &str,
    harness: &str,
    permanent: bool,
) -> Result<()> {
    if !permanent {
        return upstream::prepare(&repo.root, manifest, harness);
    }
    ensure!(
        !Path::new(package).starts_with("parity")
            && package == harness
            && manifest.sources(harness)?.is_none()
            && !repo.root.join(harness).join("fetch.sh").exists(),
        "{package} requires upstream sources or a parity harness, refused by --permanent"
    );
    Ok(())
}

/// Sum code sections of the generated library alone, excluding Rust metadata,
/// the benchmark driver, original implementation and wrapper crate.
fn code_size(root: &Path, name: &str) -> Result<u64> {
    let folder = root.join("generated").join(name);
    let messages = output(Command::new("cargo").current_dir(&folder).args([
        "build",
        "--lib",
        "--profile",
        "bench",
        "--message-format=json-render-diagnostics",
    ]))?;
    for line in messages.lines() {
        let message: serde_json::Value = serde_json::from_str(line)?;
        if message.pointer("/target/name").and_then(|n| n.as_str()) == Some(name)
            && let Some(files) = message.get("filenames").and_then(|f| f.as_array())
            && let Some(path) = files
                .iter()
                .filter_map(|f| f.as_str())
                .find(|p| p.ends_with(".rlib"))
        {
            let sections = output(Command::new("size").args(["-A", path]))?;
            let mut total = None;
            for section in sections.lines() {
                let mut fields = section.split_whitespace();
                if fields
                    .next()
                    .is_some_and(|it| it == ".text" || it.starts_with(".text."))
                {
                    let bytes = fields
                        .next()
                        .context("missing .text size")?
                        .parse::<u64>()?;
                    total = Some(
                        total
                            .unwrap_or(0u64)
                            .checked_add(bytes)
                            .context(".text size overflow")?,
                    );
                }
            }
            return total.with_context(|| format!("no .text section in {path}"));
        }
    }
    anyhow::bail!("cargo built no library for {name}")
}

/// What each benchmark costs, by its name without its file.
type Costs = BTreeMap<String, Cost>;

#[derive(Default, Serialize, Deserialize)]
struct Measurement {
    costs: Costs,
    text_bytes: BTreeMap<String, u64>,
}

/// The commit to compare with. Its files are only fetched and built for what no earlier run counted.
struct Base<'a> {
    repo: &'a Repo,
    commit: String,
    by_clock: bool,
    permanent: bool,
    tree: Option<Tree>,
    store: Store,
    /// All that decides its counts apart from its files.
    tools: Vec<String>,
}

impl<'a> Base<'a> {
    fn new(repo: &'a Repo, name: &str, by_clock: bool, permanent: bool) -> Result<Self> {
        let mut tools = vec![
            output(Command::new("rustc").arg("-vV"))?,
            output(Command::new("swole").args(["fingerprint", "sim"])).context(NO_SWOLE)?,
        ];
        for name in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"] {
            let flags = std::env::var_os(name).unwrap_or_default();
            tools.push(
                flags
                    .into_string()
                    .ok()
                    .context("rustc's flags aren't UTF-8")?,
            );
        }
        Ok(Base {
            repo,
            commit: Tree::commit(repo, name)?,
            by_clock,
            permanent,
            tree: None,
            store: Store::open(&crate::cache()?, SystemTime::now())?,
            tools,
        })
    }

    /// Of those that the commit has.
    fn measure(
        &mut self,
        package: &str,
        target: &str,
        harness: &str,
        names: &BTreeSet<&String>,
        crates: &BTreeSet<&str>,
    ) -> Result<Measurement> {
        const COSTS: &str = "costs";
        let tools = self.tools.iter().map(String::as_str);
        let parts = [
            "snek rs bench --base v2",
            &self.commit,
            package,
            target,
            harness,
            if self.permanent { "permanent" } else { "all" },
        ]
        .into_iter()
        .chain(tools);
        let parts = parts
            .chain(crates.iter().copied())
            .chain([""])
            .chain(names.iter().map(|it| it.as_str()));
        let key = Digest::of_parts(parts.map(str::as_bytes));
        // A time is of the host's load too, so it is never kept.
        if !self.by_clock
            && let Found::Whole(it) = self.store.look(key, Trust::Bytes)
            && let Some(digest) = it.get(COSTS)
        {
            return Ok(serde_json::from_slice(&fs::read(
                self.store.file(*digest)?,
            )?)?);
        }
        let tree = match self.tree.take() {
            Some(it) => it,
            None => {
                let tree = Tree::of(self.repo, self.commit.clone())?;
                let fallback = self.repo.manifest()?.root().mir_url.clone();
                fetch_mir(&tree.repo()?, fallback.as_deref(), self.permanent)
                    .with_context(|| format!("can't build {}", self.commit))?;
                tree
            }
        };
        let repo = tree.repo()?;
        let root = repo.root.clone();
        self.tree = Some(tree);
        let mut measured = Measurement::default();
        if has(&root, package, target) {
            prepare(&repo, &repo.manifest()?, package, harness, self.permanent)
                .with_context(|| format!("can't build {}", self.commit))?;
            let there = Swole::new(&root, package, target, self.by_clock);
            let there = there.with_context(|| format!("{package} of {}", self.commit))?;
            let known = names.iter().copied().filter(|it| there.names.contains(it));
            measured.costs = there.costs(&known.collect())?;
            for &name in crates {
                if root
                    .join("generated")
                    .join(name)
                    .join("Cargo.toml")
                    .is_file()
                {
                    measured
                        .text_bytes
                        .insert(name.to_owned(), code_size(&root, name)?);
                }
            }
        }
        if !self.by_clock {
            let digest = self.store.add_bytes(&serde_json::to_vec(&measured)?)?;
            let step = format!("{target}.base");
            self.store
                .keep(key, &step, &[(COSTS.to_owned(), digest)].into())?;
        }
        Ok(measured)
    }
}

/// The folder in parity/ whose sources a target builds, by what its crates say.
pub(super) fn harness<'a, N>(crates: &[(N, &'a snek::manifest::Bench)]) -> Result<&'a str> {
    let mut found = crates.iter().map(|it| it.1.sources());
    let first = found.next().context("a target is of a crate")?;
    ensure!(
        found.all(|it| it == first),
        "two crates name other sources for one target than {first}"
    );
    Ok(first)
}

/// Gets the MIR that a commit's builds read, which has the hashes that it says.
/// When an older commit predates `mir-url` in `snek.toml`, falls back to the current checkout's `mir-url`.
pub(super) fn fetch_mir(
    repo: &Repo,
    fallback_mir_url: Option<&str>,
    permanent: bool,
) -> Result<()> {
    let manifest = repo.manifest()?;
    let mut folders = crate::programs(&manifest, &[])?;
    if permanent {
        folders.retain(|it| PERMANENT.contains(&module_name(it).as_str()));
    }
    let releases = Releases::of(manifest.root()).or_base(fallback_mir_url);
    let mirs = Mirs::new(&crate::cache()?, Kind::Mir);
    releases.fetch(
        &crate::committed(repo, &manifest, &folders, Kind::Mir)?,
        &mirs,
    )?;
    Ok(())
}

/// Whether this checkout has the target, which cargo finds by the name of its file.
fn has(root: &Path, package: &str, target: &str) -> bool {
    root.join(package)
        .join("benches")
        .join(format!("{target}.rs"))
        .exists()
}

/// The benchmarks of one target in one checkout.
pub(super) struct Swole {
    folder: std::path::PathBuf,
    target: String,
    by_clock: bool,
    /// By what follows the file in what swole calls each.
    pub(super) names: Vec<String>,
    full: BTreeMap<String, String>,
}

/// What swole writes with `--report`.
#[derive(Deserialize)]
struct Measures {
    benchmarks: BTreeMap<String, Benchmark>,
}

#[derive(Deserialize)]
struct Benchmark {
    head: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
struct Value {
    value: f64,
}

const NO_SWOLE: &str = "`just rs-bench` and `nix develop .#bench` have the `swole` that this needs";

impl Swole {
    /// Builds the target.
    pub(super) fn new(root: &Path, package: &str, target: &str, by_clock: bool) -> Result<Self> {
        let folder = root.join(package);
        ensure!(
            has(root, package, target),
            "{package} has no benches/{target}.rs"
        );
        let mut it = Swole {
            folder,
            target: target.to_owned(),
            by_clock,
            names: Vec::new(),
            full: BTreeMap::new(),
        };
        eprintln!("building {package}'s {target}");
        for line in it.swole(&["list"])?.lines() {
            let (_, name) = line
                .split_once("::")
                .with_context(|| format!("swole listed `{line}`"))?;
            it.names.push(name.to_owned());
            it.full.insert(name.to_owned(), line.to_owned());
        }
        Ok(it)
    }

    fn swole(&self, words: &[&str]) -> Result<String> {
        let mut command = Command::new("swole");
        command.args(words).args(["--", "--bench", &self.target]);
        output(command.current_dir(&self.folder)).context(NO_SWOLE)
    }

    /// What swole says of where one spends its instructions, or of what changed from a commit.
    pub(super) fn inspect(&self, name: &str, base: Option<&str>) -> Result<String> {
        let full = self.full.get(name).context("swole listed it")?;
        let words: Vec<_> = ["inspect", full].into_iter().chain(base).collect();
        self.swole(&words)
    }

    fn costs(&self, names: &BTreeSet<&String>) -> Result<Costs> {
        if names.is_empty() {
            return Ok(Costs::new());
        }
        let folder = tempfile::tempdir()?;
        let (list, report) = (
            folder.path().join("list"),
            folder.path().join("report.json"),
        );
        let full: Option<Vec<_>> = names.iter().map(|it| self.full.get(*it).cloned()).collect();
        fs::write(
            &list,
            full.context("swole listed all of them")?.join("\n") + "\n",
        )?;
        let utf8 = |it: &std::path::PathBuf| {
            it.to_str()
                .map(str::to_owned)
                .context("a temporary path is UTF-8")
        };
        let mode = if self.by_clock { "bench" } else { "sim" };
        eprintln!("measuring {} of its benchmarks", names.len());
        self.swole(&[
            mode,
            "--benchmarks",
            &utf8(&list)?,
            "--report",
            &utf8(&report)?,
        ])?;
        let costs = costs_in(&fs::read_to_string(report)?, self.by_clock)?;
        for name in names {
            ensure!(costs.contains_key(*name), "swole left out {name}");
        }
        Ok(costs)
    }
}

/// What each benchmark in swole's report costs.
fn costs_in(text: &str, by_clock: bool) -> Result<Costs> {
    let measures: Measures = serde_json::from_str(text)?;
    let mut costs = Costs::new();
    for (name, it) in measures.benchmarks {
        let get = |measure: &str| {
            let found = it.head.get(measure);
            let found = found.with_context(|| format!("swole gave no `{measure}` of {name}"))?;
            anyhow::Ok(found.value)
        };
        let cost = match by_clock {
            false => Cost {
                cost: get("instructions")?.round() as u64,
                elapsed: None,
            },
            // What the system does for a port is its cost too.
            true => Cost {
                cost: (get("user time")? + get("system time")?).round() as u64,
                elapsed: Some(get("time")?.round() as u64),
            },
        };
        let (_, short) = name
            .split_once("::")
            .with_context(|| format!("swole measured `{name}`"))?;
        let is_new = costs.insert(short.to_owned(), cost).is_none();
        ensure!(is_new, "swole measured two that are called {short}");
    }
    Ok(costs)
}

impl Row {
    fn new(
        name: String,
        benchmark: String,
        cost: Cost,
        original: Other,
        prior: Option<Cost>,
        against_base: bool,
    ) -> Result<Self> {
        let ratio = |other: Cost| {
            ensure!(other.cost > 0 && cost.cost > 0, "zero cost for {benchmark}");
            Ok(cost.cost as f64 / other.cost as f64)
        };
        let port_over_original = ratio(original.cost)?;
        let port_over_base = prior.map(ratio).transpose()?;
        let (other, original) = if against_base {
            (
                prior.map(|cost| Other {
                    benchmark: benchmark.clone(),
                    cost,
                }),
                Some(original),
            )
        } else {
            (Some(original), None)
        };
        Ok(Self {
            name,
            benchmark,
            cost,
            original,
            other,
            port_over_base,
            port_over_original,
        })
    }
}

impl Report {
    /// Check before printing so a failure gets exactly one CLI error document.
    pub fn gate(&self, words: &Bench) -> Result<()> {
        let Some(limit) = words.max_regression else {
            return Ok(());
        };
        let commit = self
            .base
            .as_deref()
            .context("a regression gate requires --base")?;
        ensure!(!self.benchmarks.is_empty(), "no instruction counts to gate");
        let mut exceptions = BTreeMap::new();
        for (name, pct) in words.allow_new.iter().map(|n| (n, None)).chain(
            words
                .allow_regression
                .iter()
                .map(|(n, pct)| (n, Some(*pct))),
        ) {
            let mut matches = self.benchmarks.iter().filter(|row| {
                row.benchmark == *name
                    || name
                        .strip_prefix(&row.name)
                        .and_then(|rest| rest.strip_prefix("::"))
                        == Some(&row.benchmark)
            });
            let Some(row) = matches.next() else {
                anyhow::bail!("no benchmark matches allowance for {name}");
            };
            ensure!(
                matches.next().is_none(),
                "ambiguous allowance for {name}, specify CRATE::BENCH"
            );
            ensure!(
                exceptions
                    .insert((&row.name, &row.benchmark), pct)
                    .is_none(),
                "duplicate allowance for {name}"
            );
        }
        let mut failed = String::new();
        for row in &self.benchmarks {
            let name = &row.benchmark;
            let allowance = exceptions.get(&(&row.name, name));
            let Some(base) = &row.other else {
                if allowance == Some(&None) {
                    eprintln!("allowed new benchmark {name}");
                } else {
                    writeln!(
                        failed,
                        "{0} {name} missing from {commit} (use --allow-new '{0}::{name}')",
                        row.name
                    )?;
                }
                continue;
            };
            let (head, base) = (row.cost.cost, base.cost.cost);
            let delta = head.saturating_sub(base) as f64 * 100.0 / base as f64;
            let max = if let Some(Some(pct)) = allowance {
                ensure!(
                    delta > limit,
                    "{name} is within {limit}%, remove --allow-regression"
                );
                ensure!(*pct > limit, "override for {name} must exceed {limit}%");
                eprintln!("allowed regression for {name} up to {pct}% (global {limit}%)");
                *pct
            } else {
                ensure!(
                    allowance.is_none(),
                    "{name} is present in {commit}, remove --allow-new"
                );
                limit
            };
            if delta > max {
                writeln!(
                    failed,
                    "{} {name}: base {base}, head {head}, +{delta:.4}% exceeds {max}%\n  just rs-inspect {} --base {commit}",
                    row.name, row.name
                )?;
            }
        }
        ensure!(failed.is_empty(), "instruction gate failed:\n{failed}");
        Ok(())
    }

    /// A table for people, with a mean for each crate.
    pub fn text(&self) -> Result<String> {
        let mut text = String::new();
        let against = match &self.base {
            Some(it) => format!("{it:.12}"),
            None => "original".to_owned(),
        };
        let mut names: Vec<_> = self.benchmarks.iter().map(|it| &it.name).collect();
        names.dedup();
        writeln!(
            text,
            "`snek rs` → `rustc`: {} of each benchmark",
            self.unit.word()
        )?;
        for name in names {
            let own = self.benchmarks.iter().filter(|it| it.name == *name);
            let has_clock = self.unit == Unit::CpuNanoseconds;
            let head = [name, &against, "port", "change"];
            let mut header = row(head, [&against, "port"], has_clock);
            if self.base.is_some() {
                header.extend(["port / base".to_owned(), "port / original".to_owned()]);
            }
            let mut rows = vec![header];
            let mut pairs = Vec::new();
            for it in own {
                let other = it.other.as_ref().map(|it| it.cost);
                pairs.extend(other.map(|other| (it.cost.cost, other.cost)));
                let change = change(it.cost, other.as_ref());
                let mut row = vec![
                    it.benchmark.clone(),
                    shown(other),
                    shown(Some(it.cost)),
                    change,
                ];
                row.extend(clock([other, Some(it.cost)], has_clock));
                if self.base.is_some() {
                    row.push(
                        it.port_over_base
                            .map_or_else(|| "new".to_owned(), |v| format!("{v:.4}")),
                    );
                    row.push(format!("{:.4}", it.port_over_original));
                }
                rows.push(row);
            }
            write!(text, "\n{}", columns(&rows))?;
            let size = self
                .text_bytes
                .get(name)
                .with_context(|| format!("no .text size for {name}"))?;
            write!(text, "generated .text: {} bytes", size.head)?;
            if let Some(base) = size.base {
                write!(text, " (base {base} bytes)")?;
            }
            writeln!(text)?;
            if !pairs.is_empty() {
                let ratio = mean_ratio(pairs.iter().copied())?;
                writeln!(
                    text,
                    "port / {against}: {ratio:.2}, the geometric mean of {}",
                    pairs.len()
                )?;
            }
        }
        if !self.without.is_empty() {
            writeln!(
                text,
                "\nNothing to compare with: {}",
                self.without.join(", ")
            )?;
        }
        Ok(text)
    }
}
