//! The few Unix process operations that `snek test` needs.
//!
//! `libc` is already in the Unix dependency graph through `signal-hook`. Keeping these calls here avoids pulling in a second
//! `rustix` and `linux-raw-sys` graph just for five operations.

use std::io;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Signal(i32);

impl Signal {
    pub const KILL: Self = Self(libc::SIGKILL);
    pub const TERM: Self = Self(libc::SIGTERM);
    pub const XCPU: Self = Self(libc::SIGXCPU);
    #[cfg(test)]
    pub const ZERO: Self = Self(0);

    pub const fn as_raw(self) -> i32 {
        self.0
    }
}

/// SAFETY: `geteuid` has no pointers, preconditions, or side effects beyond reading this process's credentials.
pub fn geteuid() -> u32 {
    // SAFETY: `geteuid` has no pointers, preconditions, or side effects beyond reading this process's credentials.
    unsafe { libc::geteuid() as u32 }
}

/// SAFETY: `getegid` has no pointers, preconditions, or side effects beyond reading this process's credentials.
pub fn getegid() -> u32 {
    // SAFETY: `getegid` has no pointers, preconditions, or side effects beyond reading this process's credentials.
    unsafe { libc::getegid() as u32 }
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
    (result == 0)
        .then_some(())
        .ok_or_else(io::Error::last_os_error)
}

/// Send a signal to one process. Signal 0 checks whether it still exists.
#[cfg(test)]
pub fn kill_process(pid: i32, signal: Signal) -> io::Result<()> {
    // SAFETY: `kill` accepts any process id and signal number. No Rust references cross the FFI boundary.
    let result = unsafe { libc::kill(pid, signal.as_raw()) };
    (result == 0)
        .then_some(())
        .ok_or_else(io::Error::last_os_error)
}
