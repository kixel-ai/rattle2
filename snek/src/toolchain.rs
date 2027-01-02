//! Fetches and verifies the pinned source and standard library bundle.

use crate::chains::in_threads;
use crate::http;
use crate::repo::{Pins, looked, output};
use crate::seen::{Reading, Seen, Stamp};
use crate::store::{Store, hash, thaw};
use anyhow::{Context, Result, ensure};
use snek::Digest;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::SystemTime;

#[cfg(test)]
mod test;

/// Our fork, which has the source of every commit that we pin.
const SOURCE: &str = "https://github.com/kixel-ai/rattle";

/// The bytes of a file that one thread hashes, as `rattle/snek_runner/src/library.rt` has it too.
const PIECE: u64 = 16 << 20;

/// Shares the run's pin list without sharing a namespace with any step key.
pub fn commit_key(commit: &str) -> Digest {
    Digest::of_parts([b"rattle-commit\0".as_slice(), commit.as_bytes()])
}

/// Whether the pinned Rattle is here.
pub fn is_here(pins: &Pins) -> bool {
    pins.checkout.exists() && pins.stdlib.exists()
}

/// Whether a pinned tools bundle can supply hosted LLVM tools without `PATH`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(not(feature = "llvm"), allow(dead_code))]
pub enum ToolsSupply {
    /// No pinned bundle is usable (unpinned, or offline and uncached): require LLVM on `PATH`.
    #[default]
    PathOnly,
    /// A pinned bundle is already unpacked in the local cache.
    Cached,
    /// A pinned bundle can be downloaded via `curl`.
    Downloadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RunnerHost {
    NativeX64,
    HostedLinuxArm64,
    HostedMacArm64,
}

impl RunnerHost {
    const fn current() -> Self {
        if crate::is_native() {
            Self::NativeX64
        } else if cfg!(target_os = "macos") {
            Self::HostedMacArm64
        } else {
            Self::HostedLinuxArm64
        }
    }
}

/// Refuses before any download if this host lacks a program that setup is going to start, and says how to get each. `is_proving`
/// is whether the runner is still to be proven and linked.
pub fn check_programs(
    pins: &Pins,
    is_proving: bool,
    path: &OsStr,
    supply: ToolsSupply,
) -> Result<()> {
    #[cfg(feature = "llvm")]
    let plain_clang = std::env::var_os(mir2llvm::tools::PLAIN_CLANG);
    #[cfg(not(feature = "llvm"))]
    let plain_clang: Option<std::ffi::OsString> = None;
    let sdkroot = std::env::var_os("SDKROOT");
    check_programs_for(
        pins,
        is_proving,
        path,
        RunnerHost::current(),
        supply,
        plain_clang.as_deref(),
        sdkroot.as_deref(),
    )
}

fn check_programs_for(
    pins: &Pins,
    is_proving: bool,
    path: &OsStr,
    host: RunnerHost,
    supply: ToolsSupply,
    plain_clang: Option<&OsStr>,
    sdkroot: Option<&OsStr>,
) -> Result<()> {
    let is_native = host == RunnerHost::NativeX64;
    let runner = crate::runner::label(is_native);
    let mut missing = Vec::new();
    let llvm_missing = if !is_native && is_proving {
        missing_hosted_llvm(path, plain_clang, runner)
    } else {
        Vec::new()
    };
    let needs_bundle_download =
        !is_native && is_proving && supply == ToolsSupply::Downloadable && !llvm_missing.is_empty();

    if (!pins.stdlib.exists() || needs_bundle_download) && !is_on(path, "curl") {
        let what = if !pins.stdlib.exists() {
            "downloads the pinned standard library"
        } else {
            "downloads the pinned LLVM tools bundle"
        };
        missing.push(format!("`curl`, which {what}: install `curl`"));
    }
    if (!pins.checkout.exists() || is_proving) && !is_on(path, "git") {
        missing.push(
            "`git`, which gets Rattle's source and lists a repository's files: install `git`"
                .to_owned(),
        );
    }
    if is_proving {
        match host {
            RunnerHost::NativeX64 => {
                if !is_on(path, "cc") {
                    missing.push(format!(
                        "`cc`, which is the C compiler that links the {runner}: install `gcc` or `clang`, such as with `build-essential`, or run `snek toolchain --unsafe-rust-runner`"
                    ));
                }
            }
            RunnerHost::HostedLinuxArm64 | RunnerHost::HostedMacArm64 => {
                if supply == ToolsSupply::PathOnly {
                    missing.extend(llvm_missing);
                }
                if host == RunnerHost::HostedMacArm64 && !has_macos_sdk(path, sdkroot) {
                    missing.push(format!(
                        "macOS SDK (`xcrun --show-sdk-path`), which links the {runner}: run `xcode-select --install`, or run `snek toolchain --unsafe-rust-runner`"
                    ));
                }
            }
        }
    }
    ensure!(
        missing.is_empty(),
        "`snek toolchain` needs programs that aren't on PATH:\n  {}",
        missing.join("\n  ")
    );
    Ok(())
}

/// LLVM tools on `PATH` (and optional `MIR2LLVM_CLANG`) required by `hosted_llvm` for non-LTO runner builds.
fn missing_hosted_llvm(path: &OsStr, plain_clang: Option<&OsStr>, runner: &str) -> Vec<String> {
    #[cfg(feature = "llvm")]
    let tools_list: &[&str] = &crate::hosted_llvm::RUNNER_TOOLS;
    #[cfg(not(feature = "llvm"))]
    let tools_list: &[&str] = &["clang", "opt", "llvm-link", "llc"];

    #[cfg(feature = "llvm")]
    let llvm_major = mir2llvm::tools::LLVM;
    #[cfg(not(feature = "llvm"))]
    let llvm_major: u32 = 23;

    let mut missing = Vec::new();
    for &name in tools_list {
        match check_llvm_tool(path, name, None) {
            Ok(()) => {}
            Err(reason) => missing.push(format!(
                "`{name}`, which builds the {runner} ({reason}): install LLVM {llvm_major} (e.g. via `nix develop`), or run `snek toolchain --unsafe-rust-runner`"
            )),
        }
    }
    if let Some(explicit) = plain_clang.filter(|it| !it.is_empty())
        && let Err(reason) = check_llvm_tool(path, "clang", Some(explicit))
    {
        missing.push(format!(
            "`MIR2LLVM_CLANG` (`{}`), which builds the {runner} ({reason}): point it at LLVM {llvm_major} `clang` or unset it, or run `snek toolchain --unsafe-rust-runner`",
            explicit.to_string_lossy()
        ));
    }
    missing
}

fn check_llvm_tool(
    path: &OsStr,
    name: &str,
    explicit: Option<&OsStr>,
) -> std::result::Result<(), String> {
    let program = match explicit {
        Some(value) => {
            let candidate = Path::new(value);
            if candidate.components().count() > 1 {
                is_program(candidate).then(|| candidate.to_owned())
            } else {
                find_on(path, &value.to_string_lossy())
            }
        }
        None => find_on(path, name),
    };
    let Some(program) = program else {
        return Err("missing".to_owned());
    };
    #[cfg(feature = "llvm")]
    {
        let output = Command::new(&program)
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .map_err(|it| format!("doesn't start: {it}"))?;
        if !output.status.success() {
            return Err(format!("`--version` failed with {}", output.status));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        if !mir2llvm::tools::is_supported(name, &text) {
            let line = text
                .lines()
                .find(|it| it.contains("version") || it.contains("LLD"))
                .unwrap_or(text.trim())
                .trim();
            return Err(if line.is_empty() {
                "unsupported version".to_owned()
            } else {
                format!("unsupported version: {line}")
            });
        }
    }
    #[cfg(not(feature = "llvm"))]
    let _ = program;
    Ok(())
}

/// Whether a macOS SDK is available via `SDKROOT` or `xcrun --show-sdk-path` on `path`.
/// If `SDKROOT` is set and non-empty, fail closed on it (matching `clang` and `mir2llvm::tools`)
/// instead of falling through to `xcrun`.
pub(crate) fn has_macos_sdk(path: &OsStr, sdkroot: Option<&OsStr>) -> bool {
    if let Some(sdk) = sdkroot.filter(|it| !it.is_empty()) {
        return Path::new(sdk).is_dir();
    }
    let Some(xcrun) = find_on(path, "xcrun") else {
        return false;
    };
    let Ok(output) = Command::new(xcrun)
        .arg("--show-sdk-path")
        .stdin(Stdio::null())
        .output()
    else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let sdk = String::from_utf8_lossy(&output.stdout);
    let sdk = sdk.trim();
    !sdk.is_empty() && Path::new(sdk).is_dir()
}

/// Whether a folder of this `PATH` has a program of this name.
fn is_on(path: &OsStr, name: &str) -> bool {
    find_on(path, name).is_some()
}

fn find_on(path: &OsStr, name: &str) -> Option<PathBuf> {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(path)
        .map(|it| it.join(&name))
        .find(|it| is_program(it))
}

fn is_program(path: &Path) -> bool {
    let Ok(found) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        found.is_file() && found.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    found.is_file()
}

/// Gets the pinned Rattle, unless it is here: its source, and our bundle of this host's compiler and its proven standard library.
/// Each has to have its pinned hash. What is in place never changes, and others may use it.
pub fn fetch(pins: &Pins, store: &Store) -> Result<()> {
    store.toolchain(&pins.commit)?;
    let cache = pins.checkout.parent().context("it is in the cache")?;
    fs::create_dir_all(cache)?;
    let lock = crate::store::open_lock(cache.join(".fetch.lock"))?;
    lock.lock()?;
    if is_here(pins) {
        return check(pins, &pins.stdlib);
    }
    let work = tempfile::Builder::new().prefix("work.").tempdir_in(cache)?;
    if !pins.stdlib.exists() {
        eprintln!("getting Rattle's compiler and standard library, of 450 MB");
        let bundle = download(pins, work.path())?;
        unpack(&bundle, pins, work.path())?;
        let staged = work.path().join("stdlib");
        check(pins, &staged)?;
        settle(&staged, &pins.stdlib)?;
    }
    check(pins, &pins.stdlib)?;
    if !pins.checkout.exists() {
        eprintln!("getting Rattle's source");
        let new = work.path().join("new");
        source(&pins.commit, &new)?;
        let build = new.join("rattle/build");
        fs::create_dir(&build)?;
        let compiler = build.join("rattle");
        // It keeps its mode, which lets it run.
        fs::copy(pins.stdlib.join("rattle"), &compiler)?;
        settle(&new, &pins.checkout)?;
    }
    Ok(())
}

/// That the compiler in the bundle is the pinned one, also in a bundle that was here for another pin.
fn check(pins: &Pins, folder: &Path) -> Result<()> {
    let found = hash(&File::open(folder.join("rattle"))?)?;
    ensure!(
        found == pins.compiler,
        "the compiler in {} has the hash {found}, and not the pinned {}",
        folder.display(),
        pins.compiler
    );
    verify_files(pins, folder, None)
}

/// When a run reads the bytes of the unpacked library, and doesn't go by its files' stamps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Check {
    /// Never, as it runs nothing.
    Never,
    /// Before the first step that others may reuse.
    BeforeReuse,
    /// Before anything else, as it publishes, or takes nothing from an earlier run.
    First,
}

/// The unpacked library of a run, which reads all of it once at most.
pub(crate) struct Library {
    pub(crate) pins: Pins,
    whole: OnceLock<()>,
}

impl Library {
    pub(crate) fn new(pins: Pins) -> Self {
        Library {
            pins,
            whole: OnceLock::new(),
        }
    }

    /// Refuses a changed library by the stamps of its files, and reads only those that have another one than they had.
    pub(crate) fn look(&self, seen: &Seen) -> Result<()> {
        let pins = &self.pins;
        verify_files(pins, &pins.stdlib, Some(seen))?;
        ensure!(
            looked(&pins.stdlib.join("rattle"), seen)? == pins.compiler,
            "the compiler in {} isn't the pinned one",
            pins.stdlib.display()
        );
        Ok(())
    }

    /// Reads every byte, unless this run did. A stamp can't show that a disk lost a bit, and what a step makes of that would stay in
    /// the cache for a proof.
    pub(crate) fn confirm(&self) -> Result<()> {
        if self.whole.get().is_none() {
            check(&self.pins, &self.pins.stdlib)?;
            self.whole.get_or_init(|| ());
        }
        Ok(())
    }
}

/// That this is the unpacked bundle, each file of it. With what this host has seen, one whose stamp is the same counts as read.
pub(crate) fn verify_files(pins: &Pins, folder: &Path, seen: Option<&Seen>) -> Result<()> {
    let found = contents(folder, seen)?;
    let pinned = pinned(pins).with_context(|| format!("{} has {found}", folder.display()))?;
    ensure!(
        found == pinned,
        "{} differs from the pinned library: its files have the hash {found}, and not {pinned}. Delete it, and run `snek toolchain`",
        folder.display()
    );
    Ok(())
}

pub(crate) fn pinned(pins: &Pins) -> Result<Digest> {
    pins.manifest.with_context(|| {
        format!(
            "snek.toml has no `manifest` beside the `stdlib` {} in `[rattle.hosts]`, which is the hash of its files",
            pins.stdlib_hash
        )
    })
}

/// The hash of the path and the bytes of each file below this folder, in the order of their paths. It refuses a link, as what that
/// names can change. The native runner computes the same.
fn contents(root: &Path, seen: Option<&Seen>) -> Result<Digest> {
    let mut paths = BTreeSet::new();
    walk(root, "", &mut paths)?;
    let next = Mutex::new(paths.iter());
    let found = Mutex::new(BTreeMap::new());
    in_threads(usize::MAX, || {
        loop {
            let next = next.lock().unwrap_or_else(PoisonError::into_inner).next();
            let Some(path) = next else { return Ok(()) };
            let digest = file(&root.join(path), seen)?;
            let mut found = found.lock().unwrap_or_else(PoisonError::into_inner);
            found.insert(path.as_str(), digest);
        }
    })?;
    let found = found.into_inner().unwrap_or_else(PoisonError::into_inner);
    let parts = found
        .iter()
        .flat_map(|(path, digest)| [path.as_bytes(), digest.as_bytes()]);
    Ok(Digest::of_parts(parts))
}

fn walk(root: &Path, inside: &str, to: &mut BTreeSet<String>) -> Result<()> {
    let folder = root.join(inside);
    ensure!(
        folder.symlink_metadata()?.is_dir(),
        "{} isn't a folder",
        folder.display()
    );
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_str().context("a name in it isn't UTF-8")?;
        let path = if inside.is_empty() {
            name.to_owned()
        } else {
            format!("{inside}/{name}")
        };
        if entry.file_type()?.is_dir() {
            walk(root, &path, to)?;
        } else {
            ensure!(
                entry.file_type()?.is_file(),
                "{} isn't a regular file",
                entry.path().display()
            );
            to.insert(path);
        }
    }
    Ok(())
}

/// The hash of the hashes of a file's pieces, each of which has `PIECE` bytes but the last.
fn file(path: &Path, seen: Option<&Seen>) -> Result<Digest> {
    // Not the name that `looked` has for it, as that is of the plain hash.
    let name = Digest::of_parts([b"pieces".as_slice(), path.as_os_str().as_encoded_bytes()]);
    if let Some(it) = seen.and_then(|it| it.get(name, Stamp::of(&fs::metadata(path).ok()?))) {
        return Ok(it);
    }
    let file = File::open(path)?;
    let reading = Reading::start(&file, SystemTime::now())?;
    let mut pieces = Vec::new();
    loop {
        let mut piece = Vec::new();
        (&file).take(PIECE).read_to_end(&mut piece)?;
        if piece.is_empty() && !pieces.is_empty() {
            break;
        }
        pieces.extend_from_slice(Digest::of(&piece).as_bytes());
        if (piece.len() as u64) < PIECE {
            break;
        }
    }
    let digest = Digest::of(&pieces);
    if let Some(seen) = seen {
        seen.note(name, reading.end(&file)?, digest);
    }
    Ok(digest)
}

/// Puts a finished folder in its place, or finds that another run did.
pub fn settle(from: &Path, to: &Path) -> Result<()> {
    if let Err(error) = freeze(from) {
        // A partial traversal may have already frozen entire subtrees.
        thaw(from)?;
        return Err(error);
    }
    match fs::rename(from, to) {
        Ok(()) => freeze_root(to),
        it => {
            // Whoever made it can only delete it like this.
            thaw(from)?;
            if to.exists() {
                return Ok(());
            }
            it.with_context(|| format!("can't put {} in place", to.display()))
        }
    }
}

fn freeze(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let path = entry.path();
                freeze(&path)?;
                fs::set_permissions(path, fs::Permissions::from_mode(0o555))?;
            } else if entry.file_type()?.is_file() {
                let mode = entry.metadata()?.permissions().mode();
                fs::set_permissions(
                    entry.path(),
                    fs::Permissions::from_mode(if mode & 0o111 != 0 { 0o555 } else { 0o444 }),
                )?;
            }
        }
    }
    Ok(())
}

fn freeze_root(path: &Path) -> Result<()> {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o555))?;
    Ok(())
}

fn key(pins: &Pins) -> String {
    format!("stdlib-{}.tar.zst", pins.stdlib_hash)
}

fn download(pins: &Pins, work: &Path) -> Result<PathBuf> {
    let base = pins
        .stdlib_url
        .as_deref()
        .context("no mir-url or rattle.url in snek.toml says where the pinned Rattle is")?;
    let url = format!("{}/{}", base.trim_end_matches('/'), key(pins));
    let path = work.join("stdlib.tar.zst");
    http::get(&url, &path)?;
    Ok(path)
}

fn verify(bundle: &Path, pins: &Pins) -> Result<()> {
    let found = hash(&File::open(bundle)?)?.to_string();
    ensure!(
        found == pins.stdlib_hash,
        "the bundle has the hash {found}, and not the pinned {}",
        pins.stdlib_hash
    );
    Ok(())
}

fn unpack(bundle: &Path, pins: &Pins, work: &Path) -> Result<()> {
    verify(bundle, pins)?;
    tar::Archive::new(zstd::Decoder::new(File::open(bundle)?)?).unpack(work)?;
    Ok(())
}

/// Git, for the repository in the folder that it is told. A hook that runs `snek` has variables that name the user's own.
pub fn git() -> Command {
    let mut git = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            git.env_remove(name);
        }
    }
    git
}

/// The files of this commit of Rattle's, without Git's own.
fn source(commit: &str, to: &Path) -> Result<()> {
    let git = |words: &[&str]| {
        output(
            self::git()
                .args(["-c", "core.hooksPath=/dev/null", "-C"])
                .arg(to)
                .args(words),
        )
    };
    fs::create_dir(to)?;
    git(&["init", "-q", "--template="])?;
    fs::create_dir_all(to.join(".git/info"))?;
    fs::write(
        to.join(".git/info/attributes"),
        "* -text -ident -filter -working-tree-encoding\n",
    )?;
    git(&["fetch", "-q", "--depth", "1", SOURCE, commit])?;
    git(&["checkout", "-q", "--detach", "FETCH_HEAD"])?;
    let head = git(&["rev-parse", "HEAD"])?;
    ensure!(
        head.trim() == commit,
        "Git gave {} instead of {commit}",
        head.trim()
    );
    Ok(fs::remove_dir_all(to.join(".git"))?)
}
