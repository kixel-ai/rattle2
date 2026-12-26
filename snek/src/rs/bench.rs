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
use snek::manifest::{self, Manifest, name_of};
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
    /// Compare the ports with those of this commit instead of with their originals
    #[arg(long, value_name = "COMMIT")]
    base: Option<String>,
    /// Take the CPU time of all their threads on this host instead, which moves with its load, also of those that run many
    #[arg(long)]
    wall: bool,
    /// Print everything as JSON
    #[arg(long)]
    pub json: bool,
}

/// A benchmark of a port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Row {
    #[serde(rename = "crate")]
    name: String,
    benchmark: String,
    #[serde(flatten)]
    cost: Cost,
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
    /// The programs that have nothing to compare.
    without: Vec<String>,
}

/// One `[[bench]]` of a package, and the crates whose ports it runs.
pub(super) type Targets<'a> = BTreeMap<(&'a str, &'a str), Vec<(&'a str, &'a manifest::Bench)>>;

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
            without.push(name_of(folder).to_owned());
        }
        for it in benches {
            let target = targets.entry((&it.package, &it.name)).or_default();
            target.push((name_of(folder), it));
        }
    }
    Ok((targets, without))
}

pub fn run(repo: &Repo, manifest: &Manifest, words: &Bench) -> Result<Report> {
    let (targets, without) = targets(manifest, &words.crates)?;
    let base = words
        .base
        .as_ref()
        .map(|it| Base::new(repo, it, words.wall));
    let mut base = base.transpose()?;
    let mut rows = Vec::new();
    for ((package, target), crates) in &targets {
        // What only threads have is empty without a clock.
        let mut wanted = Vec::new();
        for (name, it) in crates {
            let pairs = it.compared(name, words.wall);
            if !pairs.is_empty() {
                wanted.push((*name, pairs));
            }
        }
        if wanted.is_empty() {
            continue;
        }
        let harness = harness(crates)?;
        upstream::prepare(&repo.root, manifest, harness)?;
        let here = Swole::new(&repo.root, package, target, words.wall)?;
        let mut pairs = Vec::new();
        for (name, wanted) in &wanted {
            let paired = bench::paired(&here.names, wanted)
                .with_context(|| format!("the benches of {name}, in {package}"))?;
            pairs.extend(paired.into_iter().map(|it| (*name, it)));
        }
        let ports = pairs.iter().map(|(_, [port, _])| port);
        let originals = pairs.iter().map(|(_, [_, original])| original);
        let (now, others) = match &mut base {
            None => (here.costs(&ports.chain(originals).collect())?, None),
            Some(base) => {
                let ports = ports.collect();
                let there = base.costs(package, target, harness, &ports)?;
                (here.costs(&ports)?, Some(there))
            }
        };
        for (name, [port, original]) in pairs {
            let cost = now
                .get(&port)
                .with_context(|| format!("swole left out {port}"))?;
            let other = match &others {
                Some(it) => it.get(&port).map(|it| (&port, it)),
                None => Some((
                    &original,
                    now.get(&original).context("swole left out an original")?,
                )),
            };
            rows.push(Row {
                name: name.to_owned(),
                cost: *cost,
                other: other.map(|(benchmark, cost)| Other {
                    benchmark: benchmark.clone(),
                    cost: *cost,
                }),
                benchmark: port,
            });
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
        without,
    })
}

/// What each benchmark costs, by its name without its file.
type Costs = BTreeMap<String, Cost>;

/// The commit to compare with. Its files are only fetched and built for what no earlier run counted.
struct Base<'a> {
    repo: &'a Repo,
    commit: String,
    by_clock: bool,
    tree: Option<Tree>,
    store: Store,
    /// All that decides its counts apart from its files.
    tools: Vec<String>,
}

impl<'a> Base<'a> {
    fn new(repo: &'a Repo, name: &str, by_clock: bool) -> Result<Self> {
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
            tree: None,
            store: Store::open(&crate::cache()?, SystemTime::now())?,
            tools,
        })
    }

    /// Of those that the commit has.
    fn costs(
        &mut self,
        package: &str,
        target: &str,
        harness: &str,
        names: &BTreeSet<&String>,
    ) -> Result<Costs> {
        const COSTS: &str = "costs";
        let tools = self.tools.iter().map(String::as_str);
        let parts = ["snek rs bench --base", &self.commit, package, target]
            .into_iter()
            .chain(tools);
        let parts = parts.chain(names.iter().map(|it| it.as_str()));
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
                fetch_mir(&tree.repo()?, fallback.as_deref())
                    .with_context(|| format!("can't build {}", self.commit))?;
                tree
            }
        };
        let root = tree.repo()?.root;
        self.tree = Some(tree);
        let mut costs = Costs::new();
        if has(&root, package, target) {
            let repo = Repo::at(root.clone())?;
            upstream::prepare(&root, &repo.manifest()?, harness)
                .with_context(|| format!("can't build {}", self.commit))?;
            let there = Swole::new(&root, package, target, self.by_clock);
            let there = there.with_context(|| format!("{package} of {}", self.commit))?;
            let known = names.iter().copied().filter(|it| there.names.contains(it));
            costs = there.costs(&known.collect())?;
        }
        if !self.by_clock {
            let digest = self.store.add_bytes(&serde_json::to_vec(&costs)?)?;
            let step = format!("{target}.base");
            self.store
                .keep(key, &step, &[(COSTS.to_owned(), digest)].into())?;
        }
        Ok(costs)
    }
}

/// The folder in parity/ whose sources a target builds, by what its crates say.
pub(super) fn harness<'a>(crates: &[(&str, &'a snek::manifest::Bench)]) -> Result<&'a str> {
    let mut found = crates.iter().map(|it| it.1.sources());
    let first = found.next().context("a target is of a crate")?;
    ensure!(
        found.all(|it| it == first),
        "two crates name other sources for one target than {first}"
    );
    Ok(first)
}

/// Gets the MIR that a commit's builds read, which has the hashes that it says.
/// When an older commit predates `mir_url` in `snek.toml`, falls back to the current checkout's `mir_url`.
pub(super) fn fetch_mir(repo: &Repo, fallback_mir_url: Option<&str>) -> Result<()> {
    let manifest = repo.manifest()?;
    let folders = crate::programs(&manifest, &[])?;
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
        costs_in(&fs::read_to_string(report)?, self.by_clock)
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

impl Report {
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
            let mut rows = vec![row(head, [&against, "port"], has_clock)];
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
                rows.push(row);
            }
            write!(text, "\n{}", columns(&rows))?;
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
