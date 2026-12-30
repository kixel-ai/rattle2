//! Own each process group until its leader exits. Drain pipes after killing descendants.
#[cfg(target_os = "linux")]
use crate::unix::kill_process_tree;
#[cfg(unix)]
use crate::unix::{Signal, kill_process_group};
use anyhow::{Context, Result};
use std::{
    collections::BTreeSet,
    io::{self, Read},
    process::{Child, Command, Output, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    sync::{Mutex, OnceLock, PoisonError},
    thread,
};

// The normal worker gives each child its own process group. A native runner
// already owns the group, so its children are tracked by PID instead.
static ACTIVE: Mutex<BTreeSet<(i32, bool)>> = Mutex::new(BTreeSet::new());
static INHERIT_GROUP: AtomicBool = AtomicBool::new(false);

/// Native `snek_runner` already put this worker in the runner's process group.
/// Keeping that group lets interruption reach Cargo and rustc descendants.
///
/// On Linux, the worker also becomes the parent of what outlives a child of its own, so that it can find and stop that.
pub fn inherit_process_group() -> io::Result<()> {
    #[cfg(target_os = "linux")]
    // SAFETY: an integer-only syscall.
    if unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1) } != 0 {
        return Err(io::Error::last_os_error());
    }
    INHERIT_GROUP.store(true, Ordering::Release);
    Ok(())
}

#[cfg(unix)]
fn inherited_process_group() -> bool {
    INHERIT_GROUP.load(Ordering::Acquire)
}

#[cfg(unix)]
fn watch() -> Result<()> {
    static WATCH: OnceLock<io::Result<()>> = OnceLock::new();
    WATCH
        .get_or_init(|| {
            let mut signals =
                signal_hook::iterator::Signals::new(signal_hook::consts::TERM_SIGNALS)?;
            thread::spawn(move || {
                if let Some(signal) = signals.forever().next() {
                    let groups = ACTIVE.lock().unwrap_or_else(PoisonError::into_inner);
                    for &(id, inherited) in groups.iter() {
                        let _ = if inherited {
                            kill_inherited(id)
                        } else {
                            kill_process_group(id, Signal::KILL)
                        };
                    }
                    std::process::exit(128_i32.saturating_add(signal));
                }
            });
            Ok(())
        })
        .as_ref()
        .copied()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

pub struct Group {
    id: i32,
    inherited: bool,
    armed: bool,
    #[cfg(windows)]
    // Raw handles are pointers, so store the owned handle as an integer to
    // keep Group Send and Sync for the scoped wait thread.
    handle: isize,
}
impl Group {
    /// The child was reaped by its owner. Never signal this PID again because
    /// it may already belong to an unrelated process.
    pub fn reaped(&mut self) {
        if self.armed {
            let mut groups = ACTIVE.lock().unwrap_or_else(PoisonError::into_inner);
            groups.remove(&(self.id, self.inherited));
            self.armed = false;
        }
    }

    /// Kill the owned group while the leader is still running. The caller
    /// waits for the leader before calling [`Group::reaped`].
    pub(crate) fn kill(&self) {
        #[cfg(unix)]
        let _ = if self.inherited {
            // The native runner owns the inherited group. Killing it here
            // would also kill the worker and runner, so stop this child's tree
            // instead. The lock keeps a child that starts now from passing for an orphan.
            let groups = ACTIVE.lock().unwrap_or_else(PoisonError::into_inner);
            kill_inherited(self.id).and_then(|()| kill_orphans(&groups))
        } else {
            kill_process_group(self.id, Signal::KILL)
        };
        #[cfg(windows)]
        let _ = terminate(self.handle);
    }
}
impl Drop for Group {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        self.kill();
        self.reaped();
    }
}

#[cfg(windows)]
fn terminate(handle: isize) -> io::Result<()> {
    // SAFETY: the handle is opened for the one child process we own and is
    // borrowed only while the Child remains alive. Keeping this handle avoids
    // reopening a recycled PID during timeout teardown.
    unsafe {
        let result = TerminateProcess(handle as *mut std::ffi::c_void, 1);
        if result == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn TerminateProcess(handle: *mut std::ffi::c_void, code: u32) -> i32;
}

#[cfg(unix)]
fn kill_inherited(pid: i32) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        kill_process_tree(pid, Signal::KILL)
    }
    #[cfg(not(target_os = "linux"))]
    {
        crate::unix::kill_process(pid, Signal::KILL)
    }
}

/// Kills and reaps what a child of this worker started and left behind when it exited. The worker starts all its own children with
/// [`spawn`], so a child that isn't active is such an orphan. Its own children come here once it is reaped.
#[cfg(unix)]
fn kill_orphans(active: &BTreeSet<(i32, bool)>) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    loop {
        let children = crate::unix::children(std::process::id() as i32)?;
        let orphans: Vec<_> = children
            .into_iter()
            .filter(|&it| !active.contains(&(it, true)))
            .collect();
        if orphans.is_empty() {
            break;
        }
        for pid in orphans {
            crate::unix::kill_process(pid, Signal::KILL)?;
            // SAFETY: this waits for a child of ours that nothing else waits for. It needs no status.
            while unsafe { libc::waitpid(pid, std::ptr::null_mut(), 0) } < 0 {
                let error = io::Error::last_os_error();
                match error.raw_os_error() {
                    Some(libc::EINTR) => {}
                    Some(libc::ECHILD) => break,
                    _ => return Err(error),
                }
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = active;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn follow(parent: u32) -> io::Result<()> {
    // SAFETY: integer-only syscalls. Compare the parent after prctl to close the fork race.
    unsafe {
        if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
            return Err(io::Error::last_os_error());
        }
        if libc::getppid() as u32 != parent {
            libc::_exit(1);
        }
    }
    Ok(())
}

pub fn spawn(cmd: &mut Command) -> Result<(Child, Group)> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        watch()?;
        let inherited = inherited_process_group();
        if !inherited {
            cmd.process_group(0);
        }
        {
            #[cfg(target_os = "linux")]
            let parent = std::process::id();
            // SAFETY: follow uses no locks or allocation after fork.
            unsafe {
                cmd.pre_exec(move || {
                    #[cfg(target_os = "linux")]
                    follow(parent)?;
                    crate::unix::leave_no_cores()
                });
            }
        }
    }
    let mut groups = ACTIVE.lock().unwrap_or_else(PoisonError::into_inner);
    let child = cmd
        .spawn()
        .with_context(|| format!("can't start {:?}", cmd.get_program()))?;
    let id = i32::try_from(child.id())?;
    #[cfg(unix)]
    let inherited = inherited_process_group();
    #[cfg(not(unix))]
    let inherited = false;
    #[cfg(windows)]
    let handle = {
        use std::os::windows::io::AsRawHandle;
        child.as_raw_handle() as isize
    };
    groups.insert((id, inherited));
    Ok((
        child,
        Group {
            id,
            inherited,
            armed: true,
            #[cfg(windows)]
            handle,
        },
    ))
}

pub fn output(cmd: &mut Command) -> Result<Output> {
    capture(cmd, None)
}

/// Preserve the pinned harness's per-test deadline (bazel/run_tests.sh).
pub fn test_output(cmd: &mut Command) -> Result<Output> {
    capture(cmd, Some(std::time::Duration::from_secs(60)))
}

#[cfg(all(test, target_os = "linux"))]
pub(super) fn test_output_with_limit(
    cmd: &mut Command,
    limit: std::time::Duration,
) -> Result<Output> {
    capture(cmd, Some(limit))
}

fn capture(cmd: &mut Command, limit: Option<std::time::Duration>) -> Result<Output> {
    let (mut child, mut group) = spawn(cmd.stdout(Stdio::piped()).stderr(Stdio::piped()))?;
    let mut out = child.stdout.take().context("no stdout")?;
    let mut err = child.stderr.take().context("no stderr")?;
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let status = thread::scope(|scope| -> Result<std::process::ExitStatus> {
        let a = scope.spawn(|| out.read_to_end(&mut stdout));
        let b = scope.spawn(|| err.read_to_end(&mut stderr));
        #[cfg(unix)]
        let result = wait_unix(&mut child, &mut group, limit);
        #[cfg(windows)]
        let result = wait_windows(&mut child, &mut group, limit);
        a.join().map_err(|_| anyhow::anyhow!("reading stdout"))??;
        b.join().map_err(|_| anyhow::anyhow!("reading stderr"))??;
        anyhow::Ok(result?)
    })?;
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

#[cfg(unix)]
fn wait_unix(
    child: &mut Child,
    group: &mut Group,
    limit: Option<std::time::Duration>,
) -> Result<std::process::ExitStatus> {
    use std::os::unix::process::ExitStatusExt;
    let pid = child.id();
    let (observed_send, observed_receive) = std::sync::mpsc::channel();
    thread::scope(|scope| {
        scope.spawn(move || {
            let result = loop {
                let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::uninit();
                // SAFETY: `info` is writable storage and this waits for the
                // child PID returned by `Command::spawn`.
                let result = unsafe {
                    libc::waitid(
                        libc::P_PID,
                        pid,
                        info.as_mut_ptr(),
                        libc::WEXITED | libc::WNOWAIT,
                    )
                };
                if result == 0 {
                    break Ok(());
                }
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                break Err(error);
            };
            let _ = observed_send.send(result);
        });
        let observed = match limit {
            Some(limit) => match observed_receive.recv_timeout(limit) {
                Ok(result) => {
                    result?;
                    true
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    // The leader is either still running or is a zombie held
                    // by the waitid thread. In both cases its owned descendants
                    // can be killed before the PID is reaped.
                    group.kill();
                    observed_receive
                        .recv()
                        .context("the child waiter ended before observing it")??;
                    false
                }
                Err(error) => return Err(error.into()),
            },
            None => {
                observed_receive
                    .recv()
                    .context("the child waiter ended before observing it")??;
                true
            }
        };
        // The leader is a zombie now. This stops what it left behind, also
        // what it started while a timeout stopped its tree.
        group.kill();
        let status = child.wait()?;
        group.reaped();
        if observed {
            Ok(status)
        } else {
            Ok(std::process::ExitStatus::from_raw(124 << 8))
        }
    })
}

#[cfg(windows)]
fn wait_windows(
    child: &mut Child,
    group: &mut Group,
    limit: Option<std::time::Duration>,
) -> Result<std::process::ExitStatus> {
    let (send, receive) = std::sync::mpsc::channel();
    let status = thread::scope(|scope| -> Result<std::process::ExitStatus> {
        scope.spawn(|| {
            let _ = send.send(child.wait());
        });
        match limit {
            Some(limit) => match receive.recv_timeout(limit) {
                Ok(status) => Ok(status?),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    group.kill();
                    receive
                        .recv()
                        .context("the child waiter ended before reaping")??;
                    use std::os::windows::process::ExitStatusExt;
                    Ok(std::process::ExitStatus::from_raw(124))
                }
                Err(error) => return Err(error.into()),
            },
            None => Ok(receive
                .recv()
                .context("the child waiter ended before reaping")??),
        }
    })?;
    group.reaped();
    Ok(status)
}
