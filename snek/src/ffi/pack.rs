//! Deterministic distribution of the files emitted by `snek ffi`.
//!
//! The package formats themselves are deliberately kept in the small Python builder in
//! `ffi/release`.  This module owns the repository-facing part of the operation.  It resolves
//! the same library that the binding command resolves, materializes every requested language,
//! builds native libraries from committed MIR when they are available, and passes the attested
//! inputs to the builder.

use super::{Language, Task, place};
use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, bail, ensure};
use semver::Version;
use serde_json::json;
use snek::manifest::{Manifest, name_of};
use snek_ffi::Caller;
use snek_ffi::lock::Lock;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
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
    /// The commit of the release to compare `api.json` with, instead of that of the last tag.
    pub baseline: Option<String>,
}

pub(super) fn run(request: Request) -> Result<()> {
    let Request {
        program,
        languages: requested,
        out,
        targets,
        baseline,
    } = request;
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
    let languages = if requested.is_empty() {
        LANGUAGES.to_vec()
    } else {
        requested
    };
    let caller = languages
        .iter()
        .find(|it| !matches!(it, Language::Web))
        .map(Language::caller)
        .unwrap_or(Caller::JavaScript);
    let library = snek_ffi::read(&folder, caller)
        .map_err(|it| anyhow!(it))
        .with_context(|| format!("read FFI library {}", folder.display()))?;
    let mut seen = BTreeSet::new();
    for language in &languages {
        ensure!(
            seen.insert(language_name(*language)),
            "language requested twice"
        );
    }

    let package_name = library.name.clone();
    let source = cargo_manifest(&repo, &folder, &library.name)?;
    let package_version = cargo_version(&source)?;
    let is_default_output = out.is_none();
    let output = out.unwrap_or_else(|| {
        repo.root
            .join(".tmp/ffi-pack")
            .join(program.replace('/', "_"))
            .join(&package_version)
    });
    let output = if output.is_absolute() {
        output
    } else {
        std::env::current_dir()?.join(output)
    };
    if !is_default_output && output.exists() {
        ensure!(
            output.is_dir() && output.read_dir()?.next().is_none(),
            "--out {} must be an empty directory",
            output.display()
        );
    }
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
    if !native_languages.is_empty() {
        check_release(
            &repo.root,
            &folder,
            &source,
            &package_version,
            &package_name,
            baseline,
            || {
                Ok(snek_ffi::read(&folder, Caller::C)
                    .map_err(|it| anyhow!(it))?
                    .lock())
            },
        )?;
        super::run(Task {
            programs: vec![program.to_owned()],
            lang: native_languages,
            out: Some(bindings.clone()),
            lock: false,
            check: true,
            // The `api.json` of this commit has to be of its MIR. A release that breaks an earlier one is another matter.
            breaking: false,
            targets: Vec::new(),
            baseline: None,
        })
        .with_context(|| format!("generate bindings for {program}"))?;
    }

    let shell = llvm_shell(&repo.root)?;
    if languages.iter().any(|it| matches!(it, Language::Web)) {
        // The folder says what a library of several crates exports of each.
        let crates = if is_several {
            vec![program.to_owned()]
        } else {
            library.api.crates.clone()
        };
        build_web(&repo.root, &crates, &shell, &bindings.join("web"))?;
    }

    let libraries = staged.join("libraries");
    fs::create_dir_all(&libraries)
        .with_context(|| format!("create library staging {}", libraries.display()))?;
    build_native(
        &repo,
        &package_name,
        &languages,
        &targets,
        commit.trim(),
        &shell,
        &libraries,
    )?;
    if languages.iter().any(|it| matches!(it, Language::Kotlin)) {
        build_kotlin(
            &bindings,
            &libraries.join("kotlin"),
            &package_name,
            &repo.root,
        )?;
    }

    let rattle_commit = root_rattle_commit(&repo.root)?;
    let mir = mir_inputs(&repo, &manifest, &library, &languages)?;
    let mut command = Command::new("python3");
    command
        .env_clear()
        .envs(shell)
        .current_dir(&repo.root)
        .arg(repo.root.join("ffi/release/package.py"))
        .arg("--source")
        .arg(source.parent().unwrap_or(&folder))
        .arg("--bindings")
        .arg(&bindings)
        .arg("--libraries")
        .arg(&libraries)
        .arg("--out")
        .arg(&staged)
        .arg("--name")
        .arg(&package_name)
        .arg("--version")
        .arg(&package_version)
        .arg("--commit")
        .arg(commit.trim())
        .arg("--rattle-commit")
        .arg(rattle_commit.trim());
    for (name, path) in mir {
        command
            .arg("--mir")
            .arg(format!("{name}={}", path.display()));
    }
    for language in &languages {
        command.arg("--lang").arg(language_name(*language));
    }
    let result = command.output().context("start ffi release builder")?;
    if !result.status.success() {
        return Err(anyhow!(
            "ffi release builder failed:\n{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    if output.exists() {
        fs::remove_dir_all(&output).with_context(|| output.display().to_string())?;
    }
    fs::rename(&staged, &output).with_context(|| output.display().to_string())?;
    print!("{}", String::from_utf8_lossy(&result.stdout));
    println!(
        "packed {} {} at {}",
        package_name,
        package_version,
        output.display()
    );
    Ok(())
}

/// Refuses what breaks a caller of the last release, unless this version is an incompatible one. That release is the highest
/// `NAME-ffi-vVERSION` tag below this commit, or what `--baseline` says. Without either, there is nothing to break.
fn check_release(
    root: &Path,
    folder: &Path,
    manifest: &Path,
    version: &str,
    name: &str,
    baseline: Option<String>,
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
    let breaks = match shown(root, &commit, &folder.join(snek_ffi::lock::FILE))? {
        Some(old) => {
            let old = Lock::read(&old).map_err(|it| anyhow!(it))?;
            old.breaks(&now()?).map_err(|it| anyhow!(it))?
        }
        // Nothing says what it exported.
        None => vec![format!("{commit} has no {}", snek_ffi::lock::FILE)],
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

fn mir_inputs(
    repo: &Repo,
    manifest: &Manifest,
    library: &snek_ffi::Library,
    languages: &[Language],
) -> Result<Vec<(String, PathBuf)>> {
    let mut result = Vec::new();
    let mut add = |name: &str, folder: PathBuf| -> Result<()> {
        let path = folder.join("mir/rpkg.sha256");
        ensure!(path.is_file(), "{} has no committed MIR", folder.display());
        result.push((name.to_owned(), path));
        Ok(())
    };
    for name in &library.api.crates {
        let folder_name = manifest.folder(name)?;
        let folder = repo.folder(folder_name);
        add(name_of(folder_name), folder)?;
    }
    for language in languages {
        let suffix = match language {
            Language::C | Language::Cpp | Language::Go | Language::Swift => "c",
            Language::Python => "py",
            Language::Kotlin => "kt",
            Language::Node => "node",
            Language::Web => continue,
        };
        let name = format!("{}_{}", library.name, suffix);
        let folder = repo.root.join(&repo.crates_dir).join(&name);
        if folder.is_dir() {
            add(&name, folder)?;
        }
    }
    result.sort_by(|left, right| left.0.cmp(&right.0));
    result.dedup_by(|left, right| left.0 == right.0);
    Ok(result)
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

fn cargo_version(manifest: &Path) -> Result<String> {
    let text = fs::read_to_string(manifest).with_context(|| manifest.display().to_string())?;
    cargo_version_text(&text)
}

fn root_rattle_commit(root: &Path) -> Result<String> {
    let text = fs::read_to_string(root.join("snek.toml"))?;
    let value: toml::Value = toml::from_str(&text).context("parse snek.toml")?;
    value
        .get("rattle")
        .and_then(|it| it.get("commit"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .context("snek.toml has no rattle.commit")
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
    flags: &'static [&'static str],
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
            flags: &[],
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
                flags: &["--python", "abi3"],
                targets: &DESKTOP,
            },
            Kind {
                folder: "python/abi3t",
                suffix: "py",
                flags: &["--python", "abi3t"],
                targets: &DESKTOP,
            },
        ],
        Language::Kotlin => &[Kind {
            folder: "kotlin",
            suffix: "kt",
            flags: &[],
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
            flags: &["--node"],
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

fn has_tool(shell: &[(OsString, OsString)], tool: &str) -> bool {
    let Some((_, path)) = shell.iter().find(|(name, _)| name == "PATH") else {
        return false;
    };
    std::env::split_paths(path).any(|dir| {
        let Ok(file) = dir.join(tool).metadata() else {
            return false;
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if file.permissions().mode() & 0o111 == 0 {
                return false;
            }
        }
        file.is_file()
    })
}

/// What the LLVM shell sets. Each `nix develop` evaluates it again, and the daemon refuses many at once.
fn llvm_shell(root: &Path) -> Result<Vec<(OsString, OsString)>> {
    let shell: Vec<_> = std::env::vars_os().collect();
    if std::env::var_os("MIR2LLVM_CLANG").is_some_and(|it| !it.is_empty())
        && has_tool(&shell, "llc")
    {
        return Ok(shell);
    }
    let output = Command::new("nix")
        .args(["develop", ".#llvm", "--command", "env", "-0"])
        .current_dir(root)
        .output()
        .context("start nix")?;
    ensure!(
        output.status.success(),
        "no LLVM shell: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut all = Vec::new();
    for it in output
        .stdout
        .split(|it| *it == 0)
        .filter(|it| !it.is_empty())
    {
        let (name, value) = std::str::from_utf8(it)?
            .split_once('=')
            .context("a variable without a value")?;
        all.push((name.into(), value.into()));
    }
    Ok(all)
}

/// Builds each library that the languages need once, and writes beside it of which commit and MIR it is, with the hash of each file.
fn build_native(
    repo: &Repo,
    name: &str,
    languages: &[Language],
    only: &[String],
    commit: &str,
    shell: &[(OsString, OsString)],
    libraries: &Path,
) -> Result<()> {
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
    let mut jobs = Vec::new();
    for (kind, targets) in wanted.values() {
        let glue = format!("{name}_{}", kind.suffix);
        let folder = repo.root.join(&repo.crates_dir).join(&glue);
        ensure!(
            folder.join("mir/rpkg.sha256").is_file(),
            "{} has no committed MIR: run `snek ffi` for that language, and `snek prove --write {glue}`",
            folder.display()
        );
        jobs.extend(targets.iter().map(|it| (*kind, glue.clone(), *it)));
    }
    let next = AtomicUsize::new(0);
    let failed = Mutex::new(Vec::new());
    let workers = crate::jobs::bounded(jobs.len())?.min(jobs.len().max(1));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some((kind, glue, target)) =
                    jobs.get(next.fetch_add(1, Ordering::Relaxed))
                {
                    if let Err(error) = build_one(repo, name, kind, glue, target, shell, libraries)
                        && let Ok(mut failed) = failed.lock()
                    {
                        failed.push(format!("{glue} for {target}: {error:#}"));
                    }
                }
            });
        }
    });
    let failed = failed
        .into_inner()
        .map_err(|_| anyhow!("a build panicked"))?;
    ensure!(failed.is_empty(), "{}", failed.join("\n"));
    for (kind, _) in wanted.values() {
        let glue = format!("{name}_{}", kind.suffix);
        let folder = libraries.join(kind.folder);
        let mut files = BTreeMap::new();
        for target in fs::read_dir(&folder)? {
            let target = target?;
            for file in fs::read_dir(target.path())? {
                let file = file?;
                if file.file_type()?.is_file() {
                    let name = format!(
                        "{}/{}",
                        target.file_name().to_string_lossy(),
                        file.file_name().to_string_lossy()
                    );
                    files.insert(name, sha256(&file.path())?);
                }
            }
        }
        let mir = repo
            .root
            .join(&repo.crates_dir)
            .join(&glue)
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

fn build_one(
    repo: &Repo,
    name: &str,
    kind: &Kind,
    glue: &str,
    target: &str,
    shell: &[(OsString, OsString)],
    libraries: &Path,
) -> Result<()> {
    let mut command = Command::new(std::env::current_exe().context("find snek executable")?);
    command
        .env_clear()
        .envs(shell.iter().cloned())
        .args(["c", glue, "--target", target])
        .args(kind.flags)
        .arg("--out")
        .arg(libraries.join(kind.folder))
        .current_dir(&repo.root);
    if kind.suffix == "node" {
        command.args(["--name", name]);
    }
    let result = command.output().context("start snek c")?;
    ensure!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

/// It takes LLVM of the shell, and Binaryen of the same Nixpkgs.
fn build_web(
    root: &Path,
    crates: &[String],
    shell: &[(OsString, OsString)],
    out: &Path,
) -> Result<()> {
    let executable = std::env::current_exe().context("find snek executable")?;
    let mut command = if has_tool(shell, "wasm-opt") {
        Command::new(executable)
    } else {
        let mut nix = Command::new("nix");
        nix.args([
            "shell",
            "--inputs-from",
            ".",
            "nixpkgs#binaryen",
            "--command",
        ])
        .arg(executable);
        nix
    };
    command
        .env_clear()
        .envs(shell.iter().map(|(name, value)| (name, value)))
        .arg("js")
        .args(crates)
        .arg("--out")
        .arg(out)
        .current_dir(root);
    let result = command.output().context("build web binding")?;
    if !result.status.success() {
        bail!(
            "web binding failed:\n{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    Ok(())
}

fn build_kotlin(bindings: &Path, libraries: &Path, name: &str, root: &Path) -> Result<()> {
    fs::create_dir_all(libraries)?;
    let classes = libraries.join("classes.jar");
    let script = r#"
set -eu
fast="$3.fastnative.jar"
kotlinc "$1" -d "$fast"
# The module names a file in META-INF, of which an Android app with two libraries can't have two.
kotlinc -module-name "$4" -classpath "$fast:$COROUTINES" "$2"/*.kt -d "$3"
rm -f "$fast"
# What the JAR's POM asks for, from the names that Maven has these jars by.
cd "$(dirname "$3")"
jar xf "$KOTLIN_STDLIB" META-INF/MANIFEST.MF
jar xf "$COROUTINES" META-INF/kotlinx_coroutines_core.version
{
	tr -d '\r' <META-INF/MANIFEST.MF | sed -n 's/^Implementation-Version: //p'
	cat META-INF/kotlinx_coroutines_core.version
} >versions
rm -r META-INF
"#;
    let result = Command::new("nix")
        .args([
            "develop",
            ".#kotlin",
            "--command",
            "bash",
            "-eu",
            "-c",
            script,
            "snek-kotlin",
        ])
        .arg(bindings.join("compileOnly/FastNative.kt"))
        .arg(bindings.join("kotlin"))
        .arg(&classes)
        .arg(name)
        .current_dir(root)
        .output()
        .context("compile Kotlin bindings")?;
    if !result.status.success() {
        bail!(
            "Kotlin compiler failed:\n{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    Ok(())
}
