//! Rust proves the runner from the sources in this executable, once per set of inputs. Even in another repository the bootstrap
//! never executes one of its scripts or uses one of its crates.

use super::*;
use crate::repo::{Pins, output};
use crate::{caches, hash, toolchain};
use sha2::digest::common::hazmat::SerializableState;
use sha2::{Digest as _, Sha256};
use std::fs;
use std::time::SystemTime;

/// The runner uses the same number of readers for the compiler as for the crates.
const READERS: usize = 8;

fn key(pins: &Pins, sandbox: &Sandbox) -> Digest {
    Digest::of_parts([
        bundle::bootstrap_key().as_bytes(),
        sandbox.digest().as_bytes(),
        pins.compiler.as_bytes(),
        pins.commit.as_bytes(),
        pins.stdlib_hash.as_bytes(),
    ])
}

/// A manually named runner needs no cache. Without hints it checks the same hash in one thread.
pub(super) fn find(
    store: &Store,
    pins: &Pins,
    sandbox: &Sandbox,
    to: &Path,
    selection: &crate::Selection,
    publish: bool,
) -> Result<Option<(Digest, Vec<u8>)>> {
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
            #[cfg(unix)]
            {
                let bytes = fs::read(to)?;
                let machine = bytes
                    .get(18..20)
                    .and_then(|it| it.try_into().ok())
                    .map(u16::from_le_bytes);
                let expected = if cfg!(target_arch = "x86_64") {
                    62
                } else if cfg!(target_arch = "aarch64") {
                    183
                } else {
                    0
                };
                ensure!(
                    bytes.starts_with(b"\x7fELF\x02\x01") && machine == Some(expected),
                    "--runner {} targets ELF machine {}, but this host needs {}; build snek_runner for this host",
                    path.display(),
                    machine.map_or_else(|| "unknown".to_owned(), |it| it.to_string()),
                    expected
                );
            }
            let digest = hash(to)?;
            if crate::is_native() && publish {
                let dir = store.runner(key(pins, sandbox))?;
                let (pinned, hints) = loaded(&dir, None)
                    .context("--runner needs a pinned runner for --write or --upload")?;
                ensure!(
                    digest == pinned,
                    "--runner differs from the pinned runner, refusing --write and --upload"
                );
                return Ok(Some((pinned, hints)));
            }
            Ok(Some((digest, Vec::new())))
        }
        // Elsewhere the Rust decides, unless one that `mir2llvm` built is named, and `snek toolchain` installs none.
        None if !crate::is_native() && !crate::hardware_runner_available() => Ok(None),
        None => {
            let dir = store.runner(key(pins, sandbox))?;
            loaded(&dir, Some(to)).map(Some).with_context(|| format!(
                "missing or damaged native runner at {}. Run `snek toolchain` to build it, or pass --unsafe-rust-runner", dir.display()
            ))
        }
    }
}

fn loaded(dir: &Path, to: Option<&Path>) -> Result<(Digest, Vec<u8>)> {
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
    let seal = Digest::of_parts([digest.as_bytes(), &hints]);
    ensure!(
        fs::read(dir.join("sha256"))? == seal.as_bytes(),
        "the runner or its states changed"
    );
    // A successful setup check or a run keeps the installed toolchain current.
    let _ = File::open(dir).and_then(|it| it.set_modified(SystemTime::now()));
    Ok((digest, hints))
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
pub(crate) fn is_missing(pins: &Pins, store: &Store) -> Result<bool> {
    if (!crate::is_native() && !crate::hardware_runner_available()) || !toolchain::is_here(pins) {
        return Ok(crate::is_native() || crate::hardware_runner_available());
    }
    let sandbox = Sandbox::new(&caches()?, pins, store)?;
    Ok(loaded(&store.runner(key(pins, &sandbox))?, None).is_err())
}

pub(crate) fn install(pins: &Pins, store: &Store) -> Result<()> {
    // Elsewhere the Rust decides.
    if !crate::is_native() && !crate::hardware_runner_available() {
        return Ok(());
    }
    let sandbox = Sandbox::new(&caches()?, pins, store)?;
    let dir = store.runner(key(pins, &sandbox))?;
    let parent = dir.parent().context("a runner lives in the cache")?;
    fs::create_dir_all(parent)?;
    let lock = crate::store::open_lock(dir.with_extension("lock"))?;
    lock.lock()?;
    if loaded(&dir, None).is_ok() {
        return Ok(());
    }
    eprintln!("proving the native snek runner with Rust");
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
            .env("SNEK_BIN", &exe);
        command
    };
    output(command("git".as_ref()).args(["init", "-q"]))?;
    let mut proof = command(exe.as_os_str());
    proof.args(["prove", "--executable", "--unsafe-rust-runner"]);
    if crate::hardware_runner_available() {
        proof.arg("--hosted");
    }
    let proof = proof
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

    let hardware = crate::hardware_runner_available();
    let program = root.join(if hardware {
        ".tmp/proofs/snek_runner-unproved"
    } else {
        ".tmp/proofs/snek_runner"
    });
    let hints = states(pins)?;
    let seal = Digest::of_parts([hash(&program)?.as_bytes(), &hints]);
    let installed = tempfile::Builder::new()
        .prefix(".install.")
        .tempdir_in(parent)?;
    crate::repo::write(&installed.path().join("states"), &hints)?;
    fs::rename(program, installed.path().join("snek_runner"))?;
    crate::repo::write(&installed.path().join("sha256"), seal.as_bytes())?;
    let installed = installed.keep();
    // Publish the complete directory in one rename. Keep a damaged previous
    // install aside until the replacement is visible, and restore it if the
    // second rename fails.
    let old = dir.with_extension("old");
    if old.exists() {
        fs::remove_dir_all(&old)?;
    }
    if dir.exists() {
        fs::rename(&dir, &old)?;
    }
    if let Err(error) = fs::rename(&installed, &dir) {
        if old.exists() {
            let _ = fs::rename(&old, &dir);
        }
        return Err(error.into());
    }
    if old.exists() {
        fs::remove_dir_all(old)?;
    }
    Ok(())
}
