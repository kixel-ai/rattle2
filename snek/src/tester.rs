//! `snek test`: builds and tests the crates in generated/ and those that use them, on each target. What decides is
//! `snek::testing`, and this does it.

mod attempt;
mod checkout;
mod miri;
mod passes;
mod process;
mod scratch;
#[cfg(test)]
mod test;

use crate::repo::Repo;
use crate::store::Limits;
use anyhow::{Context, Result, anyhow, bail, ensure};
use attempt::{Tester, Tried};
use checkout::{Checkout, Written};
use clap::Args;
use passes::Passes;
use process::{Environment, Processes, inherited};
use scratch::Scratch;
use snek::Digest;
use snek::testing::targets::{Host, INTERPRETER, Target, Tool, choose, named};
use snek::testing::workspace::TRANSLATOR;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;

#[derive(Args)]
pub struct Words {
    /// Only these packages, such as `slab`, or `mir2rs` for its runtime
    #[arg(value_name = "CRATE")]
    pub crates: Vec<String>,
    /// Only on these targets: host, asan, tsan, wasm32, armv7, miri, interp, or one that host has, such as avx2
    #[arg(long = "target", value_name = "TARGET", value_delimiter = ',')]
    pub targets: Vec<String>,
    /// Take no earlier pass, and record none
    #[arg(long, env = "RATTLE2_NO_CACHE", value_parser = clap::builder::FalseyValueParser::new())]
    pub no_cache: bool,
    /// Run Cargo with these arguments in this folder instead, as the one target does. No pass counts
    #[arg(last = true, value_name = "CARGO_ARGUMENT", conflicts_with = "crates")]
    pub cargo: Vec<OsString>,
}

impl Words {
    /// Whether Rattle's own interpreter runs the crates too.
    pub fn is_interpreted(&self) -> bool {
        self.targets.iter().any(|it| it == INTERPRETER)
    }

    /// Fails before anything runs if this host can't run one of the targets.
    pub fn check(&self) -> Result<()> {
        if self.cargo.is_empty() {
            choose(&host(&inherited())?.0, &self.targets)?;
        }
        Ok(())
    }

    /// Whether there is anything else to do.
    pub fn is_only_interpreted(&self) -> bool {
        self.is_interpreted() && self.targets.iter().all(|it| it == INTERPRETER)
    }
}

/// This host, and what its rustc says of itself.
fn host(environment: &Environment) -> Result<(Host, String)> {
    let mut rustc = process::command(environment, OsStr::new("rustc"), &BTreeMap::new());
    let said = rustc.arg("-vV").output().context("can't start rustc")?;
    ensure!(said.status.success(), "rustc doesn't say its version");
    let said = String::from_utf8(said.stdout)?;
    let triple = said.lines().find_map(|it| it.strip_prefix("host: "));
    let host = Host {
        arch: std::env::consts::ARCH,
        os: std::env::consts::OS,
        triple: triple.context("rustc doesn't name its host")?.to_owned(),
    };
    Ok((host, said))
}

/// Runs Cargo as a target does, with someone's own arguments, such as on tests of other repositories.
fn run_cargo(words: &Words) -> Result<ExitCode> {
    use std::os::unix::process::CommandExt;
    let [name] = &words.targets[..] else {
        bail!("say with one --target how Cargo runs");
    };
    let environment = inherited();
    let host = host(&environment)?.0;
    let target = named(&host, name)?;
    let mut cargo = match target.tool {
        Tool::Cargo => process::command(&environment, OsStr::new("cargo"), &target.environment),
        Tool::Miri => {
            let has = |start: &str| {
                let mut words = words.cargo.iter().map(|it| it.to_string_lossy());
                words.any(|it| it.starts_with(start))
            };
            ensure!(
                !(has("--workspace") && (has("-p") || has("--package"))),
                "Cargo ignores -p next to --workspace, and all tests would run; select a crate with -E 'package(NAME)'"
            );
            miri::cargo(&environment, &Repo::find()?.root, &target)?
        }
    };
    if let (Some(triple), Tool::Cargo) = (&target.triple, target.tool) {
        cargo.env("CARGO_BUILD_TARGET", triple);
    }
    if let (Some(emulator), Tool::Cargo) = (target.emulator, target.tool) {
        let triple = target.triple.as_ref().unwrap_or(&host.triple);
        let name = triple.to_uppercase().replace('-', "_");
        cargo
            .env(format!("CARGO_TARGET_{name}_RUNNER"), emulator)
            .env("RATTLE2_EMULATOR", emulator);
    }
    if let Some(it) = target.cpu {
        cargo.env("QEMU_CPU", it);
    }
    process::leave_no_cores()?;
    // What comes after `--` is for the tests.
    let own = words.cargo.iter().take_while(|it| *it != "--");
    let rest = words.cargo.iter().skip_while(|it| *it != "--");
    let error = cargo.args(own).args(&target.arguments).args(rest).exec();
    Err(anyhow!(error).context("can't start Cargo"))
}

/// The packages that these words name.
fn packages(checkout: &Checkout, words: &[String]) -> Result<BTreeSet<String>> {
    let members = checkout.workspace.members();
    let mut found = BTreeSet::new();
    for word in words {
        let name = if members.contains(word) {
            word.as_str()
        } else {
            let folder = checkout.manifest.folder(word)?;
            let package = checkout.manifest.program_in(folder);
            package.with_context(|| {
                format!("{} has no Rust to test", checkout.manifest.path(folder))
            })?
        };
        ensure!(
            name == TRANSLATOR || !checkout.workspace.is_tool(name),
            "`{name}` has no test that a target is about; run `cargo test -p {name}`"
        );
        ensure!(
            members.contains(name),
            "the workspace has no crate `{name}`"
        );
        found.insert(name.to_owned());
    }
    Ok(found)
}

/// Something that passes or fails by itself on a target.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Crate(String),
    /// A crate that only has to build where the tests of others run.
    Build(String),
    Runtime,
    Refusal(&'static str),
}

impl std::fmt::Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Part::Crate(it) => f.write_str(it),
            Part::Build(it) => write!(f, "{it} (only built)"),
            Part::Runtime => f.write_str(TRANSLATOR),
            Part::Refusal(it) => write!(f, "no {it}"),
        }
    }
}

/// All that a target tests, of these packages, or of all if there are none. The tests of a package that someone names always run.
fn parts(
    checkout: &Checkout,
    target: &Target,
    packages: &BTreeSet<String>,
) -> Result<BTreeSet<Part>> {
    let is_chosen = |it: &str| packages.is_empty() || packages.contains(it);
    let members = checkout.workspace.members();
    let tools: BTreeSet<_> = members
        .iter()
        .filter(|it| checkout.workspace.is_tool(it))
        .cloned()
        .collect();
    let without: BTreeSet<_> = members
        .iter()
        .filter(|it| {
            let selected = checkout.workspace.metadata_targets(it);
            !selected.is_empty() && !selected.iter().any(|name| name == target.name)
        })
        .cloned()
        .collect();
    let crates = target.crates_with_tools(&checkout.manifest, &members, &tools, &without)?;
    let run: BTreeSet<_> = matches!(target.name, "wasm32" | "armv7")
        .then(|| {
            members
                .iter()
                .filter(|it| {
                    checkout
                        .workspace
                        .folder(it)
                        .ok()
                        .is_some_and(|folder| checkout.manifest.test_32bit(folder))
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let only_built = target.only_built(&crates, &run)?;
    let mut parts: BTreeSet<_> = crates
        .into_iter()
        .filter(|it| is_chosen(it))
        .map(|it| {
            if packages.is_empty() && only_built.contains(&it) {
                Part::Build(it)
            } else {
                Part::Crate(it)
            }
        })
        .collect();
    if target.runtime.is_some() && is_chosen(TRANSLATOR) {
        parts.insert(Part::Runtime);
    }
    parts.extend(target.refuses.filter(|it| is_chosen(it)).map(Part::Refusal));
    Ok(parts)
}

/// Tests what didn't pass before, prints what it did, and says whether all is well.
fn gate(
    tester: &Tester,
    passes: &Passes,
    target: &Target,
    parts: BTreeSet<Part>,
    written: &BTreeMap<bool, Written>,
) -> Result<bool> {
    let checkout = tester.checkout;
    let how = passes.of_target(target);
    let own = written.get(&target.is_for_size());
    let own = own.context("no Rust was written")?;
    let mut keys: BTreeMap<Part, Digest> = BTreeMap::new();
    for part in parts {
        let key = match &part {
            Part::Crate(it) => passes.of_crate(checkout, it, own, &how, &[])?,
            Part::Build(it) => passes.of_crate(checkout, it, own, &how, &["built"])?,
            Part::Runtime => passes.of_runtime(checkout, &how)?,
            Part::Refusal(it) => passes.of_crate(checkout, it, own, &how, &["refused"])?,
        };
        keys.insert(part, key);
    }
    let count = keys.len();
    keys.retain(|_, it| !passes.has(*it));
    let name = target.name;
    if keys.is_empty() {
        println!("{name}: all {count} passed before");
        return Ok(true);
    }
    let mut tried = Tried::default();
    for part in keys.keys() {
        match part {
            Part::Crate(it) => {
                tried.crates.insert(it.clone());
            }
            Part::Build(it) => {
                tried.only_built.insert(it.clone());
            }
            Part::Runtime => tried.has_runtime = true,
            Part::Refusal(it) => tried.refused = Some(it),
        }
    }
    let outcome = tester.attempt(target, &tried, own)?;
    let mut passed: Vec<_> = outcome
        .passed
        .into_iter()
        .map(|it| {
            if it == TRANSLATOR {
                Part::Runtime
            } else {
                Part::Crate(it)
            }
        })
        .collect();
    passed.extend(outcome.built.into_iter().map(Part::Build));
    let refused = tried.refused.filter(|_| outcome.has_refused);
    passed.extend(refused.map(Part::Refusal));
    if checkout.is_unchanged() {
        for it in &passed {
            let key = keys.get(it).with_context(|| format!("{it} has no key"))?;
            passes.record(*key, &format!("{name} {it}"))?;
        }
    } else if !passed.is_empty() {
        println!("{name}: a file changed meanwhile, so none of these passes count for a later run");
    }
    let mut problems = outcome.problems;
    // Whatever went wrong, what didn't pass is never taken for a pass.
    if problems.is_empty() && passed.len() != keys.len() {
        problems.push(format!("only {} of {} passed", passed.len(), keys.len()));
    }
    if !problems.is_empty() {
        println!("{name}: FAILED\n{}", problems.join("\n"));
        return Ok(false);
    }
    let did = if target.is_only_built {
        "built".to_owned()
    } else {
        format!("{} tests of", outcome.count)
    };
    let shown: Vec<_> = passed.iter().map(Part::to_string).collect();
    println!(
        "{name}: {did} {}. {} others passed before",
        shown.join(", "),
        count.saturating_sub(keys.len())
    );
    Ok(true)
}

/// Runs the tests that these words ask for. `caches` is the folder with all caches of this user.
pub fn run(words: &Words, caches: &Path, limits: Limits) -> Result<ExitCode> {
    if !words.cargo.is_empty() {
        return run_cargo(words);
    }
    let mut environment = inherited();
    let (host, rustc) = host(&environment)?;
    let chosen = choose(&host, &words.targets)?;
    let repo = Repo::find()?;
    let cpus = thread::available_parallelism()?.get();
    let scratch = Scratch::new(&repo.root, cpus)?;
    scratch.join(&mut environment);
    let folder: PathBuf = scratch.folder.clone();
    let processes = Processes::new(environment, move || scratch::remove(&folder))?;
    let checkout = Checkout::open(repo, &processes)?;
    let miri = chosen.targets.iter().find(|it| it.tool == Tool::Miri);
    let miri = miri.map(|it| miri::version(&processes, &checkout.root, it));
    let passes = Passes::new(
        caches.join("rattle2-ci"),
        words.no_cache,
        &checkout,
        &processes,
        &rustc,
        miri.transpose()?.unwrap_or_default(),
    )?;
    // With more, they slow each other down, and all take a third more CPU time.
    let translators = cpus.div_euclid(4).max(2);
    let tester = Tester {
        checkout: &checkout,
        processes: &processes,
        scratch: &scratch,
        is_arm_linux: host.arch == "aarch64" && host.os == "linux",
        lanes: cpus.div_euclid(8).max(2),
    };
    if !chosen.skipped.is_empty() {
        let skipped = chosen
            .skipped
            .iter()
            .map(|it| format!("\n  {}: {}", it.0, it.1));
        println!(
            "{} of {} targets are skipped on this host{}",
            chosen.skipped.len(),
            chosen.skipped.len().saturating_add(chosen.targets.len()),
            skipped.collect::<String>()
        );
    }
    let packages = packages(&checkout, &words.crates)?;
    let mut jobs = Vec::new();
    for it in &chosen.targets {
        let parts = parts(&checkout, it, &packages)?;
        if parts.is_empty() {
            let names: Vec<_> = packages.iter().map(String::as_str).collect();
            // Someone who names a target wants a test there.
            let is_asked = words.targets.iter().any(|word| word == it.name);
            ensure!(!is_asked, "{} has no test of {}", it.name, names.join(", "));
        } else {
            jobs.push((it, parts));
        }
    }
    for it in &packages {
        let is_tested = jobs.iter().any(|(_, parts)| {
            parts.contains(&Part::Crate(it.clone()))
                || (it == TRANSLATOR && parts.contains(&Part::Runtime))
                || parts
                    .iter()
                    .any(|part| matches!(part, Part::Refusal(name) if name == it))
        });
        ensure!(is_tested, "none of these targets tests {it}");
    }
    let mut written = BTreeMap::new();
    for is_for_size in [false, true] {
        if jobs.iter().any(|it| it.0.is_for_size() == is_for_size) {
            written.insert(
                is_for_size,
                checkout.translate(is_for_size, translators, &packages, limits)?,
            );
        }
    }
    let results: Vec<_> = thread::scope(|scope| {
        let (tester, passes, written) = (&tester, &passes, &written);
        let lanes = jobs.into_iter().map(|(target, parts)| {
            let lane = scope.spawn(move || gate(tester, passes, target, parts, written));
            (target.name, lane)
        });
        let lanes: Vec<_> = lanes.collect();
        let ended = lanes.into_iter().map(|(name, it)| {
            let ended = it.join().unwrap_or_else(|_| Err(anyhow!("it panicked")));
            ended.with_context(|| name.to_owned())
        });
        ended.collect()
    });
    passes.forget();
    let (mut is_good, mut broken) = (true, Vec::new());
    for it in results {
        match it {
            Ok(it) => is_good &= it,
            Err(error) => broken.push(format!("{error:#}")),
        }
    }
    std::io::stdout().flush()?;
    ensure!(broken.is_empty(), "{}", broken.join("\n"));
    Ok(if is_good {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
