//! The few Unix process operations that `snek test` needs.
//!
//! `libc` is already in the Unix dependency graph through `signal-hook`. Keeping these calls here avoids pulling in a second
//! `rustix` and `linux-raw-sys` graph just for five operations.

use std::io;

#[cfg(target_os = "linux")]
use std::{collections::BTreeSet, fs};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Signal(pub(crate) i32);

impl Signal {
    pub const KILL: Self = Self(libc::SIGKILL);
    #[cfg(test)]
    pub const TERM: Self = Self(libc::SIGTERM);
    pub const XCPU: Self = Self(libc::SIGXCPU);
    #[cfg(test)]
    pub const ZERO: Self = Self(0);

    pub const fn as_raw(self) -> i32 {
        self.0
    }
}

/// Disable core dumps for this process.
pub fn leave_no_cores() -> io::Result<()> {
    let limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid pointer to an initialized `rlimit`, and `RLIMIT_CORE` is a valid resource constant.
    let result = unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) };
    (result == 0)
        .then_some(())
        .ok_or_else(io::Error::last_os_error)
}

/// Set only the soft CPU time limit (in seconds), keeping the current hard limit unchanged so
/// exceeding it delivers `SIGXCPU` instead of `SIGKILL`.
///
/// Invokes only direct `getrlimit` / `setrlimit` syscalls and constructs a stack-only `io::Error`
/// from `errno` on failure, so it is async-signal-safe for `CommandExt::pre_exec`.
pub fn limit_cpu_soft(seconds: libc::rlim_t) -> io::Result<()> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid writable `libc::rlimit` and `RLIMIT_CPU` is a valid resource.
    if unsafe { libc::getrlimit(libc::RLIMIT_CPU, &mut limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    limit.rlim_cur = if limit.rlim_max == libc::RLIM_INFINITY {
        seconds
    } else {
        seconds.min(limit.rlim_max)
    };
    // SAFETY: `limit` came from `getrlimit` and satisfies `rlim_cur <= rlim_max`.
    if unsafe { libc::setrlimit(libc::RLIMIT_CPU, &limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Leaves a file, with the lock on it, to the program that this process becomes and to what that starts.
#[cfg(feature = "rs")]
pub fn keep_after_exec(file: &std::fs::File) -> io::Result<()> {
    // SAFETY: the descriptor is valid while `file` is borrowed, and `F_SETFD` takes no pointer.
    let result = unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(file), libc::F_SETFD, 0) };
    (result == 0)
        .then_some(())
        .ok_or_else(io::Error::last_os_error)
}

/// Send a signal to a process group.
pub fn kill_process_group(pgid: i32, signal: Signal) -> io::Result<()> {
    let group = pgid.checked_neg().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "a process group id is positive",
        )
    })?;
    // SAFETY: `kill` accepts any process-group id and signal number. No Rust references cross the FFI boundary.
    let result = unsafe { libc::kill(group, signal.as_raw()) };
    if result == 0 {
        Ok(())
    } else {
        let error = io::Error::last_os_error();
        (error.raw_os_error() == Some(libc::ESRCH))
            .then_some(())
            .ok_or(error)
    }
}

/// Send a signal to one process. Signal 0 checks whether it still exists.
pub fn kill_process(pid: i32, signal: Signal) -> io::Result<()> {
    // SAFETY: `kill` accepts any process id and signal number. No Rust references cross the FFI boundary.
    let result = unsafe { libc::kill(pid, signal.as_raw()) };
    if result == 0 {
        Ok(())
    } else {
        let error = io::Error::last_os_error();
        (error.raw_os_error() == Some(libc::ESRCH) && signal.as_raw() != 0)
            .then_some(())
            .ok_or(error)
    }
}

/// The children of a process, or none if it is gone.
#[cfg(target_os = "linux")]
pub fn children(pid: i32) -> io::Result<Vec<i32>> {
    let is_gone = |error: &io::Error| {
        error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(libc::ESRCH)
    };
    let mut found = Vec::new();
    let tasks = match fs::read_dir(format!("/proc/{pid}/task")) {
        Ok(tasks) => tasks,
        Err(error) if is_gone(&error) => return Ok(found),
        Err(error) => return Err(error),
    };
    for task in tasks {
        let children = task.and_then(|it| fs::read_to_string(it.path().join("children")));
        let children = match children {
            Ok(children) => children,
            Err(error) if is_gone(&error) => continue,
            Err(error) => return Err(error),
        };
        for child in children.split_ascii_whitespace() {
            found.push(child.parse().map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid child pid: {error}"),
                )
            })?);
        }
    }
    Ok(found)
}

/// Kill a process and the descendants visible in its Linux process tree.
///
/// Native-runner workers share the runner's process group, so killing that
/// group would also kill the runner. Snapshotting the descendants lets a
/// timeout stop the command's whole tree while leaving the worker alive long
/// enough to report status 124 and drain its pipes.
#[cfg(target_os = "linux")]
pub fn kill_process_tree(root: i32, signal: Signal) -> io::Result<()> {
    let mut todo = vec![root];
    let mut seen = BTreeSet::new();
    let mut order = Vec::new();
    while let Some(pid) = todo.pop() {
        if !seen.insert(pid) {
            continue;
        }
        order.push(pid);
        todo.extend(children(pid)?);
    }

    let mut first_error = None;
    for pid in order.into_iter().rev() {
        if let Err(error) = kill_process(pid, signal)
            && error.kind() != io::ErrorKind::NotFound
            && first_error.is_none()
        {
            first_error = Some(error);
        }
    }
    first_error.map_or(Ok(()), Err)
}

#[cfg(all(test, target_os = "linux"))]
mod test {
    use super::*;

    #[test]
    fn an_exited_tree_is_already_killed() {
        assert!(kill_process_tree(i32::MAX, Signal::KILL).is_ok());
        assert!(kill_process(i32::MAX, Signal::KILL).is_ok());
        assert!(kill_process(i32::MAX, Signal::ZERO).is_err());
    }
}
