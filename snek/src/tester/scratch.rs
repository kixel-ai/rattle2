//! The folder of one run, on the checkout's own disk and never in /tmp, which all agents share. It is gone when the run is.

use super::process::Environment;
use anyhow::{Context, Result, ensure};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

pub struct Scratch {
    pub folder: PathBuf,
    root: PathBuf,
    /// Its lock says that it is ours until we end.
    _lock: File,
    /// What holds the jobs of all our Cargos.
    _jobs: Option<File>,
    jobs: Option<PathBuf>,
    active: Mutex<std::collections::BTreeSet<String>>,
}

impl Scratch {
    /// Makes one in `.tmp/ci` of this checkout, and removes those that a run left which was killed.
    pub fn new(root: &Path, cpus: usize, target_lanes: usize) -> Result<Self> {
        let cpus = cpus.max(1);
        let parent = root.join(".tmp/ci");
        fs::create_dir_all(&parent)?;
        // Whoever holds this makes or removes one.
        let turn = File::open(&parent)?;
        turn.lock()?;
        for old in fs::read_dir(&parent)? {
            let old = old?.path();
            // One that was killed leaves its own, without its lock.
            match File::open(&old) {
                Ok(file) if file.try_lock().is_ok() => remove(&old),
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        let folder = tempfile::tempdir_in(&parent)?.keep();
        let lock = File::open(&folder)?;
        lock.lock()?;
        drop(turn);
        fs::create_dir(folder.join("tmp"))?;
        // Every Cargo invocation owns one jobserver slot before it reads from this FIFO.
        // Leave those implicit slots out of the shared pool so all rustc jobs fit the CPU budget.
        let fifo_tokens = fifo_tokens(cpus, target_lanes);
        let (jobs, _jobs) = if fifo_tokens > 0 {
            let jobs = folder.join("jobs");
            let made = Command::new("mkfifo").arg(&jobs).status();
            ensure!(
                made.context("can't start `mkfifo`")?.success(),
                "`mkfifo` failed"
            );
            let mut file = File::options().read(true).write(true).open(&jobs)?;
            file.write_all(&vec![b'+'; fifo_tokens])?;
            (Some(jobs), Some(file))
        } else {
            (None, None)
        };
        Ok(Scratch {
            folder,
            root: root.to_owned(),
            _lock: lock,
            _jobs,
            jobs,
            active: Mutex::default(),
        })
    }

    /// Wait for a target directory already used by this run. If another run holds
    /// it on our first attempt, build in a private directory instead.
    pub fn target(&self, name: &str) -> Result<CargoDir> {
        let parent = self.root.join(".tmp/targets/crates");
        fs::create_dir_all(&parent)?;
        let lock_path = parent.join(format!("{name}.lock"));
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(lock_path)?;
        let mut active = self
            .active
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if active.contains(name) {
            drop(active);
            lock.lock()?;
        } else if lock.try_lock().is_ok() {
            active.insert(name.to_owned());
            drop(active);
        } else {
            drop(active);
            let folder = tempfile::tempdir_in(&self.folder)?.keep();
            return Ok(CargoDir {
                folder,
                _lock: None,
            });
        }
        let folder = parent.join(name);
        fs::create_dir_all(&folder)?;
        Ok(CargoDir {
            folder,
            _lock: Some(lock),
        })
    }

    /// Leaves the folder to the program that this process becomes. The next run removes it once that and all that it started have
    /// ended, as it does for a run that was killed.
    pub fn leave(self) -> Result<()> {
        crate::unix::keep_after_exec(&self._lock)?;
        std::mem::forget(self);
        Ok(())
    }

    /// Has whatever gets these variables use it.
    pub fn join(&self, environment: &mut Environment) {
        if let Some(jobs) = &self.jobs {
            let mut flags = OsString::from("-j --jobserver-auth=fifo:");
            flags.push(jobs);
            environment.remove(OsStr::new("CARGO_BUILD_JOBS"));
            environment.insert("MAKEFLAGS".into(), flags);
        } else {
            environment.insert("CARGO_BUILD_JOBS".into(), "1".into());
            environment.remove(OsStr::new("MAKEFLAGS"));
        }
        environment.insert("TMPDIR".into(), self.folder.join("tmp").into());
        // mbx would stop looking for a crate in its cache that keeps changing.
        environment.insert("MBX_LEARNED_INCREMENTAL".into(), "false".into());
    }
}

pub(super) fn fifo_tokens(cpus: usize, target_lanes: usize) -> usize {
    cpus.saturating_sub(target_lanes)
}

pub struct CargoDir {
    pub folder: PathBuf,
    _lock: Option<File>,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        remove(&self.folder);
    }
}

/// Whatever is left goes with the next run.
pub fn remove(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
}
