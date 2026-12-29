//! A crash-safe host-wide pool for the memory-heavy proof steps.

use anyhow::{Context, Result, bail};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

#[derive(Clone)]
pub struct HeavySlots {
    inner: Arc<Inner>,
}

struct Inner {
    folder: PathBuf,
    count: usize,
    local: AtomicUsize,
    canceled: AtomicBool,
    wake: (Mutex<()>, Condvar),
}

pub struct Guard {
    inner: Arc<Inner>,
    file: Option<File>,
}

impl HeavySlots {
    pub fn new(cache: &Path, fallback: usize) -> Result<Self> {
        let folder = cache.join("heavy-slots");
        let count = std::env::var("SNEK_HEAVY_SLOTS")
            .ok()
            .map(|it| {
                it.parse::<usize>()
                    .ok()
                    .filter(|it| *it > 0)
                    .context("SNEK_HEAVY_SLOTS must be a positive integer")
            })
            .transpose()?
            .unwrap_or_else(|| host_slots(fallback));
        Self::from_folder(folder, count)
    }

    fn from_folder(folder: PathBuf, count: usize) -> Result<Self> {
        fs::create_dir_all(&folder).with_context(|| format!("create {}", folder.display()))?;
        for index in 0..count {
            let path = folder.join(index.to_string());
            let _ = File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(path)?;
        }
        Ok(Self {
            inner: Arc::new(Inner {
                folder,
                count,
                local: AtomicUsize::new(0),
                canceled: AtomicBool::new(false),
                wake: (Mutex::new(()), Condvar::new()),
            }),
        })
    }

    pub fn acquire(&self) -> Result<Guard> {
        loop {
            let wake = self
                .inner
                .wake
                .0
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if self.inner.canceled.load(Ordering::Acquire) {
                bail!("heavy-step slot acquisition was canceled");
            }
            for index in 0..self.inner.count {
                let file = File::options()
                    .read(true)
                    .write(true)
                    .open(self.inner.folder.join(index.to_string()))?;
                if try_lock(&file)? {
                    self.inner.local.fetch_add(1, Ordering::AcqRel);
                    drop(wake);
                    return Ok(Guard {
                        inner: Arc::clone(&self.inner),
                        file: Some(file),
                    });
                }
            }
            // The first heavy step is allowed to make progress even if another process owns all
            // slots. Later steps wait, so a process cannot deadlock itself.
            if self
                .inner
                .local
                .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                drop(wake);
                return Ok(Guard {
                    inner: Arc::clone(&self.inner),
                    file: None,
                });
            }
            let _ = self
                .inner
                .wake
                .1
                .wait_timeout(wake, Duration::from_millis(200))
                .unwrap_or_else(|it| it.into_inner());
        }
    }

    pub fn cancel(&self) {
        self.inner.canceled.store(true, Ordering::Release);
        let _wake = self
            .inner
            .wake
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.inner.wake.1.notify_all();
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _wake = self
            .inner
            .wake
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(file) = self.file.take() {
            unlock(&file);
        }
        self.inner.local.fetch_sub(1, Ordering::AcqRel);
        self.inner.wake.1.notify_all();
    }
}

fn host_slots(fallback: usize) -> usize {
    let cpus = std::thread::available_parallelism().map_or(1, |it| it.get());
    let memory = fs::read_to_string("/proc/meminfo").ok().and_then(|it| {
        it.lines()
            .find(|line| line.starts_with("MemTotal:"))
            .and_then(|line| line.split_whitespace().nth(1)?.parse::<u64>().ok())
            .map(|kib| kib / (8 * 1024 * 1024))
    });
    memory.map_or(fallback.max(1), |gib| {
        usize::try_from(gib)
            .unwrap_or(usize::MAX)
            .min(cpus / 7)
            .max(1)
    })
}

#[cfg(unix)]
fn try_lock(file: &File) -> Result<bool> {
    // SAFETY: flock only reads the valid descriptor and does not retain a pointer.
    let result = unsafe {
        libc::flock(
            std::os::fd::AsRawFd::as_raw_fd(file),
            libc::LOCK_EX | libc::LOCK_NB,
        )
    };
    if result == 0 {
        Ok(true)
    } else if std::io::Error::last_os_error().raw_os_error() == Some(libc::EWOULDBLOCK) {
        Ok(false)
    } else {
        Err(std::io::Error::last_os_error().into())
    }
}

#[cfg(unix)]
fn unlock(file: &File) {
    // SAFETY: the descriptor is owned by this guard.
    let _ = unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(file), libc::LOCK_UN) };
}

#[cfg(not(unix))]
fn try_lock(_file: &File) -> Result<bool> {
    Ok(true)
}

#[cfg(not(unix))]
fn unlock(_file: &File) {}

#[cfg(test)]
mod test {
    use super::*;

    fn pool(cache: &Path) -> HeavySlots {
        HeavySlots::from_folder(cache.join("heavy-slots"), 1).unwrap()
    }

    #[test]
    fn a_slot_is_released_and_the_first_waiter_escapes() {
        let cache = tempfile::tempdir().unwrap();
        let owner = pool(cache.path());
        let held = owner.acquire().unwrap();
        let other = pool(cache.path());
        let escaped = other.acquire().unwrap();
        assert!(escaped.file.is_none());
        let (notify, started) = std::sync::mpsc::channel();
        let waiting = std::thread::spawn({
            let other = other.clone();
            move || {
                notify.send(()).unwrap();
                other.acquire()
            }
        });
        started.recv().unwrap();
        drop(held);
        assert!(waiting.join().unwrap().unwrap().file.is_some());
        drop(escaped);
    }

    #[test]
    fn cancellation_wakes_future_acquisitions() {
        let cache = tempfile::tempdir().unwrap();
        let pool = pool(cache.path());
        pool.cancel();
        assert!(pool.acquire().is_err());
    }
}
