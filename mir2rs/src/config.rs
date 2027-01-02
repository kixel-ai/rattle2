//! Writes a whole crate's Rust from the `[rs]` of its `snek.toml`.

use crate::cache;
use crate::emit::Goal;
use crate::{DOC_LINTS, LINTS, runtime};
use rattle_ir::modules;
use rattle_ir::pkg::VerifiedPackage;
use rattle_ir::proof::{self, Committed, HASH, read};
use rattle_ir::stdlib;
use rattle_lower::library::Library;
use rattle_lower::library::LibraryModules;
use rattle_lower::stand_ins::{AXIOMS, CONDITIONAL};
use serde::Deserialize;
use snek_manifest::{Digest, Entry, External, Root, is_rattle_part, normalize_name};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

use rattle_lower::library::config::{of, root};

const CARGO: &str = "Cargo.toml";

// These crates are bundled into every `snek` executable. Downstream
// repositories need not check out their source folders, but they remain part
// of the dependency closure that the active settings digest commits to.
const BUNDLED_CRATES: &[&str] = &[
    "cpython",
    "cpython_glue",
    "cpython_raw",
    "cpython_values",
    "ffi_free",
    "ffi_parked",
    "ffi_runtime",
    "history",
    "jni_raw",
    "napi_raw",
    "napi_values",
    "record",
    "interpret",
    "mirtext",
];

/// What we read of the `Cargo.toml` of a package whose build script calls [`build`].
#[derive(Deserialize)]
struct Cargo {
    package: CargoPackage,
}

#[derive(Deserialize)]
struct CargoPackage {
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Default, Deserialize)]
struct Metadata {
    /// The folder in rattle/ of its crate, if that isn't the package's name.
    rattle: Option<String>,
}

/// Has the build script of a package in this repository write the crate of that name to `OUT_DIR`, whose `lib.rs` the package
/// includes. This build script owns the regular files in that directory, including any left from older translations.
pub fn build() -> ExitCode {
    crate::wasm::check_wasm();
    println!("cargo::rustc-check-cfg=cfg(mir2rs_scalar)");
    println!("cargo::rustc-check-cfg=cfg(mir2rs_test_sets)");
    let variable = |name: &str| std::env::var_os(name).ok_or(format!("Cargo sets no {name}"));
    let run = || -> Result<()> {
        let package = variable("CARGO_PKG_NAME")?;
        let package = package.to_str().ok_or("the package's name isn't UTF-8")?;
        let here = PathBuf::from(variable("CARGO_MANIFEST_DIR")?);
        let folder = find(&here, package)?;
        // It may name the folder.
        println!("cargo::rerun-if-changed={}", here.join(CARGO).display());
        // Its `crates-dir` says where that is.
        let config = root(&here)?.join("snek.toml");
        println!("cargo::rerun-if-changed={}", config.display());
        // Cargo itself runs a build script again when the translator changes.
        for input in ["snek.toml", HASH, "mir/sources.sha256"] {
            println!("cargo::rerun-if-changed={}", folder.join(input).display());
        }
        println!("cargo::rerun-if-changed={}", folder.join("mir").display());
        for part in ["src", "specs", "lemmas", "proofs"] {
            let path = folder.join(part);
            if path.is_dir() {
                println!("cargo::rerun-if-changed={}", path.display());
            }
        }
        let committed = proof::commit(&folder)?;
        for input in source_paths(&folder)? {
            println!("cargo::rerun-if-changed={}", input.display());
        }
        // Cargo would run it each time for one that isn't there. The build fails without one that has to be.
        let axioms = folder.join(AXIOMS);
        if axioms.exists() {
            println!("cargo::rerun-if-changed={}", axioms.display());
        }
        // The package isn't one of them: its hash is in `HASH`, and `snek` gives it a new time whenever it is used.
        for name in ["XDG_CACHE_HOME", "HOME", "LOCALAPPDATA"] {
            println!("cargo::rerun-if-env-changed={name}");
        }
        // The crate's own level, not that of its build script.
        let goal = match variable("OPT_LEVEL")?.to_str() {
            Some("s" | "z") => Goal::Size,
            _ => Goal::Speed,
        };
        let out = PathBuf::from(variable("OUT_DIR")?);
        let names = write_crate_cached(
            &folder,
            committed,
            &out,
            goal,
            None,
            cache::root().as_deref(),
        )?;
        // Cargo reuses OUT_DIR, and snek checks the entire directory against the translation.
        let failed = |error| format!("can't read {}: {error}", out.display());
        for entry in std::fs::read_dir(&out).map_err(failed)? {
            let entry = entry.map_err(failed)?;
            let name = entry.file_name();
            if entry.file_type().map_err(failed)?.is_file()
                && !names.iter().any(|generated| name == *generated)
            {
                std::fs::remove_file(entry.path())
                    .map_err(|error| format!("can't remove {}: {error}", entry.path().display()))?;
            }
        }
        Ok(())
    };
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The folder of the crate whose Rust is this package, which is in the folder `here`. It has the package's name, or the package
/// says which it is. This reads no other crate: `snek` refuses two for one package.
fn find(here: &Path, package: &str) -> Result<PathBuf> {
    let cargo = here.join(CARGO);
    let own: Cargo =
        toml::from_str(&read(&cargo)?).map_err(|error| format!("{}: {error}", cargo.display()))?;
    let repository = root(here)?;
    let root_manifest: Root = manifest(repository)?;
    let name = own.package.metadata.rattle.as_deref().unwrap_or(package);
    let failed = |error: String| {
        format!(
            "{error}: `package.metadata.rattle` in {} has to name the folder in rattle/ whose [rs] is for `{package}`, if that isn't the package's name",
            cargo.display()
        )
    };
    let crates = root_manifest.crate_paths(repository)?;
    let folder = if here != repository
        && here.join("snek.toml").is_file()
        && crates.values().any(|it| it == here)
    {
        here.to_owned()
    } else {
        let wanted = normalize_name(name).map_err(|error| format!("{name}: {error}"))?;
        crates
            .get(&wanted)
            .cloned()
            .or_else(|| {
                crates
                    .values()
                    .find(|path| {
                        path.strip_prefix(repository)
                            .ok()
                            .and_then(|it| it.to_str())
                            .is_some_and(|it| it.replace('\\', "/") == name)
                    })
                    .cloned()
            })
            .ok_or_else(|| {
                failed(format!(
                    "no crate named `{name}` in {}",
                    repository.display()
                ))
            })?
    };
    let rs = of(&folder).map_err(failed)?;
    let rs = rs.ok_or_else(|| failed(format!("{} has no [rs]", folder.display())))?;
    let its = rs.package.as_deref();
    match its.or(folder.file_name().and_then(|it| it.to_str())) {
        Some(it) if it == package => Ok(folder),
        _ => Err(failed(format!(
            "{} is for another package",
            folder.display()
        ))),
    }
}

/// Check every local file named by the proof's source ledger before reading
/// the package. External `COMMIT:path` entries are checked by `snek fetch` or
/// the caller that resolved them. The two bundled build-digest markers are
/// metadata, not filesystem paths.
fn source_paths(folder: &Path) -> Result<Vec<PathBuf>> {
    let path = folder.join("mir/sources.sha256");
    let text = read(&path)?;
    let repository = repository_root(folder)?;
    if text.trim().is_empty() {
        return Err(format!("{} is empty", path.display()));
    }
    let mut workspace = WorkspaceManifests::load(&repository)?;
    verify_settings(folder, &mut workspace, &text)?;
    let mut paths = Vec::new();
    let mut listed = HashSet::new();
    let mut read_files = HashMap::new();
    for line in text.lines() {
        let (expected, name) = line
            .split_once("  ")
            .ok_or_else(|| format!("{} has an invalid line `{line}`", path.display()))?;
        if !proof::is_hash(expected) {
            return Err(format!("{} has an invalid hash for {name}", path.display()));
        }
        // `snek.toml` carries the settings digest used by `snek`'s manifest
        // closure, rather than the file's own SHA-256. The two SNEK markers
        // are build-digest metadata for the same reason. They are all watched
        // above, while ordinary local files are verified byte-for-byte here.
        if name == "snek.toml" || name.contains(':') || name.starts_with("SNEK_") {
            continue;
        }
        let file = repository.join(name);
        let bytes = match fs::read(&file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && bundled_path(name) => {
                continue;
            }
            Err(error) => {
                return Err(format!(
                    "can't read {} named by {}: {error}",
                    file.display(),
                    path.display()
                ));
            }
        };
        if proof::hash_of(&bytes) != expected {
            return Err(format!("{name} changed since its MIR was proved"));
        }
        if name.ends_with(".rt") {
            read_files.insert(file.clone(), bytes);
        }
        listed.insert(file.clone());
        paths.push(file);
    }
    // A ledger can only list files present at proof time. Also check what
    // is on disk now so adding a module or proof invalidates the build.
    let local = workspace.local_chain(folder)?;
    for crate_folder in local {
        let mut of_program: Option<BTreeSet<PathBuf>> =
            (crate_folder == folder).then(BTreeSet::new);
        for part in ["src", "specs", "lemmas", "proofs"] {
            let dir = crate_folder.join(part);
            if dir.try_exists().map_err(|error| error.to_string())? {
                check_new_sources(
                    &crate_folder,
                    &dir,
                    part,
                    &listed,
                    &read_files,
                    &mut of_program,
                )?;
                paths.push(dir);
            }
        }
        paths.push(crate_folder.join("snek.toml"));
    }
    Ok(paths)
}

/// Caches the repository root manifest, discovered crate paths, and parsed crate `snek.toml`
/// entries across `verify_settings` and `local_chain` so `build.rs` does not rescan `rattle/*`
/// or re-parse dependency manifests multiple times.
struct WorkspaceManifests {
    repository: PathBuf,
    root: Root,
    crates: BTreeMap<String, PathBuf>,
    entries: HashMap<PathBuf, Entry>,
}

impl WorkspaceManifests {
    fn load(repository: &Path) -> Result<Self> {
        let root: Root = manifest(repository)?;
        let crates = root.crate_paths(repository)?;
        Ok(Self {
            repository: repository.to_owned(),
            root,
            crates,
            entries: HashMap::new(),
        })
    }

    fn entry(&mut self, folder: &Path) -> Result<Entry> {
        if let Some(entry) = self.entries.get(folder) {
            return Ok(entry.clone());
        }
        let entry: Entry = manifest(folder)?;
        self.entries.insert(folder.to_owned(), entry.clone());
        Ok(entry)
    }

    fn manifest_deps(&mut self, folder: &Path, include_program: bool) -> Result<Vec<String>> {
        let entry = self.entry(folder)?;
        let mut deps = entry.deps;
        if include_program {
            deps.extend(entry.program_deps);
        }
        Ok(deps)
    }

    fn chain(&mut self, folder: &Path, include_program: bool) -> Result<Vec<String>> {
        let mut walk = Walk::default();
        self.walk_chain(folder, include_program, &mut walk)?;
        Ok(walk.found)
    }

    fn walk_chain(&mut self, folder: &Path, include_program: bool, walk: &mut Walk) -> Result<()> {
        let own = relative_crate(folder, &self.repository, &self.repository)?;
        if !walk.active.insert(own.clone()) {
            return Err(format!("dependency cycle through `{own}`"));
        }
        for dep in self.manifest_deps(folder, include_program)? {
            let dep = module_dep(&dep);
            if let Some(path) = self.crates.get(&dep).cloned() {
                if !walk.found.contains(&dep) {
                    self.walk_chain(&path, false, walk)?;
                }
            } else if self.root.external.contains_key(&dep) {
                let dep = format!("external/{dep}");
                if !walk.found.contains(&dep) {
                    walk.found.push(dep);
                }
            } else if BUNDLED_CRATES.contains(&dep.as_str()) && !walk.found.contains(&dep) {
                walk.found.push(dep);
            }
        }
        walk.active.remove(&own);
        walk.found.push(own);
        Ok(())
    }

    fn local_chain(&mut self, folder: &Path) -> Result<Vec<PathBuf>> {
        let names = self.chain(folder, true)?;
        Ok(names
            .into_iter()
            .filter_map(|name| self.crates.get(&name).cloned())
            .collect())
    }
}

#[cfg(test)]
fn local_chain(folder: &Path, repository: &Path) -> Result<Vec<PathBuf>> {
    WorkspaceManifests::load(repository)?.local_chain(folder)
}

/// The files of a dependency that only its own program has, which the ledger leaves out as `snek` does.
fn program_sources(
    folder: &Path,
    read_files: &HashMap<PathBuf, Vec<u8>>,
) -> Result<BTreeSet<PathBuf>> {
    let mut sources = BTreeMap::new();
    let src = folder.join("src");
    if src.try_exists().map_err(|error| error.to_string())? {
        read_sources(&src, "src", read_files, &mut sources)?;
    }
    let of_program = modules::of_program(&sources);
    Ok(of_program.iter().map(|it| folder.join(it)).collect())
}

fn read_sources(
    dir: &Path,
    name: &str,
    read_files: &HashMap<PathBuf, Vec<u8>>,
    found: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let failed = |error| format!("can't read {}: {error}", dir.display());
    for entry in fs::read_dir(dir).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let path = entry.path();
        let own = entry.file_name();
        let own = own
            .to_str()
            .ok_or_else(|| format!("{} isn't UTF-8", path.display()))?;
        let name = format!("{name}/{own}");
        if entry.file_type().map_err(failed)?.is_dir() {
            read_sources(&path, &name, read_files, found)?;
        } else if is_rattle_part(&name) {
            let bytes = match read_files.get(&path) {
                Some(bytes) => bytes.clone(),
                None => fs::read(&path)
                    .map_err(|error| format!("can't read {}: {error}", path.display()))?,
            };
            found.insert(name, bytes);
        }
    }
    Ok(())
}

/// Refuses a source below this folder, `name` in its crate, that the ledger lacks though a proof of its MIR would read it.
fn check_new_sources(
    crate_folder: &Path,
    dir: &Path,
    name: &str,
    listed: &HashSet<PathBuf>,
    read_files: &HashMap<PathBuf, Vec<u8>>,
    of_program: &mut Option<BTreeSet<PathBuf>>,
) -> Result<()> {
    let failed = |error| format!("can't read {}: {error}", dir.display());
    for entry in fs::read_dir(dir).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let path = entry.path();
        let own = entry.file_name();
        let name = format!("{name}/{}", own.to_string_lossy());
        if entry.file_type().map_err(failed)?.is_dir() {
            check_new_sources(crate_folder, &path, &name, listed, read_files, of_program)?;
        } else if is_rattle_part(&name) && !listed.contains(&path) && !modules::is_for_tests(&name)
        {
            let program_only = match of_program {
                Some(set) => set,
                None => of_program.insert(program_sources(crate_folder, read_files)?),
            };
            if !program_only.contains(&path) {
                return Err(format!(
                    "{} changed since its MIR was proved (unlisted source)",
                    path.display()
                ));
            }
        }
    }
    Ok(())
}

fn bundled_path(name: &str) -> bool {
    name.strip_prefix("rattle/")
        .and_then(|it| it.split('/').next())
        .is_some_and(|it| BUNDLED_CRATES.contains(&it))
}

fn repository_root(here: &Path) -> Result<PathBuf> {
    for ancestor in here.ancestors() {
        let path = ancestor.join(CARGO);
        let snek = ancestor.join("snek.toml");
        if !snek.is_file() {
            continue;
        }
        let text = read(&snek)?;
        let found = snek_manifest::repository(&text)
            .map_err(|error| format!("{}: {error}", snek.display()))?;
        if found.is_some_and(|it| it.repository.is_some()) && path.is_file() {
            return Ok(ancestor.to_owned());
        }
    }
    root(here).map(Path::to_owned)
}

fn verify_settings(folder: &Path, workspace: &mut WorkspaceManifests, sources: &str) -> Result<()> {
    let Some((expected, name)) = sources.lines().next().and_then(|it| it.split_once("  ")) else {
        return Err("mir/sources.sha256 has no settings digest".into());
    };
    if name != "snek.toml" || !proof::is_hash(expected) {
        return Err("mir/sources.sha256 has no valid settings digest".into());
    }
    let actual = settings_digest(folder, workspace)?;
    if actual != expected {
        return Err(format!(
            "snek.toml or its dependency closure changed since the MIR was proved ({expected} != {actual})"
        ));
    }
    Ok(())
}

fn settings_digest(folder: &Path, workspace: &mut WorkspaceManifests) -> Result<String> {
    let rattle = match workspace.root.rattle {
        Some(ref rattle) => rattle.clone(),
        None => toml::from_str::<Root>(include_str!("../../snek.toml"))
            .map_err(|error| error.to_string())?
            .rattle
            .ok_or("snek.toml has no [rattle]")?,
    };
    // Not the bundle of any host, as in `settings` of `snek/src/repo.rs`.
    let mut parts = vec![
        rattle.commit,
        stdlib::digest(include_str!("../../rattle/steps.py"))?,
    ];
    let module = |it: &str| {
        if it.starts_with("external/") {
            it.to_owned()
        } else {
            snek_manifest::normalize_name(it).unwrap_or_else(|_| it.to_owned())
        }
    };
    let chain = workspace.chain(folder, true)?;
    let own = relative_crate(folder, &workspace.repository, &workspace.repository)?;
    for item in &chain {
        parts.push(module(item));
        let item_path = workspace.crates.get(item).cloned();
        let declared = match item_path.as_deref() {
            Some(path) => workspace.chain(path, false)?,
            None => vec![item.clone()],
        };
        parts.push(if item == &own {
            chain
                .iter()
                .map(|it| module(it))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            declared
                .iter()
                .map(|it| module(it))
                .collect::<Vec<_>>()
                .join(" ")
        });
        let external_name = item.strip_prefix("external/").unwrap_or(item);
        let outside = workspace.root.external.get(external_name);
        parts.extend(outside.map(External::place));
        if let (None, Some(path)) = (outside, item_path.as_deref())
            && workspace.entry(path)?.model_only
        {
            parts.push("model-only".to_owned());
        }
    }
    let own = workspace.entry(folder)?;
    for (of, module) in own.rs.iter().flat_map(|it| &it.stand_ins) {
        parts.push(format!("stand-in {of}={module}"));
    }
    // The same tables in the same order as `Manifest::wanted` of `snek`.
    let names = |exports: &BTreeMap<String, String>| exports.keys().cloned().collect();
    let wanted = match (own.c, own.rs, own.js) {
        (Some(it), _, _) => Some((names(&it.exports), it.interpreted, it.shown, it.calls)),
        (_, Some(it), _) => Some((it.exports, it.interpreted, it.shown, it.calls)),
        (_, _, Some(it)) => Some((names(&it.exports), Vec::new(), Vec::new(), it.calls)),
        _ => None,
    };
    if let Some((exports, interpreted, shown, calls)) = wanted {
        parts.extend([exports, interpreted, shown].map(|it| it.join(" ")));
        parts.extend(calls);
    }
    Ok(proof::hash_of_parts(&parts))
}

/// The `snek.toml` in this folder, by the one schema that refuses an unknown key.
fn manifest<T: serde::de::DeserializeOwned>(folder: &Path) -> Result<T> {
    let path = folder.join("snek.toml");
    toml::from_str(&read(&path)?).map_err(|error| format!("{}: {error}", path.display()))
}

fn relative_crate(folder: &Path, crates_root: &Path, repository: &Path) -> Result<String> {
    let path = folder
        .strip_prefix(crates_root)
        .or_else(|_| folder.strip_prefix(repository))
        .map_err(|_| format!("{} isn't below the repository", folder.display()))?
        .to_str()
        .map(|it| it.replace('\\', "/").trim_matches('/').to_owned())
        .ok_or_else(|| format!("{} isn't UTF-8", folder.display()))?;
    snek_manifest::normalize_name(&path).map_err(|error| format!("{path}: {error}"))
}

fn module_dep(dep: &str) -> String {
    snek_manifest::normalize_name(dep).unwrap_or_else(|_| dep.to_owned())
}

#[derive(Default)]
struct Walk {
    active: BTreeSet<String>,
    found: Vec<String>,
}

/// Beside `mir.rs`, where each of its lines is from, as [`crate::Map`] reads it.
pub const MAP: &str = "mir.map";

/// Writes the files of [`generate`] for the crate in this folder, whose package [`proof::package`] has.
/// Leaves other files in `out` alone.
pub fn write(folder: &Path, out: &Path, goal: Goal, exports: Option<&[String]>) -> Result<()> {
    let committed = proof::commit(folder)?;
    source_paths(folder)?;
    write_crate_cached(
        folder,
        committed,
        out,
        goal,
        exports,
        cache::root().as_deref(),
    )
    .map(|_| ())
}

/// What else decides whether a crate has a translation, matching `snek/src/rs.rs::trusted`.
fn trusted(folder: &Path) -> Result<String> {
    let axioms = folder.join(AXIOMS);
    let axioms = if axioms.exists() {
        let bytes = fs::read(&axioms)
            .map_err(|error| format!("can't read {}: {error}", axioms.display()))?;
        Digest::of(&bytes).to_string()
    } else {
        "none".to_owned()
    };
    let models = rattle_lower::library::config::model_only(folder)?;
    Ok(format!("{axioms} {}", models.join(" ")))
}

fn write_crate_cached(
    folder: &Path,
    committed: Committed,
    out: &Path,
    goal: Goal,
    exports: Option<&[String]>,
    rs_cache: Option<&Path>,
) -> Result<[&'static str; 6]> {
    let manifest_path = folder.join("snek.toml");
    let manifest_text = read(&manifest_path)?;
    let trusted_before = trusted(folder)?;
    let cache_key = cache::key(
        committed.digest(),
        crate::TRANSLATOR_DIGEST,
        &manifest_text,
        &trusted_before,
        goal,
        exports,
    );
    let files = if let (Some(rs_root), Some(key)) = (rs_cache, cache_key)
        && let Some(cached) = cache::get(rs_root, key)
    {
        cached
    } else {
        let mir_before = committed.digest().to_owned();
        let files = committed
            .load()
            .and_then(|package| generate(package, goal, exports))
            .map_err(|error| format!("{}: {error}", folder.display()))?;
        if let (Some(rs_root), Some(key)) = (rs_cache, cache_key) {
            let unchanged = read(&manifest_path).ok().as_deref() == Some(manifest_text.as_str())
                && proof::committed(folder).ok().as_deref() == Some(mir_before.as_str())
                && trusted(folder).ok().as_deref() == Some(trusted_before.as_str());
            if unchanged {
                // Best-effort population: a read-only cache directory must never fail a build.
                let _ = cache::put(rs_root, key, &files);
            }
        }
        files
    };
    let names = files.each_ref().map(|(name, _)| *name);
    for (name, text) in files {
        let path = out.join(name);
        std::fs::write(&path, text)
            .map_err(|error| format!("can't write {}: {error}", path.display()))?;
    }
    Ok(names)
}

/// Generate from the same folder whose committed hash authenticated this package.
pub fn generate(
    package: VerifiedPackage,
    goal: Goal,
    exports: Option<&[String]>,
) -> Result<[(&'static str, String); 6]> {
    files(&Library::of_crate(package, exports)?, goal)
}
/// The names and the text of the files of a library's Rust.
pub fn files(own: &Library, goal: Goal) -> Result<[(&'static str, String); 6]> {
    let unit = own
        .lower(&[rattle_lower::mono::RuntimeHook::HasKept])?
        .finalize()?;
    let output = crate::emit::emit(
        &unit,
        &crate::emit::Request {
            interface: own.interface(),
            stand_ins: own.stand_ins(),
            modules: own.modules(),
            entries: &[],
            goal,
        },
    )?;
    // Rattle proved the MIR against its own crates, so their contracts are all that it says of the Rust in their place.
    let mut trust = String::new();
    for (of, module) in own.stand_ins() {
        trust += &format!(
            "// {CONDITIONAL}: `::{module}` runs in the place of the crate `{of}`, and only tests say that it keeps its contracts.\n"
        );
    }
    let library = format!(
        "// Written by mir2rs. Don't edit it.\n\
         // Rattle proved the MIR that this is made of, for a 64-bit `core` and `alloc`. mir2rs and rustc are only tested.\n{trust}\
         mod api;\nmod mir;\n\
         #[allow(dead_code, improper_ctypes_definitions, unused_imports, unused_macros)]\n\
         mod rt;\n\
         #[allow(dead_code, unused_unsafe)]\n\
         mod simd;\n\npub use api::*;\n"
    );
    // Each module has its own.
    let uses = match own.modules() {
        LibraryModules::Root(_) => "use crate::mir::{self, *};\nuse crate::rt;\n\n",
        _ => "",
    };
    let api = format!(
        "// Written by mir2rs. Don't edit it.\n{trust}{LINTS}{DOC_LINTS}\n{uses}{}\n",
        output.library.trim_end()
    );
    let [(rt, rt_text), (simd, simd_text)] = runtime();
    Ok([
        ("api.rs", api),
        ("lib.rs", library),
        ("mir.rs", crate::module(&output.mir)),
        // The items come last.
        (
            MAP,
            output.map.after(crate::module("").lines().count()).text(),
        ),
        (rt, rt_text),
        (simd, simd_text),
    ])
}
