//! `snek ffi`: bindings that `snek-ffi` writes for a proven crate, or for a library of several. Only this module uses `snek-ffi`, so no edit to it makes a
//! proof stale.

use crate::bundle;
use crate::ffi_publish;
use crate::repo::{Repo, SOURCES_FILE};
use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::{Args, ValueEnum};
use snek::manifest::{Generated, Glue, Manifest, module_name};
use snek_ffi::glue;
use snek_ffi::lock::{self, Lock};
use snek_ffi::rattle::names::Names;
use snek_ffi::{Caller, Files, Library};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) mod pack;
#[cfg(test)]
mod test;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub(crate) enum Language {
    /// The C functions, as Rattle in `rattle/CRATE_c`, and their header
    C,
    /// C++23 over the C ABI, with that
    Cpp,
    /// Go over the C ABI, with that, through cgo
    Go,
    /// Swift over the C ABI, with its Clang module
    Swift,
    /// A Python package, and the functions of its extension, as Rattle in `rattle/CRATE_py` and `rattle/CRATE_pyraw`
    Python,
    /// Kotlin/JVM and Android wrappers with a direct JNI Rattle module
    Kotlin,
    /// A Node-API addon for Node, Bun and Deno, as Rattle in `rattle/CRATE_node` and `rattle/CRATE_node_raw`, and the JavaScript
    /// package around it, with the API that `snek js` gives
    Node,
    /// The WebAssembly package that `snek js` writes, for npm consumers
    Web,
}

impl Language {
    pub(crate) fn caller(&self) -> Caller {
        match self {
            Language::C | Language::Cpp | Language::Go | Language::Swift => Caller::C,
            Language::Python => Caller::Python,
            Language::Kotlin => Caller::Kotlin,
            Language::Node => Caller::JavaScript,
            Language::Web => Caller::JavaScript,
        }
    }

    /// Whose interface in an `api.json` it has.
    pub(crate) fn locked(&self) -> lock::Language {
        match self {
            Language::C | Language::Cpp | Language::Go | Language::Swift => lock::Language::C,
            Language::Python => lock::Language::Python,
            Language::Kotlin => lock::Language::Kotlin,
            Language::Node => lock::Language::Node,
            Language::Web => lock::Language::Web,
        }
    }
}

#[derive(Args)]
pub struct Task {
    /// A proven crate, or the folder of a library of several, which has a library.toml
    #[arg(value_name = "CRATE", num_args = 1..)]
    programs: Vec<String>,
    /// What to write bindings for
    #[arg(long, value_delimiter = ',')]
    lang: Vec<Language>,
    /// Write all of it there, instead of what is Rattle to rattle/ and the rest to .tmp/ffi/CRATE. Without this, what Rattle sees of a
    /// crate whose snek.toml has `generated` goes to .tmp/ffi-glue
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Also write what the crate exports now to its api.json, against which each later run compares it. This refuses a change
    /// that breaks a caller of what that file has
    #[arg(long)]
    lock: bool,
    /// Fail if what is Rattle isn't what the MIR that Git has was proven of
    #[arg(long, requires = "out", conflicts_with = "lock")]
    check: bool,
    /// Let it break them
    #[arg(long, requires = "lock")]
    breaking: bool,
    /// For `pack`: only have libraries for these targets, such as mac-arm64
    #[arg(long = "target", value_name = "TARGET", value_delimiter = ',')]
    targets: Vec<String>,
    /// For `pack`: the commit of the release that this may not break without an incompatible version, instead of the last
    /// NAME-ffi-vVERSION tag
    #[arg(long, value_name = "COMMIT")]
    baseline: Option<String>,
    /// Override release.ffi.NAME.maven_group (defaults to ai.kixel) for `pack` or `publish`.
    #[arg(long)]
    maven_group: Option<String>,
    /// Source package version for `publish`.
    #[arg(long, value_name = "VER")]
    version: Option<String>,
    /// Packed artifacts directory for `publish`.
    #[arg(long, value_name = "DIR")]
    artifacts: Option<PathBuf>,
    /// Allow a release without a prior FFI baseline.
    #[arg(long)]
    first_release: bool,
    /// Print and validate publishing commands without changing registries or Git.
    #[arg(long)]
    dry_run: bool,
    /// Ignore the configured release policy.
    #[arg(long)]
    no_check: bool,
    /// Tighten the configured release policy.
    #[arg(long, value_name = "LEVEL")]
    max: Option<snek_manifest::Ceiling>,
    /// Destination repository for SwiftPM packages.
    #[arg(long)]
    swift_repo: Option<String>,
    /// Destination repository for Go modules.
    #[arg(long)]
    go_repo: Option<String>,
    /// Allow using stale MIR for local debugging. Neither `ffi pack` nor
    /// `ffi publish` accepts this bypass.
    #[arg(long)]
    allow_stale_mir: bool,
}

fn bindings(folder: &Path, caller: Caller) -> Result<Library> {
    snek_ffi::read(folder, caller).map_err(|it| anyhow!(it))
}

pub fn run(task: Task) -> Result<()> {
    if task.programs.first().is_some_and(|it| it == "publish") {
        let [_, program] = task.programs.as_slice() else {
            bail!("snek ffi publish CRATE --version VER --lang LANGUAGE");
        };
        let version = task.version.context("snek ffi publish needs --version")?;
        ensure!(
            !task.lock
                && !task.check
                && !task.breaking
                && !task.allow_stale_mir
                && task.out.is_none()
                && task.targets.is_empty(),
            "snek ffi publish takes no --out, --target, --lock, --check, --breaking or --allow-stale-mir"
        );
        return ffi_publish::run(ffi_publish::Request {
            program,
            languages: task.lang,
            version,
            artifacts: task.artifacts,
            baseline: task.baseline,
            first_release: task.first_release,
            dry_run: task.dry_run,
            no_check: task.no_check,
            max: task.max,
            swift_repo: task.swift_repo,
            go_repo: task.go_repo,
            maven_group: task.maven_group,
        });
    }
    if task.first_release
        || task.dry_run
        || task.no_check
        || task.max.is_some()
        || task.swift_repo.is_some()
        || task.go_repo.is_some()
        || task.version.is_some()
        || task.artifacts.is_some()
    {
        bail!("publish-only options require `snek ffi publish`");
    }
    if task.programs.first().is_some_and(|it| it == "pack") {
        let [_, program] = task.programs.as_slice() else {
            bail!("snek ffi pack CRATE");
        };
        ensure!(
            !task.lock && !task.check && !task.breaking && !task.allow_stale_mir,
            "`snek ffi pack` takes no --lock, --check, --breaking or --allow-stale-mir"
        );
        return pack::run(pack::Request {
            program,
            languages: task.lang,
            out: task.out,
            targets: task.targets,
            baseline: task.baseline,
            maven_group: task.maven_group,
        });
    }
    ensure!(
        task.targets.is_empty() && task.baseline.is_none() && task.maven_group.is_none(),
        "only `snek ffi pack` takes --target, --baseline and --maven-group"
    );
    let [program] = task.programs.as_slice() else {
        bail!("snek ffi CRATE --lang LANGUAGE");
    };
    if task.lang.is_empty() {
        bail!("snek ffi {program} needs --lang");
    }
    if task.lang.iter().any(|it| matches!(it, Language::Web)) {
        bail!("web is packed by `snek ffi pack`; use `snek ffi pack {program} --lang web`");
    }
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let (folder, is_several) = place(&repo, &manifest, program)?;
    if !task.allow_stale_mir {
        fresh_program(&repo, &manifest, program, is_several, &folder)?;
    }
    let out = task.out.clone();
    let out = out.unwrap_or_else(|| repo.root.join(".tmp/ffi").join(program));
    let lock = folder.join(lock::FILE);
    let written = task.lock.then_some(&lock::Language::ALL[..]);
    let own: Vec<_> = task.lang.iter().map(Language::locked).collect();
    // What it writes has to say what every language gets. A run that writes none only sees to those that it is for.
    let locked = match task.lock || lock.exists() {
        true => Some(Lock::of(&folder, written.unwrap_or(&own)).map_err(|it| anyhow!(it))?),
        false => None,
    };
    let callers = task
        .lang
        .iter()
        .filter(|it| !matches!(it, Language::Web))
        .map(|it| it.caller());
    let mut libraries = BTreeMap::new();
    for caller in callers.collect::<BTreeSet<_>>() {
        let library = bindings(&folder, caller)?;
        libraries.insert(caller, library);
    }
    let read = |caller| libraries.get(&caller).context("a library that wasn't read");
    if let Some(now) = &locked
        && !task.breaking
    {
        check(&lock, now, written.unwrap_or(&own))?;
    }
    let mut differ = BTreeSet::new();
    for lang in task.lang {
        let library = read(lang.caller())?;
        // C++, Go and Swift call what C does, so only a check needs that of them. This comes first, as it may refuse the library.
        let has_own = !matches!(lang, Language::Cpp | Language::Go | Language::Swift);
        let crossing = match has_own || task.check {
            false => None,
            true => {
                let names = names(&repo, &manifest, library)?;
                let files = glue::crossing(library, &names, lang.caller());
                Some(files.map_err(|it| anyhow!(it))?)
            }
        };
        match lang {
            Language::C => write(&out, snek_ffi::files(library))?,
            Language::Cpp => {
                write(&out, snek_ffi::files(library))?;
                write(&out, snek_ffi::cpp::files(library))?;
            }
            Language::Go => {
                write(&out, snek_ffi::files(library))?;
                write(&out, snek_ffi::go::files(library))?;
            }
            Language::Swift => {
                let swift = snek_ffi::swift::files(library).map_err(|it| anyhow!(it))?;
                write(&out, snek_ffi::files(library))?;
                write(&out, Ok(swift))?;
            }
            Language::Python => write(&out.join("python"), snek_ffi::python::files(library))?,
            Language::Kotlin => {
                if is_several {
                    refuse_polls(&manifest, library)?;
                }
                write(&out, snek_ffi::kotlin::files(library))?;
            }
            Language::Node => write(&out.join("node"), snek_ffi::native::node(library))?,
            Language::Web => bail!("web is packed by `snek ffi pack`"),
        }
        let Some(files) = crossing else {
            continue;
        };
        let own = glue::crate_of(&library.name, lang.caller());
        if task.check {
            differ.extend(differing(&repo, &manifest, &own, lang.caller(), &files)?);
        }
        if !has_own {
            continue;
        }
        match &task.out {
            Some(out) => {
                let parent = manifest
                    .folder(&own)
                    .ok()
                    .and_then(|it| {
                        Path::new(it)
                            .parent()
                            .and_then(Path::to_str)
                            .map(str::to_owned)
                    })
                    .map_or_else(|| repo.primary_root(), Ok)?;
                let to = out.join(parent);
                forget(&to, &own, &files)?;
                write(&to, Ok(files))?;
            }
            None => write_glue(&repo, &manifest, &own, lang.caller(), files)?,
        }
    }
    ensure!(
        differ.is_empty(),
        "the MIR that Git has is of something else than `snek ffi` writes now. Run `snek ffi {}` without --out for each language, and then prove these:\n{}",
        program,
        Vec::from_iter(differ).join("\n")
    );
    // Last, so that a run that fails leaves it as it was.
    if let Some(locked) = locked.filter(|_| task.lock) {
        let text = locked.text().map_err(|it| anyhow!(it))?;
        fs::write(&lock, text).with_context(|| lock.display().to_string())?;
        println!("wrote {}", lock.display());
    }
    Ok(())
}

pub(crate) fn fresh_program(
    repo: &Repo,
    manifest: &Manifest,
    program: &str,
    is_several: bool,
    folder: &Path,
) -> Result<()> {
    if !is_several {
        let names = [program.to_owned()];
        crate::glue::stage_for_names(repo, manifest, &names)?;
        return crate::ensure_named_fresh(repo, manifest, &names);
    }
    #[derive(serde::Deserialize)]
    struct Library {
        crates: Vec<CrateName>,
    }
    #[derive(serde::Deserialize)]
    struct CrateName {
        #[serde(rename = "crate")]
        name: String,
    }
    let text = fs::read_to_string(folder.join(snek_ffi::MANIFEST))?;
    let names: Vec<_> = toml::from_str::<Library>(&text)?
        .crates
        .into_iter()
        .map(|it| it.name)
        .collect();
    crate::glue::stage_for_names(repo, manifest, &names)?;
    crate::ensure_named_fresh(repo, manifest, &names)
}

/// The folder of this crate, or of this library of several, and whether it is one of those.
pub(crate) fn place(repo: &Repo, manifest: &Manifest, name: &str) -> Result<(PathBuf, bool)> {
    let several = repo.root.join(name);
    let is_several = several.join(snek_ffi::MANIFEST).exists();
    let folder = match (is_several, manifest.folder(name)) {
        (true, Ok(_)) => bail!("both a crate and a library are called {name}"),
        (true, Err(_)) => several,
        (false, it) => repo.folder(it?),
    };
    Ok((folder, is_several))
}

fn refuse_polls(manifest: &Manifest, library: &Library) -> Result<()> {
    for (folder, entry) in manifest.entries() {
        let has_poll = entry.ffi.as_ref().is_some_and(|ffi| ffi.poll.is_some());
        let mut crates = library.api.crates.iter();
        if has_poll && crates.any(|name| name == &module_name(folder)) {
            bail!("Kotlin poll pair in {folder} needs a standalone binding");
        }
    }
    Ok(())
}

/// All files of the crates that this says how to write, by their paths in rattle/.
pub fn generated(repo: &Repo, manifest: &Manifest, it: &Generated) -> Result<Files> {
    let caller = match it.lang {
        Glue::C => Caller::C,
        Glue::Python => Caller::Python,
        Glue::Node => Caller::JavaScript,
        Glue::Kotlin => Caller::Kotlin,
        _ => bail!("a new language"),
    };
    let (folder, is_several) = place(repo, manifest, &it.from)?;
    let library = bindings(&folder, caller)?;
    if is_several && caller == Caller::Kotlin {
        refuse_polls(manifest, &library)?;
    }
    let names = names(repo, manifest, &library)?;
    let mut files = glue::crossing(&library, &names, caller).map_err(|it| anyhow!(it))?;
    glue::mark(&mut files, &it.from, caller);
    Ok(files)
}

/// Writes the crates of a library to rattle/. If Git doesn't have them whole, only what it has goes there.
fn write_glue(
    repo: &Repo,
    manifest: &Manifest,
    own: &str,
    caller: Caller,
    mut files: Files,
) -> Result<()> {
    let own_name = own.to_owned();
    let own_folder = manifest.folder(own).ok().map(str::to_owned);
    let to = own_folder
        .as_deref()
        .and_then(|it| Path::new(it).parent().and_then(Path::to_str))
        .map(|it| repo.root.join(it))
        .map_or_else(|| repo.primary_root().map(|it| repo.root.join(it)), Ok)?;
    let Some(own_folder) = own_folder else {
        forget(&to, &own_name, &files)?;
        return write(&to, Ok(files));
    };
    let Some(it) = manifest.generated(&own_folder) else {
        forget(&to, &own_name, &files)?;
        return write(&to, Ok(files));
    };
    glue::mark(&mut files, &it.from, caller);
    let (sources, kept): (Files, Files) = files.into_iter().partition(|it| glue::is_source(&it.0));
    write(&to, Ok(kept))?;
    let mut crates = BTreeMap::<_, BTreeMap<_, _>>::new();
    for (path, text) in sources {
        let (folder, inside) = path.split_once('/').context("a file of no crate")?;
        let files = crates.entry(folder.to_owned()).or_default();
        files.insert(inside.to_owned(), text);
    }
    for (name, files) in crates {
        let folder = match manifest.folder(&name) {
            Ok(folder) => folder.to_owned(),
            Err(_) => {
                let parent = to
                    .strip_prefix(&repo.root)
                    .context("glue folder is outside the repository")?
                    .to_string_lossy()
                    .replace('\\', "/");
                let folder = if parent.is_empty() {
                    name.clone()
                } else {
                    format!("{parent}/{name}")
                };
                let discoverable = manifest.root().crates.iter().any(|pattern| {
                    snek_manifest::CratePattern::parse(pattern)
                        .ok()
                        .is_some_and(|pattern| pattern.matches(&folder))
                });
                ensure!(
                    discoverable,
                    "generated glue crate `{folder}` is outside the root's `crates` patterns"
                );
                folder
            }
        };
        repo.set_written(&folder, files)?;
        println!("wrote {}", repo.glue(&folder).display());
    }
    Ok(())
}

/// Which files of these crates aren't what Git has, or the MIR that it has was proven of.
fn differing(
    repo: &Repo,
    manifest: &Manifest,
    own: &str,
    caller: Caller,
    files: &Files,
) -> Result<Vec<String>> {
    let mut files = files.clone();
    let own_folder = manifest.folder(own)?;
    if let Some(it) = manifest.generated(own_folder) {
        glue::mark(&mut files, &it.from, caller);
    }
    let sources = repo.folder(own_folder).join("mir").join(SOURCES_FILE);
    let sources = fs::read_to_string(&sources)
        .with_context(|| format!("can't read {}", sources.display()))?;
    let parent = Path::new(own_folder)
        .parent()
        .and_then(Path::to_str)
        .unwrap_or_default();
    let mut differ = glue::unattested(&files, &sources, parent);
    let others = files.iter().filter(|it| !glue::is_source(&it.0));
    let others = others.filter(|(path, text)| {
        let on_disk = path
            .split_once('/')
            .and_then(|(name, inside)| {
                manifest
                    .folder(name)
                    .ok()
                    .map(|it| repo.folder(it).join(inside))
            })
            .unwrap_or_else(|| repo.folder(path));
        fs::read_to_string(on_disk).ok().as_ref() != Some(text)
    });
    differ.extend(others.map(|it| it.0.clone()));
    Ok(differ.iter().map(|it| repo.path(it)).collect())
}

/// Whether this library's exported FFI surface references any crate outside its local and bundled
/// crates (and Rattle's standard library), requiring cached `[external]` sources to resolve paths.
pub(crate) fn needs_external_sources(manifest: &Manifest, library: &Library) -> Result<bool> {
    let mut local = BTreeSet::new();
    let mut has_outside = false;
    for name in &library.api.crates {
        let chain = manifest
            .declared(manifest.folder(name)?)
            .with_context(|| format!("no crate is named {name}"))?;
        for folder in chain {
            if manifest.outside(&folder).is_some() {
                has_outside = true;
            } else {
                local.insert(module_name(&folder));
            }
        }
    }
    if !has_outside {
        return Ok(false);
    }
    let is_external = |path: &String| {
        let root = path.split("::").next().unwrap_or_default();
        !root.is_empty()
            && !local.contains(root)
            && rattle_ir::stdlib::LIBRARY.iter().all(|(it, _)| *it != root)
    };
    Ok(library.sources.types.values().any(is_external)
        || library.sources.functions.values().any(is_external))
}

/// Source crate folders of `generated` glue crates whose exported FFI surface references an
/// `[external]` crate. `snek fetch` fetches only these external commits before regenerating glue,
/// leaving crates whose FFI surface stays local completely MIR-only.
pub(crate) fn external_roots_for_generated(
    repo: &Repo,
    manifest: &Manifest,
    folders: &BTreeSet<&str>,
) -> Result<Vec<String>> {
    let groups: BTreeSet<&Generated> = folders
        .iter()
        .filter_map(|it| manifest.generated(it))
        .collect();
    let mut roots = BTreeSet::new();
    for it in groups {
        let caller = match it.lang {
            Glue::C => Caller::C,
            Glue::Python => Caller::Python,
            Glue::Node => Caller::JavaScript,
            Glue::Kotlin => Caller::Kotlin,
            _ => bail!("a new language"),
        };
        let (folder, _) = place(repo, manifest, &it.from)?;
        let library = bindings(&folder, caller)?;
        if needs_external_sources(manifest, &library)? {
            for name in &library.api.crates {
                roots.insert(manifest.folder(name)?.to_owned());
            }
        }
    }
    Ok(roots.into_iter().collect())
}

/// How another crate names what these have, and those below them. Only libraries whose exported
/// FFI surface references an `[external]` crate read cached external sources, using commit-verified
/// bytes from `external::resolve_cached` / `Externals::files()`.
fn names(repo: &Repo, manifest: &Manifest, library: &Library) -> Result<Names> {
    names_with_cache(repo, manifest, library, &crate::cache()?)
}

pub(crate) fn names_with_cache(
    repo: &Repo,
    manifest: &Manifest,
    library: &Library,
    cache: &Path,
) -> Result<Names> {
    let mut names = Names::default();
    let brought = tempfile::tempdir()?;
    if needs_external_sources(manifest, library)? {
        let roots: Vec<String> = library
            .api
            .crates
            .iter()
            .map(|name| {
                manifest
                    .folder(name)
                    .map(str::to_owned)
                    .with_context(|| format!("no crate is named {name}"))
            })
            .collect::<Result<_>>()?;
        // Resolve from a fresh unresolved manifest so callers holding an already-resolved
        // manifest (such as `Host`) still open commit-verified `Externals`.
        let (resolved, externals) =
            crate::external::resolve_cached(repo.manifest()?, cache, &roots)?;
        let mut folders = BTreeSet::new();
        for root in &roots {
            let chain = resolved
                .chain(root)
                .with_context(|| format!("no crate is named {root}"))?;
            folders.extend(chain);
        }
        for it in folders {
            if resolved.outside(&it).is_some() {
                let name = module_name(&it);
                let files = externals.files(&it)?;
                let added = if resolved.root().external.contains_key(&name) {
                    names.add_files(&name, &files)
                } else {
                    names.add_transitive_files(&name, &files)
                };
                added.map_err(|it| anyhow!(it))?;
                continue;
            }
            let folder = match resolved.is_brought(&it) {
                true => {
                    bundle::unpack_crate(it.strip_prefix("rattle/").unwrap_or(&it), brought.path())?
                }
                false => repo.folder(&it),
            };
            let added = names.add(&module_name(&it), &folder);
            added.map_err(|it| anyhow!(it))?;
        }
        return Ok(names);
    }
    let mut folders = BTreeSet::new();
    for name in &library.api.crates {
        let chain = manifest.declared(manifest.folder(name)?);
        folders.extend(chain.with_context(|| format!("no crate is named {name}"))?);
    }
    for it in folders {
        if manifest.outside(&it).is_some() {
            names.add_outside(&module_name(&it));
            continue;
        }
        let folder = match manifest.is_brought(&it) {
            true => {
                bundle::unpack_crate(it.strip_prefix("rattle/").unwrap_or(&it), brought.path())?
            }
            false => repo.folder(&it),
        };
        let added = names.add(&module_name(&it), &folder);
        added.map_err(|it| anyhow!(it))?;
    }
    Ok(names)
}

/// Deletes the proofs that an earlier run wrote for this crate, if its functions need none now: Rattle refuses one that it didn't ask
/// for.
fn forget(glue: &Path, name: &str, files: &Files) -> Result<()> {
    let own = format!("{name}/proofs/Invariants.antt");
    let path = glue.join(&own);
    if files.iter().any(|it| it.0 == own) || !path.exists() {
        return Ok(());
    }
    let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    ensure!(
        text.starts_with("-- Written by `snek ffi`."),
        "{} isn't of `snek ffi`, which writes none for these functions: move it away",
        path.display()
    );
    fs::remove_file(&path).with_context(|| path.display().to_string())?;
    println!("deleted {}", path.display());
    Ok(())
}

fn write(out: &Path, files: Result<Files, String>) -> Result<()> {
    for (path, text) in files.map_err(|it| anyhow!(it))? {
        let path = out.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, text).with_context(|| path.display().to_string())?;
        println!("wrote {}", path.display());
    }
    Ok(())
}

/// Compares what these languages get now with the lock that Git has, if any.
fn check(path: &Path, now: &Lock, languages: &[lock::Language]) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }
    let old = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let old = Lock::read(&old).map_err(|it| anyhow!(it))?;
    let breaks = old.breaks(now, languages).map_err(|it| anyhow!(it))?;
    ensure!(
        breaks.is_empty(),
        "this breaks callers of what {} has. Run it with --lock --breaking if it has to:\n{}",
        path.display(),
        breaks.join("\n")
    );
    Ok(())
}
