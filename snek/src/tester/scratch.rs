//! The folder of one run, on the checkout's own disk and never in /tmp, which all agents share. It is gone when the run is.

use super::process::Environment;
use anyhow::{Context, Result, ensure};
use std::ffi::OsString;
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
    _jobs: File,
    active: Mutex<std::collections::BTreeSet<String>>,
}

impl Scratch {
    /// Makes one in `.tmp/ci` of this checkout, and removes those that a run left which was killed.
    pub fn new(root: &Path, cpus: usize) -> Result<Self> {
        let parent = root.join(".tmp/ci");
        fs::create_dir_all(&parent)?;
        // Whoever holds this makes or removes one.
        let turn = File::open(&parent)?;
        turn.lock()?;
        for old in fs::read_dir(&parent)? {
            let old = old?.path();
            // One that was killed leaves its own, without its lock.
            if File::open(&old)?.try_lock().is_ok() {
                remove(&old);
            }
        }
        let folder = tempfile::tempdir_in(&parent)?.keep();
        let lock = File::open(&folder)?;
        lock.lock()?;
        drop(turn);
        fs::create_dir(folder.join("tmp"))?;
        // All of our Cargos and what they start take their turns from one jobserver, so there are never more jobs than CPUs.
        let jobs = folder.join("jobs");
        let made = Command::new("mkfifo").arg(&jobs).status();
        ensure!(
            made.context("can't start `mkfifo`")?.success(),
            "`mkfifo` failed"
        );
        let mut jobs = File::options().read(true).write(true).open(jobs)?;
        jobs.write_all(&vec![b'+'; cpus])?;
        Ok(Scratch {
            folder,
            root: root.to_owned(),
            _lock: lock,
            _jobs: jobs,
            active: Mutex::default(),
        })
    }

    /// Opens the persistent Cargo target directory for this target. The lock makes targets that
    /// share a compilation directory wait for the current Cargo process to finish.
    pub fn target(&self, name: &str) -> Result<CargoDir> {
        let parent = self.root.join(".tmp/targets/crates");
        fs::create_dir_all(&parent)?;
        let folder = parent.join(name);
        fs::create_dir_all(&folder)?;
        let lock_path = parent.join(format!("{name}.lock"));
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(lock_path)?;
        let same_process = self
            .active
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(name);
        if same_process {
            lock.lock()?;
            Ok(CargoDir {
                folder,
                _lock: Some(lock),
            })
        } else if lock.try_lock().is_ok() {
            self.active
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(name.to_owned());
            Ok(CargoDir {
                folder,
                _lock: Some(lock),
            })
        } else {
            let folder = tempfile::tempdir_in(&self.folder)?.keep();
            Ok(CargoDir {
                folder,
                _lock: None,
            })
        }
    }

    /// Has whatever gets these variables use it.
    pub fn join(&self, environment: &mut Environment) {
        let mut jobs = OsString::from("-j --jobserver-auth=fifo:");
        jobs.push(self.folder.join("jobs"));
        environment.insert("MAKEFLAGS".into(), jobs);
        environment.insert("TMPDIR".into(), self.folder.join("tmp").into());
        // mbx would stop looking for a crate in its cache that keeps changing.
        environment.insert("MBX_LEARNED_INCREMENTAL".into(), "false".into());
    }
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
