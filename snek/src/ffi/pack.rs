//! Build bindings and native libraries from one checkout and package only the attested files.

mod archive;
mod kotlin;
mod native;
mod node;
mod python;
mod swift;

use super::{Language, Task, place};
use crate::repo::Repo;
use crate::tools_bundle::ToolsBundle;
use anyhow::{Context, Result, anyhow, bail, ensure};
use archive::{Entries, directory, stamp};
use mir2llvm::{NativeOptions, NativeTarget};
use native::Libraries;
use semver::Version;
use serde_json::Value;
use serde_json::json;
use snek::Digest;
use snek::manifest::Manifest;
use snek_ffi::Caller;
use snek_ffi::lock::{self, Lock};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(test)]
mod test;

const LANGUAGES: [Language; 7] = [
    Language::Python,
    Language::Swift,
    Language::Kotlin,
    Language::C,
    Language::Cpp,
    Language::Go,
    Language::Node,
];

/// What to pack, and from where.
pub(super) struct Request<'a> {
    pub program: &'a str,
    /// All seven native ones if there is none.
    pub languages: Vec<Language>,
    pub out: Option<PathBuf>,
    /// Only for these. The attestation of each package names those that it has.
    pub targets: Vec<String>,
    /// Optimize the web package for size (`snek js --size`). Only supported for `--lang web`.
    pub size: bool,
    /// The commit of the release to compare `api.json` with, instead of that of the last tag.
    pub baseline: Option<String>,
    pub maven_group: Option<String>,
}

pub(super) fn run(request: Request) -> Result<()> {
    let Request {
        program,
        languages: requested,
        out,
        targets,
        size,
        baseline,
        maven_group,
    } = request;
    let languages = if requested.is_empty() {
        LANGUAGES.to_vec()
    } else {
        requested
    };
    check_size(size, &languages)?;
    let repo = Repo::find()?;
    ensure!(
        git(&repo.root, ["status", "--porcelain"])?
            .trim()
            .is_empty(),
        "snek ffi pack requires a clean checkout"
    );
    let commit = git(&repo.root, ["rev-parse", "HEAD"])?;
    let manifest = repo.manifest()?;
    let (folder, is_several) = place(&repo, &manifest, program)?;
    let names = if is_several {
        let text = fs::read_to_string(folder.join(snek_ffi::MANIFEST))?;
        #[derive(serde::Deserialize)]
        struct Library {
            crates: Vec<CrateName>,
        }
        #[derive(serde::Deserialize)]
        struct CrateName {
            #[serde(rename = "crate")]
            name: String,
        }
        toml::from_str::<Library>(&text)?
            .crates
            .into_iter()
            .map(|it| it.name)
            .collect()
    } else {
        vec![program.to_owned()]
    };
    crate::glue::stage_for_names(&repo, &manifest, &names)?;
    crate::ensure_named_fresh(&repo, &manifest, &names)?;
    let library = read_library(&folder, &languages)?;
    let mut seen = BTreeSet::new();
    for language in &languages {
        ensure!(
            seen.insert(language_name(*language)),
            "language requested twice"
        );
    }

    let package_name = library.name.clone();
    let source = cargo_manifest(&repo, &folder, &library.name)?;
    let facts = Facts::read(&source, &repo.root)?;
    let package_version = &facts.version;
    if languages.contains(&Language::Python) {
        python::check_version(package_version)?;
    }
    let settings = manifest.root();
    let group = kotlin::group(
        maven_group.as_deref(),
        settings.release.as_ref(),
        &package_name,
    )?;
    let commit = commit.trim();
    check_commits(commit, &settings.rattle.commit)?;
    let is_default_output = out.is_none();
    let output = out.unwrap_or_else(|| {
        repo.root
            .join(".tmp/ffi-pack")
            .join(program.replace('/', "_"))
            .join(package_version)
    });
    let output = if output.is_absolute() {
        output
    } else {
        std::env::current_dir()?.join(output)
    };

    // Reject an occupied --out before building. Check again under the publication lock.
    check_output(&output, is_default_output)?;
    // All of it is made beside the output, which stays as it is if anything here fails.
    let parent = output.parent().context("the output is a root")?;
    fs::create_dir_all(parent).with_context(|| parent.display().to_string())?;
    let staging = tempfile::Builder::new()
        .prefix(".ffi-pack-")
        .tempdir_in(parent)?;
    let staged = staging.path().join("packed");
    let bindings = staged.join("bindings");
    fs::create_dir_all(&bindings)
        .with_context(|| format!("create binding staging {}", bindings.display()))?;

    // Reuse the ordinary generator.  It writes the generated Rattle crate beside the binding
    // files when `--out` is supplied, so this does not dirty the caller's checkout.
    let native_languages: Vec<_> = languages
        .iter()
        .copied()
        .filter(|it| !matches!(it, Language::Web))
        .collect();
    let callers: Vec<_> = languages.iter().map(Language::locked).collect();
    check_release(
        &repo.root,
        &folder,
        &source,
        package_version,
        &package_name,
        baseline,
        &callers,
        || Lock::of(&folder, &callers).map_err(|it| anyhow!(it)),
    )?;
    if !native_languages.is_empty() {
        super::run(Task {
            programs: vec![program.to_owned()],
            lang: native_languages,
            out: Some(bindings.clone()),
            lock: false,
            check: true,
            // The `api.json` of this commit has to be of its MIR. A release that breaks an earlier one is another matter.
            breaking: false,
            targets: Vec::new(),
            size: false,
            baseline: None,
            maven_group: None,
            version: None,
            artifacts: None,
            first_release: false,
            dry_run: false,
            no_check: false,
            max: None,
            swift_repo: None,
            go_repo: None,
            allow_stale_mir: false,
        })
        .with_context(|| format!("generate bindings for {program}"))?;
    }

    let kotlin = languages
        .contains(&Language::Kotlin)
        .then(|| kotlin::Tools::discover(&bindings))
        .transpose()?;
    let tools = ToolsBundle::of(Some(settings), crate::cache()?);
    let wanted = wanted(&languages, &targets)?;
    let has_web = languages.contains(&Language::Web);
    let has_drivers =
        |kind: &Kind| crate::c::has_drivers(&manifest, &format!("{package_name}_{}", kind.suffix));
    tools.ready(&needs(&wanted, has_web, has_drivers)?)?;
    if has_web {
        // The folder says what a library of several crates exports of each.
        let crates = if is_several {
            vec![program.to_owned()]
        } else {
            library.api.crates.clone()
        };
        let mut command = Command::new(std::env::current_exe()?);
        command
            .args(web_js_args(&crates, &bindings.join("web"), size))
            .current_dir(&repo.root);
        mir2llvm::tools::forward(&mut command);
        run_tool(&mut command)?;
    }

    let libraries = staged.join("libraries");
    fs::create_dir_all(&libraries)
        .with_context(|| format!("create library staging {}", libraries.display()))?;
    let mir = mir_inputs(&repo, &manifest, &library, &languages)?;
    let pack = Pack {
        may_panic: &library.api.may_panic,
        root: &staged,
        name: &package_name,
        facts: &facts,
        source_commit: commit,
        rattle_commit: &settings.rattle.commit,
        axioms: axioms(&repo, &manifest, mir.all.keys())?,
        mir,
        maven_group: group,
        kotlin,
    };
    build_native(&repo, &manifest, &package_name, &wanted, commit, &libraries)?;
    let metadata = pack.write(&languages)?;
    fs::write(staged.join("metadata.json"), stamp(&metadata)?)?;
    publish(&staged, &output, is_default_output)?;
    println!("{metadata}");
    println!(
        "packed {} {} at {}",
        package_name,
        package_version,
        output.display()
    );
    Ok(())
}

fn check_size(size: bool, languages: &[Language]) -> Result<()> {
    if !size {
        return Ok(());
    }
    let unsupported: Vec<_> = languages
        .iter()
        .copied()
        .filter(|it| !matches!(it, Language::Web))
        .map(language_name)
        .collect();
    ensure!(
        unsupported.is_empty(),
        "--size is only supported for --lang web, not {}",
        unsupported.join(", ")
    );
    Ok(())
}

fn web_js_args(crates: &[String], out: &Path, size: bool) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = vec!["js".into()];
    args.extend(crates.iter().map(Into::into));
    if size {
        args.push("--size".into());
    }
    args.push("--out".into());
    args.push(out.as_os_str().to_owned());
    args
}

fn check_output(output: &Path, is_default_output: bool) -> Result<()> {
    if !is_default_output && output.exists() {
        ensure!(
            output.is_dir() && output.read_dir()?.next().is_none(),
            "--out {} must be an empty directory",
            output.display()
        );
    }
    Ok(())
}

fn publish(staged: &Path, output: &Path, is_default_output: bool) -> Result<()> {
    let _lock = crate::store::output_lock(output)?;
    check_output(output, is_default_output)?;
    let previous = staged.with_file_name("previous");
    if output.exists() {
        fs::rename(output, &previous).with_context(|| output.display().to_string())?;
    }
    if let Err(error) = fs::rename(staged, output) {
        if previous.exists() {
            fs::rename(previous, output)?;
        }
        return Err(error).with_context(|| output.display().to_string());
    }
    Ok(())
}

/// Refuses what breaks a caller of the last release in one of these languages, unless this version is an incompatible one. That release is the highest
/// `NAME-ffi-vVERSION` tag below this commit, or what `--baseline` says. Without either, there is nothing to break.
#[allow(clippy::too_many_arguments)] // One caller, which has each by itself.
fn check_release(
    root: &Path,
    folder: &Path,
    manifest: &Path,
    version: &str,
    name: &str,
    baseline: Option<String>,
    languages: &[lock::Language],
    now: impl FnOnce() -> Result<Lock>,
) -> Result<()> {
    let (commit, old_version) = match baseline {
        Some(it) => {
            let commit = git(root, ["rev-parse", "--verify", &format!("{it}^{{commit}}")])?;
            let commit = commit.trim().to_owned();
            let text = shown(root, &commit, manifest)?
                .with_context(|| format!("--baseline {it} has no {}", manifest.display()))?;
            (commit, parsed(&cargo_version_text(&text)?)?)
        }
        None => {
            let prefix = format!("{name}-ffi-v");
            let tags = git(
                root,
                ["tag", "--merged", "HEAD", "--list", &format!("{prefix}*")],
            )?;
            let mut last: Option<(String, Version)> = None;
            for tag in tags.lines() {
                let version = parsed(tag.strip_prefix(&prefix).context("another tag")?)
                    .with_context(|| format!("the tag {tag}"))?;
                if last.as_ref().is_none_or(|it| it.1 < version) {
                    last = Some((tag.to_owned(), version));
                }
            }
            match last {
                Some((tag, version)) => (format!("refs/tags/{tag}"), version),
                None => {
                    println!("no {prefix}* tag is below this commit, so this breaks no release");
                    return Ok(());
                }
            }
        }
    };
    let breaks = match shown(root, &commit, &folder.join(lock::FILE))? {
        Some(old) => {
            let old = Lock::read(&old).map_err(|it| anyhow!(it))?;
            old.breaks(&now()?, languages).map_err(|it| anyhow!(it))?
        }
        // Nothing says what it exported.
        None => vec![format!("{commit} has no {}", lock::FILE)],
    };
    ensure!(
        breaks.is_empty() || is_incompatible(&old_version, &parsed(version)?),
        "this may break callers of {name} {old_version}, so {version} has to be an incompatible version:\n{}",
        breaks.join("\n")
    );
    Ok(())
}

/// A file as it was in a commit, if that has it.
fn shown(root: &Path, commit: &str, path: &Path) -> Result<Option<String>> {
    let path = path.strip_prefix(root)?.to_string_lossy();
    if git(root, ["ls-tree", "--name-only", commit, "--", &path])?.is_empty() {
        return Ok(None);
    }
    git(root, ["show", &format!("{commit}:{path}")]).map(Some)
}

fn parsed(version: &str) -> Result<Version> {
    Version::parse(version).with_context(|| format!("{version} is no version"))
}

/// Whether Cargo and npm would never take the new version for the old one.
fn is_incompatible(old: &Version, new: &Version) -> bool {
    let series = |it: &Version| match (it.major, it.minor) {
        (0, 0) => (0, 0, it.patch),
        (0, minor) => (0, minor, 0),
        (major, _) => (major, 0, 0),
    };
    new > old && series(new) != series(old)
}

fn cargo_version_text(text: &str) -> Result<String> {
    let value: toml::Value = toml::from_str(text).context("parse Cargo.toml")?;
    value
        .get("package")
        .and_then(|it| it.get("version"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .context("Cargo.toml has no package.version")
}

pub(crate) fn read_library(folder: &Path, languages: &[Language]) -> Result<snek_ffi::Library> {
    let caller = languages
        .iter()
        .find(|it| !matches!(it, Language::Web))
        .map(Language::caller)
        .unwrap_or(Caller::JavaScript);
    snek_ffi::read(folder, caller)
        .map_err(|it| anyhow!(it))
        .with_context(|| format!("read FFI library {}", folder.display()))
}

/// Only glue added by the packager is language-specific. An API crate can itself
/// have a name like "demo_c".
pub(crate) struct MirInputs {
    pub(crate) all: BTreeMap<String, String>,
    glue: BTreeMap<String, &'static str>,
}

impl MirInputs {
    pub(crate) fn for_language(&self, language: Language) -> BTreeMap<String, String> {
        let mut inputs = self.all.clone();
        for (name, suffix) in &self.glue {
            if !kinds(language).iter().any(|kind| kind.suffix == *suffix) {
                inputs.remove(name);
            }
        }
        inputs
    }
}

pub(crate) fn mir_inputs(
    repo: &Repo,
    manifest: &Manifest,
    library: &snek_ffi::Library,
    languages: &[Language],
) -> Result<MirInputs> {
    let mut result = BTreeMap::new();
    let mut glue = BTreeMap::new();
    fn add_mir(result: &mut BTreeMap<String, String>, name: &str, folder: PathBuf) -> Result<()> {
        let path = folder.join("mir/rpkg.sha256");
        ensure!(path.is_file(), "{} has no committed MIR", folder.display());
        result.insert(name.to_owned(), sha256(&path)?);
        Ok(())
    }
    for name in &library.api.crates {
        let folder_name = manifest.folder(name)?;
        let folder = repo.folder(folder_name);
        add_mir(
            &mut result,
            &snek::manifest::module_name(folder_name),
            folder,
        )?;
    }
    ensure!(!result.is_empty(), "no API MIR inputs for {}", library.name);
    for language in languages {
        for kind in kinds(*language) {
            let name = format!("{}_{}", library.name, kind.suffix);
            if !result.contains_key(&name) {
                let folder = match manifest.folder(&name) {
                    Ok(it) => repo.folder(it),
                    Err(_) => repo.folder(&format!("{}/{}", repo.primary_root()?, name)),
                };
                add_mir(&mut result, &name, folder)
                    .with_context(|| format!("need committed MIR for {name}. Run `snek ffi` for that language and `snek prove --write {name}`"))?;
                glue.insert(name, kind.suffix);
            }
        }
    }
    Ok(MirInputs { all: result, glue })
}

/// What the `imports.axioms` of each of these crates names, if it has one.
fn axioms<'a>(
    repo: &Repo,
    manifest: &Manifest,
    crates: impl Iterator<Item = &'a String>,
) -> Result<BTreeMap<String, Vec<String>>> {
    let mut found = BTreeMap::new();
    for name in crates {
        let folder = repo.folder(manifest.folder(name)?);
        let path = folder.join(rattle_lower::binding::AXIOMS);
        if path.exists() {
            let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
            found.insert(name.clone(), axiom_paths(&text));
        }
    }
    Ok(found)
}

fn axiom_paths(text: &str) -> Vec<String> {
    let lines = text.lines().filter_map(|it| it.strip_prefix("axiom "));
    lines
        .filter_map(|it| Some(it.split_once(',')?.0.to_owned()))
        .collect()
}

fn cargo_manifest(repo: &Repo, folder: &Path, name: &str) -> Result<PathBuf> {
    let candidates = [
        folder.join("Cargo.toml"),
        repo.root.join("generated").join(name).join("Cargo.toml"),
        repo.root
            .join("generated")
            .join(name.replace('-', "_"))
            .join("Cargo.toml"),
    ];
    candidates
        .iter()
        .find(|path| path.is_file())
        .cloned()
        .with_context(|| format!("no Cargo.toml for FFI package {name}"))
}

fn git<const N: usize>(root: &Path, args: [&str; N]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .context("start git")?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn language_name(language: Language) -> &'static str {
    match language {
        Language::C => "c",
        Language::Cpp => "cpp",
        Language::Go => "go",
        Language::Swift => "swift",
        Language::Python => "python",
        Language::Kotlin => "kotlin",
        Language::Node => "node",
        Language::Web => "web",
    }
}

/// One library of one crate, for some targets.
struct Kind {
    /// Where the packager looks for it.
    folder: &'static str,
    suffix: &'static str,
    python: Option<mir2llvm::python::Abi>,
    node: bool,
    targets: &'static [&'static str],
}

const DESKTOP: [&str; 6] = [
    "linux-x64",
    "linux-arm64",
    "mac-x64",
    "mac-arm64",
    "windows-x64",
    "windows-arm64",
];

fn kinds(language: Language) -> &'static [Kind] {
    match language {
        Language::C | Language::Cpp | Language::Go | Language::Swift => &[Kind {
            folder: "c",
            suffix: "c",
            python: None,
            node: false,
            targets: &[
                "linux-x64",
                "linux-arm64",
                "mac-x64",
                "mac-arm64",
                "windows-x64",
                "windows-arm64",
                "ios-arm64",
                "ios-simulator-arm64",
                "android-x64",
                "android-arm64",
            ],
        }],
        Language::Python => &[
            Kind {
                folder: "python/abi3",
                suffix: "py",
                python: Some(mir2llvm::python::Abi::Abi3),
                node: false,
                targets: &DESKTOP,
            },
            Kind {
                folder: "python/abi3t",
                suffix: "py",
                python: Some(mir2llvm::python::Abi::Abi3t),
                node: false,
                targets: &DESKTOP,
            },
        ],
        Language::Kotlin => &[Kind {
            folder: "kotlin",
            suffix: "kt",
            python: None,
            node: false,
            targets: &[
                "linux-x64",
                "linux-arm64",
                "mac-x64",
                "mac-arm64",
                "windows-x64",
                "windows-arm64",
                "android-x64",
                "android-arm64",
            ],
        }],
        // Windows needs a list of what Node-API exports, which `snek c` doesn't write.
        Language::Node => &[Kind {
            folder: "node",
            suffix: "node",
            python: None,
            node: true,
            targets: &[
                "linux-x64",
                "linux-arm64",
                "mac-x64",
                "mac-arm64",
                "android-x64",
                "android-arm64",
            ],
        }],
        Language::Web => &[],
    }
}

/// The kinds of libraries to build, each once, by their folders and with their targets.
type Wanted = BTreeMap<&'static str, (&'static Kind, Vec<&'static str>)>;

/// Those that the languages need, for only these targets if there are any.
fn wanted(languages: &[Language], only: &[String]) -> Result<Wanted> {
    let known: BTreeSet<_> = LANGUAGES
        .iter()
        .flat_map(|it| kinds(*it))
        .flat_map(|it| it.targets)
        .collect();
    for it in only {
        ensure!(known.contains(&it.as_str()), "there is no target {it}");
    }
    let mut wanted = BTreeMap::new();
    for language in languages {
        for kind in kinds(*language) {
            let is_wanted = |it: &&&str| only.is_empty() || only.iter().any(|one| one == **it);
            let targets: Vec<&str> = kind.targets.iter().filter(is_wanted).copied().collect();
            ensure!(
                !targets.is_empty(),
                "{} has no library for {}",
                language_name(*language),
                only.join(", ")
            );
            wanted.insert(kind.folder, (kind, targets));
        }
    }
    Ok(wanted)
}

/// The programs that build and check them, and a web package if there is one.
fn needs(
    wanted: &Wanted,
    has_web: bool,
    has_drivers: impl Fn(&Kind) -> Result<bool>,
) -> Result<Vec<&'static str>> {
    let mut needs = BTreeSet::new();
    if has_web {
        needs.extend(mir2llvm::web::TOOLS);
    }
    for (kind, targets) in wanted.values() {
        let has_drivers = has_drivers(kind)?;
        for target in targets {
            let target = NativeTarget::named(target).map_err(|it| anyhow!(it))?;
            needs.extend(mir2llvm::library::needs(
                &NativeOptions::new(target),
                has_drivers,
            ));
            // The exports of a DLL of any language, and the glibc that a wheel with a driver asks for.
            let is_linux = !target.is_windows() && !target.is_apple() && !target.is_android();
            let is_wheel = is_linux && kind.suffix == "py";
            if target.is_windows() || (is_wheel && has_drivers) {
                needs.insert("llvm-readobj");
            }
        }
    }
    Ok(needs.into_iter().collect())
}

/// Builds each library once in-process, sharing the workspace manifest, decoded glue packages,
/// and per-target compiled `runtime.ll`, and writes beside it of which commit and MIR it is.
fn build_native(
    repo: &Repo,
    manifest: &Manifest,
    name: &str,
    wanted: &Wanted,
    commit: &str,
    libraries: &Path,
) -> Result<()> {
    let mut jobs = Vec::new();
    let mut unique_glues = BTreeSet::new();
    let mut unique_targets = BTreeMap::new();
    for (kind, targets) in wanted.values() {
        let glue = format!("{name}_{}", kind.suffix);
        crate::c::validate_programs(
            manifest,
            std::slice::from_ref(&glue),
            kind.python,
            kind.node,
        )?;
        unique_glues.insert(glue.clone());
        for &target_name in targets {
            let target = NativeTarget::named(target_name).map_err(|it| anyhow!(it))?;
            unique_targets.insert(target.name(), target);
            jobs.push((*kind, glue.clone(), target));
        }
    }
    if !unique_glues.is_empty() {
        let glue_list: Vec<String> = unique_glues.iter().cloned().collect();
        // Stage and verify freshness of all glue crates once instead of per (kind, target) build.
        crate::glue::stage_for_names(repo, manifest, &glue_list)?;
        crate::ensure_named_fresh(repo, manifest, &glue_list)?;
        let model_only =
            rattle_lower::library::config::model_only_in(&repo.root).map_err(|it| anyhow!(it))?;
        let loaded_workers = crate::jobs::bounded(glue_list.len())?.min(glue_list.len());
        let next_glue = AtomicUsize::new(0);
        let loaded_map: Mutex<BTreeMap<String, crate::c::LoadedCrate>> =
            Mutex::new(BTreeMap::new());
        let load_err: Mutex<Vec<String>> = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..loaded_workers {
                let glue_list = &glue_list;
                let next_glue = &next_glue;
                let loaded_map = &loaded_map;
                let load_err = &load_err;
                scope.spawn(move || {
                    while let Some(glue) = glue_list.get(next_glue.fetch_add(1, Ordering::Relaxed))
                    {
                        match crate::c::load_crate(repo, manifest, glue, false, false) {
                            Ok(item) => {
                                loaded_map
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                                    .insert(glue.clone(), item);
                            }
                            Err(error) => {
                                load_err
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                                    .push(format!("{glue}: {error:#}"));
                            }
                        }
                    }
                });
            }
        });
        let load_err = load_err
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure!(load_err.is_empty(), "{}", load_err.join("\n"));
        let loaded = loaded_map
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        // Compile and settle `runtime.c` once per unique target instead of once per (kind, target).
        let runtime_dir = tempfile::tempdir().context("create shared runtime staging directory")?;
        let target_list: Vec<NativeTarget> = unique_targets.into_values().collect();
        let rt_workers = crate::jobs::bounded(target_list.len())?.min(target_list.len().max(1));
        let next_rt = AtomicUsize::new(0);
        let runtimes_map: Mutex<BTreeMap<&'static str, PathBuf>> = Mutex::new(BTreeMap::new());
        let rt_err: Mutex<Vec<String>> = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..rt_workers {
                let target_list = &target_list;
                let next_rt = &next_rt;
                let runtimes_map = &runtimes_map;
                let rt_err = &rt_err;
                let runtime_root = runtime_dir.path();
                scope.spawn(move || {
                    while let Some(&target) =
                        target_list.get(next_rt.fetch_add(1, Ordering::Relaxed))
                    {
                        let options = NativeOptions {
                            facts: mir2llvm::Facts::ALL,
                            ..NativeOptions::new(target)
                        };
                        let work = runtime_root.join(target.name());
                        match mir2llvm::library::compile_runtime(
                            &options,
                            &repo.root,
                            &work,
                            crate::c::LIMIT,
                        ) {
                            Ok(path) => {
                                runtimes_map
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                                    .insert(target.name(), path);
                            }
                            Err(error) => {
                                rt_err
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                                    .push(format!("runtime for {}: {error}", target.name()));
                            }
                        }
                    }
                });
            }
        });
        let rt_err = rt_err
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure!(rt_err.is_empty(), "{}", rt_err.join("\n"));
        let runtimes = runtimes_map
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        let ctx = crate::c::BuildContext {
            repo,
            manifest,
            loaded: &loaded,
            model_only: &model_only,
        };
        let next = AtomicUsize::new(0);
        let failed = Mutex::new(Vec::new());
        let workers = crate::jobs::bounded(jobs.len())?.min(jobs.len().max(1));
        std::thread::scope(|scope| {
            for _ in 0..workers {
                let ctx = &ctx;
                let jobs = &jobs;
                let runtimes = &runtimes;
                let next = &next;
                let failed = &failed;
                scope.spawn(move || {
                    while let Some((kind, glue, target)) =
                        jobs.get(next.fetch_add(1, Ordering::Relaxed))
                    {
                        let lib_name = if kind.suffix == "node" {
                            name
                        } else {
                            glue.as_str()
                        };
                        let out = libraries.join(kind.folder).join(target.name());
                        let config = crate::c::BuildConfig {
                            level: 3,
                            debug: false,
                            simd_report: false,
                            python: kind.python,
                            node: kind.node,
                            sanitize: false,
                            quiet: true,
                        };
                        let runtime_ir = runtimes.get(target.name()).map(PathBuf::as_path);
                        if let Err(error) = crate::c::build_loaded(
                            ctx,
                            std::slice::from_ref(glue),
                            &config,
                            lib_name,
                            *target,
                            &out,
                            runtime_ir,
                        ) && let Ok(mut failed) = failed.lock()
                        {
                            failed.push(format!("{glue} for {}: {error:#}", target.name()));
                        }
                    }
                });
            }
        });
        let failed = failed
            .into_inner()
            .map_err(|_| anyhow!("a build panicked"))?;
        ensure!(failed.is_empty(), "{}", failed.join("\n"));
    }
    for (kind, _) in wanted.values() {
        let glue = format!("{name}_{}", kind.suffix);
        let folder = libraries.join(kind.folder);
        let files = native::files(&folder)?
            .into_iter()
            .map(|(relative, path)| Ok((relative, sha256(&path)?)))
            .collect::<Result<BTreeMap<_, _>>>()?;
        let mir = match manifest.folder(&glue) {
            Ok(it) => repo.folder(it),
            Err(_) => repo.folder(&format!("{}/{}", repo.primary_root()?, glue)),
        }
        .join("mir/rpkg.sha256");
        let mir = sha256(&mir)?;
        let text = json!({ "source_commit": commit, "crate": glue, "mir": mir, "files": files });
        fs::write(folder.join("snek-ffi.json"), text.to_string())?;
    }
    Ok(())
}

fn sha256(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| path.display().to_string())?;
    Ok(snek::Digest::of(&bytes).to_string())
}

fn run_tool(command: &mut Command) -> Result<String> {
    let output = command
        .output()
        .with_context(|| format!("start {command:?}"))?;
    ensure!(
        output.status.success(),
        "{command:?} failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?)
}

fn check_commits(source: &str, rattle: &str) -> Result<()> {
    let lower_hex = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    };
    ensure!(
        source.len() == 40 && lower_hex(source),
        "source commit must be a full lowercase git commit"
    );
    ensure!(
        (8..=40).contains(&rattle.len()) && lower_hex(rattle),
        "rattle commit must be a lowercase git commit"
    );
    Ok(())
}

struct Facts {
    cargo_name: String,
    version: String,
    license: String,
    repository: String,
}

impl Facts {
    fn read(source: &Path, root: &Path) -> Result<Self> {
        let read = |path: &Path| -> Result<toml::Table> {
            toml::from_str(&fs::read_to_string(path).with_context(|| path.display().to_string())?)
                .with_context(|| format!("parse {}", path.display()))
        };
        let manifest = read(source)?;
        let package = manifest
            .get("package")
            .and_then(toml::Value::as_table)
            .with_context(|| format!("{} has no [package] table", source.display()))?;
        // Generated crates omit license and repository. Never inherit from outside this checkout.
        let mut workspace = None;
        for ancestor in source
            .ancestors()
            .skip(1)
            .take_while(|dir| dir.starts_with(root))
        {
            let path = ancestor.join("Cargo.toml");
            if path.try_exists()? {
                let above = read(&path)?;
                if let Some(table) = above.get("workspace") {
                    workspace = table.get("package").cloned();
                    break;
                }
            }
        }
        let field = |key: &str| -> Result<String> {
            let value = match package.get(key) {
                Some(it) if it.get("workspace").and_then(toml::Value::as_bool) != Some(true) => {
                    Some(it)
                }
                _ => workspace.as_ref().and_then(|table| table.get(key)),
            };
            let value = value
                .and_then(toml::Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .with_context(|| {
                    format!("neither {} nor its workspace has a {key}", source.display())
                })?;
            ensure!(!value.contains(char::is_control), "invalid Cargo {key}");
            Ok(value.to_owned())
        };
        let cargo_name = package
            .get("name")
            .and_then(toml::Value::as_str)
            .filter(|s| !s.is_empty())
            .context("Cargo.toml has no package.name")?
            .to_owned();
        let version = package
            .get("version")
            .and_then(toml::Value::as_str)
            .context("Cargo.toml has no package.version")?
            .to_owned();
        parsed(&version)?;
        let license = field("license")?;
        let repository = field("repository")?;
        ensure!(
            repository.strip_prefix("https://").is_some_and(|path| {
                path.split('/').count() == 3
                    && path
                        .split('/')
                        .all(|part| !part.is_empty() && !part.contains(char::is_whitespace))
            }),
            "the repository {repository} isn't an https://HOST/OWNER/NAME"
        );
        Ok(Self {
            cargo_name,
            version,
            license,
            repository,
        })
    }
}

struct Pack<'a> {
    may_panic: &'a BTreeSet<Vec<String>>,
    root: &'a Path,
    name: &'a str,
    facts: &'a Facts,
    source_commit: &'a str,
    rattle_commit: &'a str,
    mir: MirInputs,
    /// The foreign functions whose contracts the proof of each of those crates assumes.
    axioms: BTreeMap<String, Vec<String>>,
    maven_group: &'a str,
    kotlin: Option<kotlin::Tools>,
}

impl Pack<'_> {
    fn write(&self, languages: &[Language]) -> Result<Value> {
        // Verify both Python ABIs before writing either wheel. The C family shares one check.
        let libraries = Libraries::verify(self, languages)?;
        let mut artifacts = vec![];
        for &language in languages {
            match language {
                Language::C | Language::Cpp => {
                    artifacts.push(self.c_archive(language, libraries.get("c")?)?)
                }
                Language::Go => artifacts.push(self.go(libraries.get("c")?)?),
                Language::Swift => artifacts.push(self.swift(libraries.get("c")?)?),
                Language::Python => artifacts.extend(self.python(&libraries)?),
                Language::Kotlin => artifacts.extend(self.kotlin(libraries.get("kotlin")?)?),
                Language::Node => artifacts.push(self.npm(Some(libraries.get("node")?))?),
                Language::Web => artifacts.push(self.npm(None)?),
            }
        }
        artifacts.sort();
        let mut info = self.metadata(None);
        info.insert("artifacts", json!(artifacts));
        Ok(json!(info))
    }

    fn metadata(&self, language: Option<Language>) -> BTreeMap<&'static str, Value> {
        // Packing another language alongside this one must not change its bytes.
        let mir = match language {
            Some(language) => self.mir.for_language(language),
            None => self.mir.all.clone(),
        };
        let mut axioms = self.axioms.clone();
        axioms.retain(|name, _| mir.contains_key(name));
        BTreeMap::from([
            ("schema", json!(1)),
            ("name", json!(self.name)),
            ("version", json!(self.facts.version)),
            ("cargo_name", json!(self.facts.cargo_name)),
            ("source_commit", json!(self.source_commit)),
            ("mir", json!(mir)),
            ("axioms", json!(axioms)),
            ("rattle_commit", json!(self.rattle_commit)),
            (
                "proof",
                json!(
                    "Rattle proves the 64-bit MIR, assuming the contracts of the foreign functions in `axioms`. Those functions, translation, native code, packaging layouts and generated bindings are tested."
                ),
            ),
        ])
    }

    fn attest<'a>(
        &self,
        entries: &mut Entries,
        path: &str,
        language: Language,
        targets: impl IntoIterator<Item = &'a str>,
    ) -> Result<()> {
        let mut info = self.metadata(Some(language));
        info.insert("may_panic", json!(self.may_panic));
        if language != Language::Web {
            let targets: BTreeSet<_> = targets.into_iter().collect();
            ensure!(
                !targets.is_empty(),
                "no native libraries for {}",
                language_name(language)
            );
            info.insert("targets", json!(targets));
        }
        let files: BTreeMap<_, _> = entries
            .iter()
            .map(|(name, bytes)| (name, Digest::of(bytes)))
            .collect();
        info.insert("files", json!(files));
        ensure!(
            entries.insert(path.to_owned(), stamp(&info)?).is_none(),
            "duplicate {path}"
        );
        Ok(())
    }

    fn bindings(&self, folder: &str) -> PathBuf {
        self.root.join("bindings").join(folder)
    }

    fn tar(&self, suffix: &str, entries: &Entries) -> Result<String> {
        let file = format!("{}-{}{suffix}.tar.gz", self.name, self.facts.version);
        archive::tar(&self.root.join(&file), entries)?;
        Ok(file)
    }
}
