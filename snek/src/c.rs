//! `snek c`: libraries that C calls, which `mir2llvm` and LLVM make of proven MIR with no Rust in between.

use crate::repo::Repo;
use crate::tools_bundle::ToolsBundle;
use anyhow::{Context, Result, anyhow, bail};
use clap::Args;
use mir2llvm::library::{self, Library};
use mir2llvm::node::Host;
use mir2llvm::python::Abi;
use mir2llvm::{Facts, NativeOptions, NativeTarget};
use rattle_ir::pkg::VerifiedPackage;
use rattle_ir::proof;
use rattle_lower::lines::{LINES, Lines};
use snek::manifest::{C, Manifest};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Far more than any crate needs, so that nothing waits for a program that hangs.
pub(crate) const LIMIT: Duration = Duration::from_secs(3600);

/// Preloaded verified package and optional debug lines for a crate, shared across targets and binding kinds.
pub(crate) struct LoadedCrate {
    pub folder: PathBuf,
    pub package: VerifiedPackage,
    pub lines: Option<Lines>,
}

/// Shared repository, manifest, and preloaded packages for `snek c` and in-process `snek ffi pack`.
pub(crate) struct BuildContext<'a> {
    pub repo: &'a Repo,
    pub manifest: &'a Manifest,
    pub loaded: &'a BTreeMap<String, LoadedCrate>,
    pub model_only: &'a [String],
}

/// Target-independent build settings shared by `snek c` and in-process `snek ffi pack`.
#[derive(Clone, Copy)]
pub(crate) struct BuildConfig {
    pub level: u32,
    pub debug: bool,
    pub simd_report: bool,
    pub python: Option<Abi>,
    pub node: bool,
    pub sanitize: bool,
    pub quiet: bool,
}

impl BuildConfig {
    pub(crate) fn options(&self, target: NativeTarget) -> NativeOptions {
        NativeOptions {
            facts: Facts::ALL,
            has_debug: self.debug,
            is_sanitized: self.sanitize,
            has_simd_report: self.simd_report,
            ..NativeOptions::new(target)
        }
    }
}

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
    validate_programs(&manifest, &task.programs, task.python, task.node)?;
    let out = match &task.out {
        Some(it) => it.clone(),
        None => repo.root.join(".tmp/c").join(&name),
    };
    let host = NativeTarget::host();
    let targets: Vec<_> = if task.targets.is_empty() {
        vec![host.context("this host needs a --target")?]
    } else {
        // Deduplicate while preserving order so parallel workers never race on `out/<target>/work`.
        let mut seen = BTreeSet::new();
        task.targets
            .iter()
            .flat_map(|it| &it.0)
            .copied()
            .filter(|target| seen.insert(target.name()))
            .collect()
    };
    let mut has_drivers = false;
    for program in &task.programs {
        has_drivers |= self::has_drivers(&manifest, program)?;
    }
    let config = BuildConfig {
        level: task.level,
        debug: task.debug,
        simd_report: task.simd_report,
        python: task.python,
        node: task.node,
        sanitize: task.sanitize,
        quiet: false,
    };
    let needs: BTreeSet<_> = targets
        .iter()
        .flat_map(|it| library::needs(&config.options(*it), has_drivers))
        .collect();
    let tools = ToolsBundle::of(Some(manifest.root()), crate::cache()?);
    tools.ready(&Vec::from_iter(needs))?;
    let model_only =
        rattle_lower::library::config::model_only_in(&repo.root).map_err(|it| anyhow!(it))?;
    let mut loaded = BTreeMap::new();
    for program in &task.programs {
        if !loaded.contains_key(program) {
            let item = load_crate(&repo, &manifest, program, config.debug, config.simd_report)?;
            loaded.insert(program.clone(), item);
        }
    }
    let ctx = BuildContext {
        repo: &repo,
        manifest: &manifest,
        loaded: &loaded,
        model_only: &model_only,
    };
    if let (true, [host]) = (task.targets.is_empty(), targets.as_slice()) {
        let output = build_loaded(&ctx, &task.programs, &config, &name, *host, &out, None)?;
        print!("{output}");
        return Ok(());
    }
    let workers = crate::jobs::workers(targets.len())?.min(targets.len().max(1));
    if workers <= 1 {
        for target in targets {
            let out = out.join(target.name());
            let output = build_loaded(&ctx, &task.programs, &config, &name, target, &out, None)
                .with_context(|| format!("for {}", target.name()))?;
            print!("{output}");
        }
        return Ok(());
    }
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::with_capacity(targets.len()));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let ctx = &ctx;
            let programs = &task.programs;
            let name = &name;
            let targets = &targets;
            let out = &out;
            let next = &next;
            let results = &results;
            scope.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&target) = targets.get(index) else {
                        return;
                    };
                    let target_out = out.join(target.name());
                    let outcome =
                        build_loaded(ctx, programs, &config, name, target, &target_out, None)
                            .with_context(|| format!("for {}", target.name()));
                    results
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push((index, outcome));
                }
            });
        }
    });
    let mut results = results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    results.sort_by_key(|(index, _)| *index);
    for (_, outcome) in results {
        let output = outcome?;
        print!("{output}");
    }
    Ok(())
}

pub(crate) fn validate_programs(
    manifest: &Manifest,
    programs: &[String],
    python: Option<Abi>,
    node: bool,
) -> Result<()> {
    if python.is_some() && programs.len() > 1 {
        bail!("--python accepts one program so its module symbol cannot be overwritten");
    }
    if python.is_some() || node {
        for program in programs {
            let (_, c) = of(manifest, program)?;
            if !c.sources.is_empty() {
                bail!("{program} has c.sources, which --python/--node would ignore");
            }
            if c.jni {
                bail!("{program} has c.jni, which conflicts with --python/--node");
            }
            let expected = match (&python, node) {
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
    Ok(())
}

pub(crate) fn load_crate(
    repo: &Repo,
    manifest: &Manifest,
    program: &str,
    has_debug: bool,
    has_simd_report: bool,
) -> Result<LoadedCrate> {
    let (folder, _) = of(manifest, program)?;
    let folder = repo.folder(folder);
    let package = proof::load(&folder).map_err(|it| anyhow!("{program}: {it}"))?;
    let has_lines = has_simd_report && folder.join(LINES).exists();
    let lines = (has_debug || has_lines)
        .then(|| Lines::read(&folder))
        .transpose()
        .map_err(|it| anyhow!("{program}: {it}"))?;
    Ok(LoadedCrate {
        folder,
        package,
        lines,
    })
}

/// Makes the libraries for one target, reusing preloaded packages and an optional precompiled `runtime.ll`.
/// Returns buffered stdout lines so parallel target builds never interleave output.
pub(crate) fn build_loaded(
    ctx: &BuildContext<'_>,
    programs: &[String],
    config: &BuildConfig,
    name: &str,
    target: NativeTarget,
    out: &Path,
    runtime_ir: Option<&Path>,
) -> Result<String> {
    use std::fmt::Write as _;

    let options = config.options(target);
    let mut log = String::new();
    let mut library = Library {
        name,
        root: &ctx.repo.root,
        modules: Vec::new(),
        sources: Vec::new(),
        drivers: BTreeSet::new(),
        exports: BTreeSet::new(),
        host: BTreeSet::new(),
        may_take: BTreeSet::new(),
        dlls: BTreeMap::new(),
        level: config.level,
        limit: LIMIT,
    };
    for program in programs {
        let (_, c) = of(ctx.manifest, program)?;
        let item = ctx
            .loaded
            .get(program)
            .with_context(|| format!("missing preloaded package for {program}"))?;
        if c.exports.is_empty() {
            bail!(
                "{program} is a driver facade. Build its generated glue with `snek c {program}_c`"
            );
        }
        library.drivers.extend(c.drivers.iter().map(PathBuf::from));
        let mut binding = mir2llvm::Binding::from(c);
        let module = library::module_from(
            &item.package,
            &binding,
            &options,
            ctx.model_only,
            item.lines.as_ref(),
        );
        let mut module = module.map_err(|it| anyhow!("{program}: {it}"))?;
        if config.simd_report {
            let count = module.scalarized.len();
            let _ = writeln!(
                log,
                "{program} for {}: {count} vector operations go lane by lane",
                target.name()
            );
            for it in &module.scalarized {
                let _ = writeln!(log, "  {it}");
            }
        }
        // Translation checked every import, including the driver's. Only the
        // host imports and runtime adapters belong in the extension tables.
        if !c.drivers.is_empty() && (config.python.is_some() || config.node) {
            binding
                .imports
                .retain(|_, symbol| symbol.starts_with("mir2llvm_") || c.host.contains(symbol));
        }
        if let Some(abi) = config.python {
            let tables = c.python.as_ref();
            let tables = tables.with_context(|| format!("{program} has no [c.python]"))?;
            let entry = mir2llvm::python::add(
                tables,
                &mut module,
                target,
                &binding,
                &item.package,
                &c.host,
                abi,
            );
            library
                .extend(entry.map_err(|it| anyhow!("{program}: {it}"))?)
                .map_err(|it| anyhow!("{program}: {it}"))?;
            library.modules.push(module);
            continue;
        }
        let host = config.node.then_some(Host::Process);
        if let Some(host) = host {
            if target.is_windows() {
                bail!(
                    "Node-API addons are unsupported on {} until Windows delay-load linking exists",
                    target.name()
                );
            }
            let addon = c.node.as_ref();
            let addon = addon.with_context(|| format!("{program} has no [c.node]"))?;
            let calls = mir2llvm::node::add(
                addon,
                &mut module,
                target,
                &binding,
                &item.package.interface,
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
            .extend(c.sources.iter().map(|it| item.folder.join(it)));
        library.host.extend(c.host.iter().cloned());
        for it in binding.exports.into_values() {
            if !library.exports.insert(it.clone()) {
                bail!("two of these crates export {it}");
            }
        }
    }
    let mut built = library
        .build_with_runtime(&options, out, runtime_ir)
        .map_err(|it| anyhow!(it))?;
    // All three tell an addon by this name, and CPython an extension on Windows.
    let named = match config.python {
        _ if config.node => Some("node"),
        Some(_) if target.is_windows() => Some("pyd"),
        _ => None,
    };
    if let Some(extension) = named {
        let addon = out.join(format!("{name}.{extension}"));
        fs::rename(&built.shared, &addon).with_context(|| addon.display().to_string())?;
        built.shared = addon;
    }
    if !config.quiet {
        let all = [built.shared]
            .into_iter()
            .chain([built.archive])
            .chain(built.import);
        for path in all.chain(built.symbols) {
            let size = size(&path)?;
            let _ = writeln!(log, "wrote {}, of {size} bytes", path.display());
        }
        // Rattle's verdict is about the bodies that these take the place of.
        for program in programs {
            let (folder, c) = of(ctx.manifest, program)?;
            if !c.imports.is_empty() {
                let _ = writeln!(
                    log,
                    "conditional: what is proven holds here if C keeps the {} contracts in {}/imports.axioms",
                    c.imports.len(),
                    ctx.repo.path(folder)
                );
            }
        }
    }
    Ok(log)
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
