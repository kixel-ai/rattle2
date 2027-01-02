//! Rust proves the runner from the sources in this executable, once per set of inputs. Even in another repository the bootstrap
//! never executes one of its scripts or uses one of its crates.

use super::*;
use crate::repo::{Pins, output};
use crate::{caches, hash, toolchain};
use sha2::digest::common::hazmat::SerializableState;
use sha2::{Digest as _, Sha256};
use std::ffi::OsStr;
use std::fs;
use std::time::SystemTime;

#[cfg(test)]
mod test;

/// The runner uses the same number of readers for the compiler as for the crates.
const READERS: usize = 8;

/// Verification-tier label for the installed runner binary on this host.
/// x86-64 Linux uses Rattle's verified `x86-model` backend; ARM64 hosts use the tested `mir2llvm` hosted backend.
pub(crate) const fn label(is_native: bool) -> &'static str {
    if is_native {
        "native (verified) runner"
    } else {
        "hosted (unproved) runner"
    }
}

fn base_key_for(pins: &Pins, sandbox: Digest, is_native: bool) -> Digest {
    let backend = if is_native {
        ""
    } else {
        env!("SNEK_HOSTED_DIGEST")
    };
    Digest::of_parts([
        backend.as_bytes(),
        bundle::bootstrap_key().as_bytes(),
        sandbox.as_bytes(),
        pins.compiler.as_bytes(),
        pins.commit.as_bytes(),
        pins.stdlib_hash.as_bytes(),
    ])
}

fn key_for(pins: &Pins, sandbox: Digest, tool_versions: Digest, is_native: bool) -> Digest {
    // A change to the hosted compiler or host build tools must rebuild the installed runner.
    let backend = if is_native {
        ""
    } else {
        env!("SNEK_HOSTED_DIGEST")
    };
    Digest::of_parts([
        backend.as_bytes(),
        tool_versions.as_bytes(),
        bundle::bootstrap_key().as_bytes(),
        sandbox.as_bytes(),
        pins.compiler.as_bytes(),
        pins.commit.as_bytes(),
        pins.stdlib_hash.as_bytes(),
    ])
}

fn key(pins: &Pins, sandbox: &Sandbox, tool_versions: Digest) -> Digest {
    key_for(pins, sandbox.digest(), tool_versions, crate::is_native())
}

fn cc_version(program: &OsStr) -> Result<Digest> {
    let output = Command::new(program)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("failed to run `{}` --version", program.to_string_lossy()))?;
    ensure!(
        output.status.success(),
        "`{}` --version failed: {}",
        program.to_string_lossy(),
        output.status
    );
    Ok(Digest::of_parts([
        b"cc".as_slice(),
        output.stdout.as_slice(),
        output.stderr.as_slice(),
    ]))
}

/// Probes host build tools currently on `PATH` without downloading `ToolsBundle`.
/// Returns `None` when the host lacks those tools (such as post-setup no-LLVM proofs on ARM64).
fn live_tool_versions(
    #[cfg(feature = "llvm")] hosted: Option<&crate::hosted_llvm::Builder>,
) -> Option<Digest> {
    if crate::is_native() {
        return cc_version(OsStr::new("cc")).ok();
    }
    #[cfg(feature = "llvm")]
    {
        hosted?.path_versions(mir2llvm::Lto::None)
    }
    #[cfg(not(feature = "llvm"))]
    {
        None
    }
}

fn live_host_tool_versions(root: &snek::manifest::Root) -> Option<Digest> {
    if crate::is_native() {
        let _ = root;
        return cc_version(OsStr::new("cc")).ok();
    }
    #[cfg(feature = "llvm")]
    {
        let caches = caches().ok()?;
        let tools = crate::tools_bundle::ToolsBundle::of(Some(root), caches.join("snek"));
        let builder =
            crate::hosted_llvm::Builder::new(caches.join("snek").join("hosted"), tools).ok()?;
        builder.path_versions(mir2llvm::Lto::None)
    }
    #[cfg(not(feature = "llvm"))]
    {
        let _ = root;
        None
    }
}

fn pinned_bundle_digest(
    #[cfg(feature = "llvm")] hosted: Option<&crate::hosted_llvm::Builder>,
) -> Option<Digest> {
    if crate::is_native() {
        return None;
    }
    #[cfg(feature = "llvm")]
    {
        hosted?.pinned_bundle_digest()
    }
    #[cfg(not(feature = "llvm"))]
    {
        None
    }
}

fn host_pinned_bundle_digest(root: &snek::manifest::Root) -> Option<Digest> {
    if crate::is_native() {
        let _ = root;
        return None;
    }
    #[cfg(feature = "llvm")]
    {
        let caches = caches().ok()?;
        crate::tools_bundle::ToolsBundle::of(Some(root), caches.join("snek")).pinned_digest()
    }
    #[cfg(not(feature = "llvm"))]
    {
        let _ = root;
        None
    }
}

/// Resolves the host tool versions digest for `install()`, returning `(versions, selected_bundle)`.
/// `selected_bundle` is `Some(pin)` when `ToolsBundle` supplied the tools, and `None` for `PATH`/`cc`.
fn host_tool_versions(root: &snek::manifest::Root) -> Result<(Digest, Option<Digest>)> {
    if crate::is_native() {
        let _ = root;
        return Ok((cc_version(OsStr::new("cc"))?, None));
    }
    #[cfg(feature = "llvm")]
    {
        let caches = caches()?;
        let tools = crate::tools_bundle::ToolsBundle::of(Some(root), caches.join("snek"));
        let builder = crate::hosted_llvm::Builder::new(caches.join("snek").join("hosted"), tools)?;
        let versions = builder.versions(mir2llvm::Lto::None)?;
        Ok((versions, builder.selected_bundle_digest()))
    }
    #[cfg(not(feature = "llvm"))]
    {
        let _ = root;
        bail!("hosted runner requires the `llvm` feature")
    }
}

/// Where the last-installed runner for a base key got its host build tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Recorded {
    /// Built with host tools on `PATH` (or `cc` on x86-64). Reusable without live tools on `PATH`.
    Path(Digest),
    /// Built with a pinned `ToolsBundle`. Reusable without live `PATH` tools only while the
    /// active `[tools.hosts]` pin still matches `pin`.
    Bundle { pin: Digest, key: Digest },
}

impl Recorded {
    fn parse(text: &str) -> Option<Self> {
        let parts: Vec<_> = text.split_whitespace().collect();
        match parts.as_slice() {
            ["path", key] => Some(Self::Path(key.parse().ok()?)),
            ["bundle", pin, key] => Some(Self::Bundle {
                pin: pin.parse().ok()?,
                key: key.parse().ok()?,
            }),
            _ => None,
        }
    }

    fn format(self) -> String {
        match self {
            Self::Path(key) => format!("path {key}\n"),
            Self::Bundle { pin, key } => format!("bundle {pin} {key}\n"),
        }
    }
}

fn installed_pointer(runners_dir: &Path, base: Digest) -> PathBuf {
    runners_dir.join(format!("{base}.installed"))
}

fn read_recorded(runners_dir: &Path, base: Digest) -> Option<Recorded> {
    let text = fs::read_to_string(installed_pointer(runners_dir, base)).ok()?;
    Recorded::parse(&text)
}

fn record_installed(runners_dir: &Path, base: Digest, recorded: Recorded) -> Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(runners_dir)?;
    temp.write_all(recorded.format().as_bytes())?;
    temp.persist(installed_pointer(runners_dir, base))
        .map_err(|it| it.error)?;
    Ok(())
}

/// Resolves the runner key for lookup:
/// - When live host build tools are on `PATH`, always require their exact key so an upgrade invalidates the cache.
/// - When `PATH` lacks build tools (e.g. post-setup no-LLVM proofs), fall back to the recorded installed key for this
///   base, requiring any `ToolsBundle`-built entry to match the current `[tools.hosts]` pin.
fn resolve_key(
    runners_dir: &Path,
    pins: &Pins,
    sandbox: Digest,
    live_versions: Option<Digest>,
    current_bundle_pin: Option<Digest>,
    is_native: bool,
) -> Option<Digest> {
    if let Some(versions) = live_versions {
        return Some(key_for(pins, sandbox, versions, is_native));
    }
    match read_recorded(runners_dir, base_key_for(pins, sandbox, is_native))? {
        Recorded::Path(key) => Some(key),
        Recorded::Bundle { pin, key } if current_bundle_pin == Some(pin) => Some(key),
        Recorded::Bundle { .. } => None,
    }
}

/// On macOS, when `ToolsBundle` is forwarded to a child `snek` process, the child sees the
/// bundled `clang` on `PATH` and does not enter `use_bundle()`, so `mir2llvm::tools::clang`
/// would skip `xcrun --show-sdk-path`. Resolve `SDKROOT` once through `mir2llvm::tools::clang`
/// and pass it explicitly when the caller did not already set one.
#[cfg(feature = "llvm")]
fn forwarded_macos_sdk(selected_bundle: Option<Digest>) -> Result<Option<std::ffi::OsString>> {
    if !cfg!(target_os = "macos")
        || selected_bundle.is_none()
        || std::env::var_os("SDKROOT").is_some_and(|it| !it.is_empty())
    {
        return Ok(None);
    }
    let clang =
        mir2llvm::tools::clang(mir2llvm::NativeTarget::MacArm64).map_err(anyhow::Error::msg)?;
    Ok(clang
        .get_envs()
        .find_map(|(k, v)| (k == OsStr::new("SDKROOT")).then(|| v.map(OsStr::to_os_string)))
        .flatten())
}

/// Setup installs the replacement printing tools beside the ARM64 runner.
/// The bytes checked here are the ones that enter the proof plan.
pub(super) struct Installed {
    pub digest: Digest,
    pub hints: Vec<u8>,
    pub printers: BTreeMap<&'static str, Vec<u8>>,
}

impl Installed {
    fn read(dir: &Path, digest: Digest, hints: Vec<u8>) -> Result<Self> {
        let mut printers = BTreeMap::new();
        for name in bundle::PRINTING {
            let path = dir.join(name);
            if path.try_exists()? {
                printers.insert(name, fs::read(path)?);
            }
        }
        Ok(Self {
            digest,
            hints,
            printers,
        })
    }

    fn seal(&self) -> Digest {
        let parts = [self.digest.as_bytes(), self.hints.as_slice()];
        Digest::of_parts(
            parts.into_iter().chain(
                self.printers
                    .iter()
                    .flat_map(|(name, bytes)| [name.as_bytes(), bytes.as_slice()]),
            ),
        )
    }
}

/// A manually named runner needs no cache. Without hints it checks the same hash in one thread.
pub(super) fn find(
    store: &Store,
    pins: &Pins,
    sandbox: &Sandbox,
    to: &Path,
    selection: &crate::Selection,
    publish: bool,
    #[cfg(feature = "llvm")] hosted: Option<&crate::hosted_llvm::Builder>,
) -> Result<Option<Installed>> {
    if selection.unsafe_rust_runner {
        return Ok(None);
    }
    match &selection.runner {
        Some(path) => {
            ensure!(
                path.is_file(),
                "--runner names {}, which isn't there",
                path.display()
            );
            fs::copy(path, to)?;
            crate::repo::ensure_host_arch("--runner", to)
                .with_context(|| format!("build {} for this host", path.display()))?;
            let digest = hash(to)?;
            if publish {
                let live = live_tool_versions(
                    #[cfg(feature = "llvm")]
                    hosted,
                );
                let current_pin = pinned_bundle_digest(
                    #[cfg(feature = "llvm")]
                    hosted,
                );
                let runners_dir = store.cache_root().join("runners");
                let resolved = resolve_key(
                    &runners_dir,
                    pins,
                    sandbox.digest(),
                    live,
                    current_pin,
                    crate::is_native(),
                )
                .context("--runner needs a pinned runner for --write or --upload")?;
                let dir = store.runner(resolved)?;
                let pinned = loaded(&dir, None)
                    .context("--runner needs a pinned runner for --write or --upload")?;
                ensure!(
                    digest == pinned.digest,
                    "--runner differs from the pinned runner, refusing --write and --upload"
                );
                return Ok(Some(pinned));
            }
            Ok(Some(Installed {
                digest,
                hints: Vec::new(),
                printers: BTreeMap::new(),
            }))
        }
        None => {
            let live = live_tool_versions(
                #[cfg(feature = "llvm")]
                hosted,
            );
            let current_pin = pinned_bundle_digest(
                #[cfg(feature = "llvm")]
                hosted,
            );
            let runners_dir = store.cache_root().join("runners");
            let Some(resolved) = resolve_key(
                &runners_dir,
                pins,
                sandbox.digest(),
                live,
                current_pin,
                crate::is_native(),
            ) else {
                bail!(
                    "missing or damaged {} in {}. Run `snek toolchain` to build it, or pass --unsafe-rust-runner",
                    label(crate::is_native()),
                    runners_dir.display()
                );
            };
            let dir = store.runner(resolved)?;
            loaded(&dir, Some(to)).map(Some).with_context(|| {
                format!(
                    "missing or damaged {} at {}. Run `snek toolchain` to build it, or pass --unsafe-rust-runner",
                    label(crate::is_native()),
                    dir.display()
                )
            })
        }
    }
}

fn loaded(dir: &Path, to: Option<&Path>) -> Result<Installed> {
    fs::create_dir_all(dir.parent().context("a runner lives in the cache")?)?;
    let lock = crate::store::open_lock(dir.with_extension("lock"))?;
    lock.lock_shared()?;
    loaded_locked(dir, to)
}

fn loaded_locked(dir: &Path, to: Option<&Path>) -> Result<Installed> {
    let program = dir.join("snek_runner");
    // Verify the copy that will actually run. A concurrent setup may replace the one in the cache.
    if let Some(to) = to {
        fs::copy(&program, to)?;
    }
    let checked = to.unwrap_or(&program);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            checked.metadata()?.permissions().mode() & 0o100 != 0,
            "the runner isn't executable"
        );
    }
    let digest = hash(checked)?;
    let hints = fs::read(dir.join("states"))?;
    ensure!(
        hints.len() == (READERS - 1) * 32,
        "wrong number of saved states"
    );
    let installed = Installed::read(dir, digest, hints)?;
    ensure!(
        fs::read(dir.join("sha256"))? == installed.seal().as_bytes(),
        "the runner or its states changed, or a printing helper changed"
    );
    // A successful setup check or a run keeps the installed toolchain current.
    let _ = File::open(dir).and_then(|it| it.set_modified(SystemTime::now()));
    Ok(installed)
}

/// These are hints, never authority for a proof. The runner hashes every block and checks the entire chain, including the pin.
fn states(pins: &Pins) -> Result<Vec<u8>> {
    let compiler = fs::read(pins.stdlib.join("rattle"))?;
    let width = (compiler.len() / READERS) & !63;
    let mut state = Sha256::new();
    let mut hints = Vec::new();
    let mut rest = compiler.as_slice();
    for _ in 1..READERS {
        let (part, next) = rest.split_at(width);
        state.update(part);
        // sha2 serializes the eight chaining words little-endian. The wire uses digest order.
        for word in state.serialize().as_chunks::<4>().0.iter().take(8) {
            hints.extend(word.iter().rev());
        }
        rest = next;
    }
    state.update(rest);
    ensure!(
        state.finalize().as_slice() == pins.compiler.as_bytes(),
        "the compiler isn't the pinned one"
    );
    Ok(hints)
}

/// Whether [`install`] still has to prove and link one.
pub(crate) fn is_missing(pins: &Pins, store: &Store, root: &snek::manifest::Root) -> Result<bool> {
    if !crate::can_prove() || !toolchain::is_here(pins) {
        return Ok(crate::can_prove());
    }
    let sandbox = Sandbox::new(&caches()?, pins, store)?;
    let live = live_host_tool_versions(root);
    let current_pin = host_pinned_bundle_digest(root);
    let runners_dir = store.cache_root().join("runners");
    let Some(resolved) = resolve_key(
        &runners_dir,
        pins,
        sandbox.digest(),
        live,
        current_pin,
        crate::is_native(),
    ) else {
        return Ok(true);
    };
    Ok(loaded(&store.runner(resolved)?, None).is_err())
}

pub(crate) fn install(pins: &Pins, store: &Store, root: &snek::manifest::Root) -> Result<()> {
    if !crate::can_prove() {
        return Ok(());
    }
    let sandbox = Sandbox::new(&caches()?, pins, store)?;
    let live = live_host_tool_versions(root);
    let current_pin = host_pinned_bundle_digest(root);
    let runners_dir = store.cache_root().join("runners");
    let base = base_key_for(pins, sandbox.digest(), crate::is_native());
    if let Some(existing) = resolve_key(
        &runners_dir,
        pins,
        sandbox.digest(),
        live,
        current_pin,
        crate::is_native(),
    ) && loaded(&store.runner(existing)?, None).is_ok()
    {
        if live.is_some() {
            record_installed(&runners_dir, base, Recorded::Path(existing))?;
        }
        return Ok(());
    }
    let (versions, selected_bundle) = match live {
        Some(versions) => (versions, None),
        None => host_tool_versions(root)?,
    };
    let full_key = key(pins, &sandbox, versions);
    let recorded = match selected_bundle {
        Some(pin) => Recorded::Bundle { pin, key: full_key },
        None => Recorded::Path(full_key),
    };
    let dir = store.runner(full_key)?;
    let parent = dir.parent().context("a runner lives in the cache")?;
    fs::create_dir_all(parent)?;
    let lock = crate::store::open_lock(dir.with_extension("lock"))?;
    lock.lock()?;
    if loaded_locked(&dir, None).is_ok() {
        record_installed(parent, base, recorded)?;
        return Ok(());
    }
    eprintln!("bootstrapping the {} with Rust", label(crate::is_native()));
    let work = tempfile::tempdir_in(parent)?;
    let root = work.path();
    bundle::bootstrap(root)?;
    let own = Repo::at(root.to_owned())?.manifest()?;
    let own = Repo::pins(own.root(), &caches()?)?;
    if own.stdlib != pins.stdlib {
        toolchain::fetch(&own, store)?;
    }
    let exe = std::env::current_exe()?;
    let command = |name: &std::ffi::OsStr| {
        let mut command = Command::new(name);
        // A hook may have inherited the caller's repository.
        for (name, _) in std::env::vars_os() {
            if name.as_encoded_bytes().starts_with(b"GIT_") {
                command.env_remove(name);
            }
        }
        command
            .current_dir(root)
            .env_remove("CARGO_MANIFEST_DIR")
            .env_remove("MIR2LLVM_HOSTED_ALLOCATOR")
            .env_remove("MIR2LLVM_HOSTED_CGUS")
            .env_remove("MIR2LLVM_HOSTED_FEATURES")
            .env("SNEK_BIN", &exe);
        command
    };
    output(command("git".as_ref()).args(["init", "-q"]))?;
    #[cfg(feature = "llvm")]
    let macos_sdk = forwarded_macos_sdk(selected_bundle)?;
    let mut bootstrap = command(exe.as_os_str());
    #[cfg(feature = "llvm")]
    {
        mir2llvm::tools::forward(&mut bootstrap);
        if let Some(sdk) = &macos_sdk {
            bootstrap.env("SDKROOT", sdk);
        }
    }
    bootstrap.args(["prove", "--unsafe-rust-runner"]);
    let output = if crate::is_native() {
        "snek_runner"
    } else {
        bootstrap.arg("--executable");
        "snek_runner-unproved"
    };
    let proof = bootstrap
        .arg("snek_runner")
        .output()
        .context("couldn't start the Rust bootstrap")?;
    // The goals are on stdout. The private checkout and its logs go away when this returns.
    ensure!(
        proof.status.success(),
        "couldn't prove the bundled snek_runner. Pass --unsafe-rust-runner to skip the bootstrap while editing it.\n{}{}",
        String::from_utf8_lossy(&proof.stderr),
        String::from_utf8_lossy(&proof.stdout)
    );

    let program = root.join(".tmp/proofs").join(output);
    crate::repo::ensure_host_arch("bootstrapped snek_runner", &program)?;
    let hints = states(pins)?;
    let installed = tempfile::Builder::new()
        .prefix(".install.")
        .tempdir_in(parent)?;
    // A proof after setup must work without LLVM, even when the bundle
    // predates this writer. Never use our own tools for a different pin.
    if !crate::is_native() && own.stdlib == pins.stdlib {
        let mut stage = command(exe.as_os_str());
        #[cfg(feature = "llvm")]
        {
            mir2llvm::tools::forward(&mut stage);
            if let Some(sdk) = &macos_sdk {
                stage.env("SDKROOT", sdk);
            }
        }
        stage.args(["stage-printers", "--unsafe-rust-runner"]);
        for name in bundle::PRINTING {
            stage.arg(crate::repo::helper_source_hash(name)?.to_string());
        }
        crate::repo::output(stage.arg(installed.path()))?;
    }
    crate::repo::write(&installed.path().join("states"), &hints)?;
    let seal = Installed::read(installed.path(), hash(&program)?, hints)?.seal();
    fs::rename(program, installed.path().join("snek_runner"))?;
    crate::repo::write(&installed.path().join("sha256"), seal.as_bytes())?;
    publish(installed, &dir)?;
    record_installed(parent, base, recorded)
}

fn publish(installed: tempfile::TempDir, dir: &Path) -> Result<()> {
    // Publish the complete directory in one rename. Keep a damaged previous
    // install aside until the replacement is visible, and restore it if the
    // second rename fails.
    let old = dir.with_extension("old");
    if old.exists() {
        fs::remove_dir_all(&old)?;
    }
    if dir.exists() {
        fs::rename(dir, &old)?;
    }
    if let Err(error) = fs::rename(installed.path(), dir) {
        if old.exists() {
            fs::rename(&old, dir).context("can't restore the previous runner")?;
        }
        return Err(error.into());
    }
    if old.exists() {
        fs::remove_dir_all(old)?;
    }
    Ok(())
}
