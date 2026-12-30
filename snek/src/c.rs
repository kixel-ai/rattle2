//! `snek c`: libraries that C calls, which `mir2llvm` and LLVM make of proven MIR with no Rust in between.

use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, bail};
use clap::Args;
use mir2llvm::library::{self, Library};
use mir2llvm::node::Host;
use mir2llvm::python::Abi;
use mir2llvm::{Facts, Options, Target};
use rattle_ir::proof;
use snek::manifest::{C, Manifest};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Far more than any crate needs, so that nothing waits for a program that hangs.
const LIMIT: Duration = Duration::from_secs(3600);

#[derive(Args)]
pub struct Task {
    /// Programs with a [c] in their snek.toml, all for one library
    #[arg(value_name = "CRATE", required = true)]
    programs: Vec<String>,
    /// Name the library so instead of after the first crate
    #[arg(long)]
    name: Option<String>,
    /// Write it there instead of .tmp/c/NAME
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Make it for this target, such as windows-x64, or for `all`, each in a folder of its name. Without one it is for this host
    #[arg(long = "target", value_name = "TARGET", value_parser = targets)]
    targets: Vec<Targets>,
    /// How far LLVM optimizes it, from 0 to 3
    #[arg(long, value_name = "LEVEL", default_value_t = 3, value_parser = clap::value_parser!(u32).range(0..=3))]
    level: u32,
    /// Write beside it what a debugger and a crash report need, by the lines that `snek fetch` gets of each crate
    #[arg(long)]
    debug: bool,
    /// Say which vector operations go lane by lane, and why, with their lines for a crate that has a lines.sha256
    #[arg(long)]
    simd_report: bool,
    /// Make the extension of CPython that the crate has a [c.python] for, for each CPython from 3.11 on with a GIL, or as `abi3t` for
    /// each from 3.15 on. It exports only what CPython looks for
    #[arg(long, value_name = "ABI")]
    python: Option<Abi>,
    /// Make the Node-API addon that the crate has a [c.node] for, as NAME.node, which Node, Bun and Deno load
    #[arg(long, conflicts_with = "python")]
    node: bool,
    /// Have AddressSanitizer look at each access, for tests on this host
    #[arg(long, conflicts_with = "targets")]
    sanitize: bool,
}

#[derive(Clone)]
struct Targets(Vec<Target>);

fn targets(name: &str) -> Result<Targets, String> {
    Ok(Targets(match name {
        "all" => Target::ALL.into(),
        _ => vec![Target::named(name)?],
    }))
}

pub fn run(task: Task) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let name = match (&task.name, task.programs.first()) {
        (Some(it), _) | (None, Some(it)) => it.clone(),
        (None, None) => bail!("which crate?"),
    };
    let is_plain = |it: char| it.is_ascii_alphanumeric() || it == '_' || it == '-';
    if name.is_empty() || !name.chars().all(is_plain) {
        bail!("no library can be named `{name}`");
    }
    let out = match &task.out {
        Some(it) => it.clone(),
        None => repo.root.join(".tmp/c").join(&name),
    };
    if task.targets.is_empty() {
        let host = Target::host().context("this host needs a --target")?;
        return build(&repo, &manifest, &task, &name, host, &out);
    }
    for target in task.targets.iter().flat_map(|it| &it.0) {
        let out = out.join(target.name());
        build(&repo, &manifest, &task, &name, *target, &out)
            .with_context(|| format!("for {}", target.name()))?;
    }
    Ok(())
}

/// Makes the libraries for one target.
fn build(
    repo: &Repo,
    manifest: &Manifest,
    task: &Task,
    name: &str,
    target: Target,
    out: &Path,
) -> Result<()> {
    let options = Options {
        target,
        facts: Facts::ALL,
        has_debug: task.debug,
        is_sanitized: task.sanitize,
        has_simd_report: task.simd_report,
        ..Options::default()
    };
    let mut library = Library {
        name,
        root: &repo.root,
        modules: Vec::new(),
        sources: Vec::new(),
        exports: BTreeSet::new(),
        host: BTreeSet::new(),
        may_take: BTreeSet::new(),
        dlls: BTreeMap::new(),
        level: task.level,
        limit: LIMIT,
    };
    for program in &task.programs {
        let (folder, c) = of(manifest, program)?;
        let folder = repo.folder(folder);
        let binding = mir2llvm::Binding::from(c);
        let module = library::module(&folder, &binding, &options);
        let mut module = module.map_err(|it| anyhow!("{program}: {it}"))?;
        if task.simd_report {
            let count = module.scalarized.len();
            println!(
                "{program} for {}: {count} vector operations go lane by lane",
                target.name()
            );
            module.scalarized.iter().for_each(|it| println!("  {it}"));
        }
        if let Some(abi) = task.python {
            let tables = c.python.as_ref();
            let tables = tables.with_context(|| format!("{program} has no [c.python]"))?;
            let package = proof::package(&folder).map_err(|it| anyhow!(it))?;
            let entry = mir2llvm::python::add(
                tables,
                &mut module,
                target,
                &binding,
                &package,
                &c.host,
                abi,
            );
            library.extend(entry.map_err(|it| anyhow!("{program}: {it}"))?);
            library.modules.push(module);
            continue;
        }
        let host = task.node.then_some(Host::Process);
        if let Some(host) = host {
            if target.is_windows() {
                bail!(
                    "Node-API addons are unsupported on {} until Windows delay-load linking exists",
                    target.name()
                );
            }
            let addon = c.node.as_ref();
            let addon = addon.with_context(|| format!("{program} has no [c.node]"))?;
            let package = proof::package(&folder).map_err(|it| anyhow!(it))?;
            let calls = mir2llvm::node::add(
                addon,
                &mut module,
                target,
                &binding,
                &package.interface,
                host,
            );
            library
                .may_take
                .extend(calls.map_err(|it| anyhow!("{program}: {it}"))?);
            for it in host.entries() {
                if !library.exports.insert(it) {
                    bail!("an addon has the functions of one crate");
                }
            }
            library.modules.push(module);
            continue;
        }
        library.modules.push(module);
        library
            .sources
            .extend(c.sources.iter().map(|it| folder.join(it)));
        library.host.extend(c.host.iter().cloned());
        for it in binding.exports.into_values() {
            if !library.exports.insert(it.clone()) {
                bail!("two of these crates export {it}");
            }
        }
    }
    let mut built = library.build(&options, out).map_err(|it| anyhow!(it))?;
    // All three tell an addon by this name, and CPython an extension on Windows.
    let named = match task.python {
        _ if task.node => Some("node"),
        Some(_) if target.is_windows() => Some("pyd"),
        _ => None,
    };
    if let Some(extension) = named {
        let addon = out.join(format!("{name}.{extension}"));
        fs::rename(&built.shared, &addon).with_context(|| addon.display().to_string())?;
        built.shared = addon;
    }
    let all = [built.shared]
        .into_iter()
        .chain([built.archive])
        .chain(built.import);
    for path in all.chain(built.symbols) {
        let size = size(&path)?;
        println!("wrote {}, of {size} bytes", path.display());
    }
    // Rattle's verdict is about the bodies that these take the place of.
    for program in &task.programs {
        let (folder, c) = of(manifest, program)?;
        if !c.imports.is_empty() {
            println!(
                "conditional: what is proven holds here if C keeps the {} contracts in {}/imports.axioms",
                c.imports.len(),
                repo.path(folder)
            );
        }
    }
    Ok(())
}

/// The bytes of a file, or of all files in a folder, as Apple's symbols are one.
fn size(path: &Path) -> Result<u64> {
    let about = fs::metadata(path)?;
    if !about.is_dir() {
        return Ok(about.len());
    }
    let inside = fs::read_dir(path)?;
    inside.map(|it| size(&it?.path())).sum()
}

/// The folder in rattle/ of a crate, and what C calls of it.
fn of<'t>(manifest: &'t Manifest, program: &str) -> Result<(&'t str, &'t C)> {
    let folder = manifest.folder(program)?;
    let c = manifest.c(folder);
    let c = c.with_context(|| format!("{}/snek.toml has no [c]", manifest.path(folder)))?;
    Ok((folder, c))
}
