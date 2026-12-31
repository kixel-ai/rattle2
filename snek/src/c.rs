//! `snek c`: libraries that C calls, which `mir2llvm` and LLVM make of proven MIR with no Rust in between.

use crate::repo::Repo;
use crate::tools_bundle::ToolsBundle;
use anyhow::{Context, Result, anyhow, bail};
use clap::Args;
use mir2llvm::library::{self, Library};
use mir2llvm::node::Host;
use mir2llvm::python::Abi;
use mir2llvm::{Facts, NativeOptions, NativeTarget};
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
    /// Allow using stale MIR for local debugging.
    #[arg(long)]
    allow_stale_mir: bool,
}

#[derive(Clone)]
struct Targets(Vec<NativeTarget>);

fn targets(name: &str) -> Result<Targets, String> {
    Ok(Targets(match name {
        "all" => NativeTarget::ALL.into(),
        _ => vec![NativeTarget::named(name)?],
    }))
}

pub fn run(task: Task) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let folders: Vec<_> = task
        .programs
        .iter()
        .map(|name| crate::affected::named(&repo, &manifest, name))
        .collect::<Result<_>>()?;
    let chains: Vec<_> = folders.iter().filter_map(|it| manifest.chain(it)).collect();
    let generated = crate::glue::among(&manifest, chains.iter().flatten().map(String::as_str));
    crate::glue::write_all(&repo, &manifest, &generated)?;
    if !task.allow_stale_mir {
        let names: Vec<_> = task.programs.clone();
        crate::ensure_named_fresh(&repo, &manifest, &names)?;
    }
    let name = match (&task.name, task.programs.first()) {
        (Some(it), _) | (None, Some(it)) => it.clone(),
        (None, None) => bail!("which crate?"),
    };
    let is_plain = |it: char| it.is_ascii_alphanumeric() || it == '_' || it == '-';
    if name.is_empty() || !name.chars().all(is_plain) {
        bail!("no library can be named `{name}`");
    }
    if task.python.is_some() && task.programs.len() > 1 {
        bail!("--python accepts one program so its module symbol cannot be overwritten");
    }
    if task.python.is_some() || task.node {
        for program in &task.programs {
            let (_, c) = of(&manifest, program)?;
            if !c.sources.is_empty() {
                bail!("{program} has c.sources, which --python/--node would ignore");
            }
            if c.jni {
                bail!("{program} has c.jni, which conflicts with --python/--node");
            }
            let expected = match (&task.python, task.node) {
                (Some(_), false) => {
                    let extension = c
                        .python
                        .as_ref()
                        .with_context(|| format!("{program} has no [c.python]"))?;
                    python_exports(extension)
                }
                (None, true) => {
                    let addon = c
                        .node
                        .as_ref()
                        .with_context(|| format!("{program} has no [c.node]"))?;
                    addon_exports(addon)
                }
                _ => unreachable!(),
            };
            if let Some(path) = c
                .exports
                .keys()
                .find(|path| !expected.contains(path.as_str()))
            {
                bail!("{program} has c.exports entry {path}, which --python/--node does not use");
            }
        }
    }
    let out = match &task.out {
        Some(it) => it.clone(),
        None => repo.root.join(".tmp/c").join(&name),
    };
    let host = NativeTarget::host();
    let targets: Vec<_> = if task.targets.is_empty() {
        vec![host.context("this host needs a --target")?]
    } else {
        task.targets.iter().flat_map(|it| &it.0).copied().collect()
    };
    let mut has_drivers = false;
    for program in &task.programs {
        has_drivers |= self::has_drivers(&manifest, program)?;
    }
    let needs: BTreeSet<_> = targets
        .iter()
        .flat_map(|it| library::needs(&options(&task, *it), has_drivers))
        .collect();
    let tools = ToolsBundle::of(Some(manifest.root()), crate::cache()?);
    tools.ready(&Vec::from_iter(needs))?;
    if let (true, [host]) = (task.targets.is_empty(), targets.as_slice()) {
        return build(&repo, &manifest, &task, &name, *host, &out);
    }
    for target in targets {
        let out = out.join(target.name());
        build(&repo, &manifest, &task, &name, target, &out)
            .with_context(|| format!("for {}", target.name()))?;
    }
    Ok(())
}

fn options(task: &Task, target: NativeTarget) -> NativeOptions {
    NativeOptions {
        facts: Facts::ALL,
        has_debug: task.debug,
        is_sanitized: task.sanitize,
        has_simd_report: task.simd_report,
        ..NativeOptions::new(target)
    }
}

/// Makes the libraries for one target.
fn build(
    repo: &Repo,
    manifest: &Manifest,
    task: &Task,
    name: &str,
    target: NativeTarget,
    out: &Path,
) -> Result<()> {
    let options = options(task, target);
    let mut library = Library {
        name,
        root: &repo.root,
        modules: Vec::new(),
        sources: Vec::new(),
        drivers: BTreeSet::new(),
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
        if c.exports.is_empty() {
            bail!(
                "{program} is a driver facade. Build its generated glue with `snek c {program}_c`"
            );
        }
        library.drivers.extend(c.drivers.iter().map(PathBuf::from));
        let mut binding = mir2llvm::Binding::from(c);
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
        // Translation checked every import, including the driver's. Only the
        // host imports and runtime adapters belong in the extension tables.
        if !c.drivers.is_empty() && (task.python.is_some() || task.node) {
            binding
                .imports
                .retain(|_, symbol| symbol.starts_with("mir2llvm_") || c.host.contains(symbol));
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
            library
                .extend(entry.map_err(|it| anyhow!("{program}: {it}"))?)
                .map_err(|it| anyhow!("{program}: {it}"))?;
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

/// Whether a crate's library also links what Cargo builds.
pub(crate) fn has_drivers(manifest: &Manifest, program: &str) -> Result<bool> {
    Ok(!of(manifest, program)?.1.drivers.is_empty())
}

fn python_exports(extension: &mir2llvm::python::Extension) -> BTreeSet<&str> {
    let mut paths = BTreeSet::from(["cpython::init"]);
    paths.extend(extension.execute.iter().map(String::as_str));
    paths.extend(extension.end.iter().map(String::as_str));
    paths.extend(extension.buffer.iter().map(String::as_str));
    paths.extend(extension.release.iter().map(String::as_str));
    paths.extend(extension.functions.iter().map(|it| it.path.as_str()));
    paths.extend(extension.attached.iter().map(|it| it.path.as_str()));
    for class in &extension.classes {
        paths.extend(class.methods.iter().map(|it| it.path.as_str()));
        paths.extend(class.repr.iter().map(String::as_str));
        paths.extend(class.compare.iter().map(String::as_str));
        paths.extend(class.hash.iter().map(String::as_str));
        paths.extend(class.len.iter().map(String::as_str));
    }
    paths
}

fn addon_exports(addon: &mir2llvm::node::Addon) -> BTreeSet<&str> {
    addon
        .functions
        .values()
        .map(String::as_str)
        .chain(addon.end.iter().map(String::as_str))
        .chain((addon.tasks.iter()).flat_map(|it| it.paths().map(String::as_str)))
        .collect()
}
