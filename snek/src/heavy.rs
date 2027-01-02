//! A crash-safe host-wide pool for the memory-heavy proof steps.

use anyhow::{Context, Result, bail};
#[cfg(all(unix, feature = "rs"))]
use std::ffi::OsString;
use std::fs::{self, File};
#[cfg(all(unix, feature = "rs"))]
use std::io::ErrorKind;
#[cfg(all(unix, feature = "rs"))]
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

/// The memory of the largest heavy step. The theorem of `moq_wire_py` peaked at 8.09 GiB, `snek_moq_py` at 6.6 and `moq_session` at
/// 3.8: the `VmHWM` of each step while `snek prove` proved all crates, on ARM64 Linux with 128 cores, 2026-12-29.
const STEP_GIB: u64 = 9;

/// The cores that a heavy step keeps busy, of the 12 threads it has. In that same run the most over a step's life was 7.2, by
/// `kodecs_aec`, and `moq_session` had 7.0.
const STEP_CORES: usize = 7;

#[derive(Clone)]
pub struct HeavySlots {
    inner: Arc<Inner>,
}

struct Inner {
    folder: PathBuf,
    count: usize,
    canceled: AtomicBool,
    wake: (Mutex<()>, Condvar),
}

pub struct Guard {
    inner: Arc<Inner>,
    file: File,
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

    /// The slots of this folder, for whoever gives the same one.
    pub fn from_folder(folder: PathBuf, count: usize) -> Result<Self> {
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
                canceled: AtomicBool::new(false),
                wake: (Mutex::new(()), Condvar::new()),
            }),
        })
    }

    /// Waits for a slot that no process holds. Whoever has one must not wait for another `snek`, which may need it.
    pub fn acquire(&self) -> Result<Guard> {
        let mut wake = self
            .inner
            .wake
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            if self.inner.canceled.load(Ordering::Acquire) {
                bail!("heavy-step slot acquisition was canceled");
            }
            if let Some(guard) = self.try_acquire()? {
                return Ok(guard);
            }
            // Only this process's guards notify it, so it looks again for the slots of others.
            wake = self
                .inner
                .wake
                .1
                .wait_timeout(wake, Duration::from_millis(200))
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    fn try_acquire(&self) -> Result<Option<Guard>> {
        for index in 0..self.inner.count {
            let file = File::options()
                .read(true)
                .write(true)
                .open(self.inner.folder.join(index.to_string()))?;
            if try_lock(&file)? {
                return Ok(Some(Guard {
                    inner: Arc::clone(&self.inner),
                    file,
                }));
            }
        }
        Ok(None)
    }

    pub fn cancel_on_drop(&self) -> impl Drop + '_ {
        struct Cancel<'a>(&'a HeavySlots);
        impl Drop for Cancel<'_> {
            fn drop(&mut self) {
                self.0.cancel();
            }
        }
        Cancel(self)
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
        // A child that another thread is starting may still have the descriptor, so closing it isn't enough.
        unlock(&self.file);
        self.inner.wake.1.notify_all();
    }
}

/// What starts `snek` as [`enter`].
#[cfg(all(unix, feature = "rs"))]
pub const ENTER: &str = "__slot";

/// Becomes a command, given as `FOLDER COUNT PROGRAM ARGUMENT...`, once it has a slot of the folder. The slot is free when the program
/// and all that it started have ended, however that was.
#[cfg(all(unix, feature = "rs"))]
pub fn enter(mut words: impl Iterator<Item = OsString>) -> Result<std::convert::Infallible> {
    use std::os::unix::process::CommandExt;
    let folder = PathBuf::from(words.next().context("there is no folder")?);
    let count = words.next().context("there is no count")?;
    let count = count.to_str().and_then(|it| it.parse().ok());
    let count: NonZeroUsize = count.context("the count is no positive integer")?;
    let program = words.next().context("there is no program")?;
    let guard = HeavySlots::from_folder(folder, count.get())?.acquire()?;
    crate::unix::keep_after_exec(&guard.file)?;
    // Only the program's end may free it.
    std::mem::forget(guard);
    let error = std::process::Command::new(&program).args(words).exec();
    Err(error).with_context(|| format!("can't start {}", program.display()))
}

fn host_slots(fallback: usize) -> usize {
    let cpus = std::thread::available_parallelism().map_or(1, |it| it.get());
    // All processes of the host share the slots, so the limit of this one's cgroup says nothing about their number.
    host_memory().map_or(fallback.max(1), |bytes| slots_for(cpus, bytes >> 30))
}

/// The bytes of memory that this host has.
fn host_memory() -> Option<u64> {
    fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|it| mem_total(&it))
        .or_else(sysctl_memory)
}

fn mem_total(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find(|it| it.starts_with("MemTotal:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    kib.checked_mul(1024)
}

/// The bytes of memory that this process and what it starts may use: the host's, or the lowest limit of a cgroup that it is in.
#[cfg(all(unix, feature = "rs"))]
pub fn memory_limit() -> Result<u64> {
    let host = host_memory().context("can't tell how much memory this host has")?;
    let own = match fs::read_to_string("/proc/self/cgroup") {
        Ok(it) => cgroup_limit(Path::new("/sys/fs/cgroup"), &it)?,
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(error).context("/proc/self/cgroup"),
    };
    Ok(own.map_or(host, |it| it.min(host)))
}

/// The lowest `memory.max` from the cgroup v2 that this `/proc/self/cgroup` names up to the root of the mount, if one is finite.
#[cfg(all(unix, feature = "rs"))]
fn cgroup_limit(mount: &Path, membership: &str) -> Result<Option<u64>> {
    let Some(path) = membership.lines().find_map(|it| it.strip_prefix("0::/")) else {
        return Ok(None);
    };
    let own = mount.join(path);
    let mut lowest: Option<u64> = None;
    for folder in own.ancestors().take_while(|it| it.starts_with(mount)) {
        let file = folder.join("memory.max");
        let limit = match fs::read_to_string(&file) {
            Ok(it) => it,
            // The root has none, and neither does one without the memory controller.
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error).with_context(|| file.display().to_string()),
        };
        let limit = limit.trim();
        if limit != "max" {
            let limit = limit
                .parse()
                .with_context(|| format!("{} has `{limit}`, which is no limit", file.display()))?;
            lowest = Some(lowest.map_or(limit, |it| it.min(limit)));
        }
    }
    Ok(lowest)
}

/// As many as have both their cores and their memory, and one on a smaller host.
fn slots_for(cpus: usize, gib: u64) -> usize {
    usize::try_from(gib / STEP_GIB)
        .unwrap_or(usize::MAX)
        .min(cpus / STEP_CORES)
        .max(1)
}

#[cfg(target_os = "macos")]
fn sysctl_memory() -> Option<u64> {
    let name = std::ffi::CString::new("hw.memsize").ok()?;
    let mut bytes = 0u64;
    let mut size = std::mem::size_of_val(&bytes);
    // SAFETY: sysctlbyname writes exactly the requested scalar into our valid buffer.
    let result = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&mut bytes as *mut u64).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (result == 0 && size == std::mem::size_of_val(&bytes)).then_some(bytes)
}

#[cfg(not(target_os = "macos"))]
fn sysctl_memory() -> Option<u64> {
    None
}

#[cfg(unix)]
fn try_lock(file: &File) -> Result<bool> {
    loop {
        // SAFETY: flock only reads the valid descriptor and does not retain a pointer.
        let result = unsafe {
            libc::flock(
                std::os::fd::AsRawFd::as_raw_fd(file),
                libc::LOCK_EX | libc::LOCK_NB,
            )
        };
        if result == 0 {
            return Ok(true);
        }
        let error = std::io::Error::last_os_error();
        match error.raw_os_error() {
            Some(libc::EINTR) => continue,
            Some(libc::EWOULDBLOCK) => return Ok(false),
            _ => return Err(error.into()),
        }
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
    fn a_host_has_slots_for_its_cores_and_memory() {
        assert_eq!(slots_for(128, 502), 18);
        assert_eq!(slots_for(128, 62), 6);
        assert_eq!(slots_for(4, 7), 1);
    }

    #[cfg(all(unix, feature = "rs"))]
    #[test]
    fn the_lowest_limit_above_a_process_counts() {
        let mount = tempfile::tempdir().unwrap();
        let root = mount.path();
        fs::create_dir_all(root.join("user/agents/run")).unwrap();
        let limit = |folder: &str, text: &str| {
            fs::write(root.join(folder).join("memory.max"), text).unwrap();
        };
        let read = |membership: &str| cgroup_limit(root, membership);
        let own = "0::/user/agents/run\n";
        assert_eq!(read(own).unwrap(), None, "no memory controller");
        limit("user/agents/run", "max\n");
        assert_eq!(read(own).unwrap(), None);
        limit("user", "4096\n");
        assert_eq!(read(own).unwrap(), Some(4096));
        limit("user/agents", "8192\n");
        assert_eq!(read(own).unwrap(), Some(4096));
        limit("user/agents/run", "1024\n");
        assert_eq!(read(own).unwrap(), Some(1024));
        // Only its own ancestors count, and a container sees its limit at the root of the mount.
        assert_eq!(read("0::/other\n").unwrap(), None);
        limit("", "512\n");
        assert_eq!(read("0::/\n").unwrap(), Some(512));
        // Cgroup v1 alone has no such path.
        assert_eq!(read("5:memory:/user\n").unwrap(), None);
        limit("user", "lots\n");
        let error = format!("{:#}", read(own).unwrap_err());
        assert!(error.contains("memory.max has `lots`"), "{error}");
    }

    #[test]
    fn meminfo_is_in_kib() {
        let text = "MemFree: 1 kB\nMemTotal:       65536 kB\n";
        assert_eq!(mem_total(text), Some(64 << 20));
        assert_eq!(mem_total("MemFree: 1 kB\n"), None);
    }

    #[test]
    fn another_pool_waits_for_the_slot() {
        let cache = tempfile::tempdir().unwrap();
        let held = pool(cache.path()).acquire().unwrap();
        let other = pool(cache.path());
        assert!(other.try_acquire().unwrap().is_none());
        let waiting = std::thread::spawn({
            let other = other.clone();
            move || other.acquire()
        });
        drop(held);
        let taken = waiting.join().unwrap().unwrap();
        assert!(other.try_acquire().unwrap().is_none());
        drop(taken);
        assert!(other.try_acquire().unwrap().is_some());
    }

    #[cfg(unix)]
    #[test]
    fn another_process_holds_its_slot_until_it_is_killed() {
        use std::io::{BufRead, BufReader, Write};
        use std::process::{Command, Stdio};
        const CACHE: &str = "SNEK_TEST_HEAVY_CACHE";
        if let Some(cache) = std::env::var_os(CACHE) {
            let _held = pool(Path::new(&cache)).acquire().unwrap();
            // Past libtest, which captures `println!`.
            std::io::stdout().write_all(b"\nheld\n").unwrap();
            std::io::stdin().read_line(&mut String::new()).unwrap();
            return;
        }
        let cache = tempfile::tempdir().unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "heavy::test::another_process_holds_its_slot_until_it_is_killed",
            ])
            .env(CACHE, cache.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        assert!(lines.any(|it| it.unwrap() == "held"));
        let own = pool(cache.path());
        assert!(own.try_acquire().unwrap().is_none());
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(own.try_acquire().unwrap().is_some());
    }

    #[cfg(all(unix, feature = "rs"))]
    #[test]
    fn a_program_has_its_slot_until_it_ends() {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        const SLOTS: &str = "SNEK_TEST_ENTERED_SLOTS";
        if let Some(slots) = std::env::var_os(SLOTS) {
            let script = "echo; echo held; read -r line; exit 7";
            let words = ["1", "sh", "-c", script].map(OsString::from);
            let Err(error) = enter([slots].into_iter().chain(words));
            panic!("{error:#}");
        }
        let slots = tempfile::tempdir().unwrap();
        let own = HeavySlots::from_folder(slots.path().to_owned(), 1).unwrap();
        for is_killed in [false, true] {
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "heavy::test::a_program_has_its_slot_until_it_ends",
                ])
                .arg("--nocapture")
                .env(SLOTS, slots.path())
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
            assert!(lines.any(|it| it.unwrap() == "held"));
            assert!(own.try_acquire().unwrap().is_none());
            if is_killed {
                child.kill().unwrap();
            }
            // Without an input, `read` ends.
            drop(child.stdin.take());
            let code = child.wait().unwrap().code();
            assert_eq!(code, (!is_killed).then_some(7));
            drop(own.try_acquire().unwrap().unwrap());
        }
    }

    #[cfg(all(unix, feature = "rs"))]
    #[test]
    fn a_slot_needs_a_folder_a_count_and_a_program() {
        for words in [
            &[][..],
            &["/"],
            &["/", "0", "true"],
            &["/", "x", "true"],
            &["/", "1"],
        ] {
            let Err(error) = enter(words.iter().map(OsString::from));
            assert!(error.to_string().contains("no "), "{words:?}: {error:#}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn early_error_cancels_before_the_scope_joins_blocked_steps() {
        let cache = tempfile::tempdir().unwrap();
        let _held = pool(cache.path()).acquire().unwrap();
        let other = pool(cache.path());
        let result = std::thread::scope(|scope| -> Result<()> {
            let _cancel = other.cancel_on_drop();
            let (ready, started) = std::sync::mpsc::sync_channel(0);
            let other = &other;
            scope.spawn(move || {
                assert!(other.try_acquire().unwrap().is_none());
                ready.send(()).unwrap();
                assert!(other.acquire().is_err());
            });
            started.recv()?;
            bail!("library confirmation failed")
        });
        assert_eq!(
            result.unwrap_err().to_string(),
            "library confirmation failed"
        );
    }

    #[test]
    fn cancellation_ends_waiting_and_later_acquisitions() {
        let cache = tempfile::tempdir().unwrap();
        let _held = pool(cache.path()).acquire().unwrap();
        let other = pool(cache.path());
        let waiting = std::thread::spawn({
            let other = other.clone();
            move || other.acquire()
        });
        other.cancel();
        assert!(waiting.join().unwrap().is_err());
        assert!(other.acquire().is_err());
    }
}
