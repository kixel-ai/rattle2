//! Rust proves the runner from the sources in this executable, once per set of inputs. Even in another repository the bootstrap
//! never executes one of its scripts or uses one of its crates.

use super::*;
use crate::repo::{Pins, output};
use crate::{cache, caches, hash, toolchain};
use sha2::digest::common::hazmat::SerializableState;
use sha2::{Digest as _, Sha256};
use std::fs;
use std::time::SystemTime;

/// The runner uses the same number of readers for the compiler as for the crates.
const READERS: usize = 8;

fn folder(pins: &Pins, sandbox: &Sandbox) -> Result<PathBuf> {
    let key = Digest::of_parts([
        bundle::bootstrap_key().as_bytes(),
        sandbox.digest().as_bytes(),
        pins.compiler.as_bytes(),
        pins.commit.as_bytes(),
        pins.stdlib_hash.as_bytes(),
    ]);
    Ok(cache()?.join("runners").join(key.to_string()))
}

/// A manually named runner needs no cache. Without hints it checks the same hash in one thread.
pub(super) fn find(pins: &Pins, sandbox: &Sandbox, to: &Path) -> Result<Option<(Digest, Vec<u8>)>> {
    match std::env::var_os("SNEK_RUNNER").filter(|it| !it.is_empty()) {
        Some(it) if it == "rust" => Ok(None),
        Some(it) => {
            let path = PathBuf::from(it);
            ensure!(
                path.is_file(),
                "SNEK_RUNNER names {}, which isn't there",
                path.display()
            );
            fs::copy(path, to)?;
            Ok(Some((hash(to)?, Vec::new())))
        }
        None => {
            let dir = folder(pins, sandbox)?;
            loaded(&dir, Some(to)).map(Some).with_context(|| format!(
                "missing or damaged native runner at {}. Run `snek toolchain` to build it, or set SNEK_RUNNER=rust", dir.display()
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

pub(crate) fn install(pins: &Pins) -> Result<()> {
    if !crate::can_prove() || std::env::var_os("SNEK_RUNNER").is_some_and(|it| !it.is_empty()) {
        return Ok(());
    }
    let store = Store::open(&cache()?, SystemTime::now())?;
    let sandbox = Sandbox::new(&caches()?, pins, &store)?;
    let dir = folder(pins, &sandbox)?;
    let parent = dir.parent().context("a runner lives in the cache")?;
    fs::create_dir_all(parent)?;
    let lock = File::create(dir.with_extension("lock"))?;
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
        toolchain::fetch(&own)?;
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
            .env("SNEK_BIN", &exe)
            .env("SNEK_RUNNER", "rust");
        command
    };
    output(command("git".as_ref()).args(["init", "-q"]))?;
    let proof = command(exe.as_os_str())
        .args(["prove", "snek_runner"])
        .output()
        .context("couldn't start the Rust bootstrap")?;
    // The goals are on stdout. The private checkout and its logs go away when this returns.
    ensure!(
        proof.status.success(),
        "couldn't prove the bundled snek_runner. Set SNEK_RUNNER=rust to skip the bootstrap while editing it.\n{}{}",
        String::from_utf8_lossy(&proof.stderr),
        String::from_utf8_lossy(&proof.stdout)
    );

    let program = root.join(".tmp/proofs/snek_runner");
    let hints = states(pins)?;
    let seal = Digest::of_parts([hash(&program)?.as_bytes(), &hints]);
    fs::create_dir_all(&dir)?;
    crate::repo::write(&dir.join("states"), &hints)?;
    fs::rename(program, dir.join("snek_runner"))?;
    crate::repo::write(&dir.join("sha256"), seal.as_bytes())?;
    Ok(())
}
