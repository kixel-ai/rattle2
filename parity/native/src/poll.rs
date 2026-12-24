//! `epoll`, as `rattle/native_relay/src/poll.rt` uses it.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

/// Tells of a descriptor that can be read for as long as that is so.
pub const READS: i32 = libc::EPOLLIN;
/// Tells of a stream once, when it can be read or written, or ends.
pub const STREAM: i32 = libc::EPOLLIN | libc::EPOLLOUT | libc::EPOLLRDHUP | libc::EPOLLET;

/// Takes the answer of a call that opens something.
pub fn owned(answer: RawFd) -> io::Result<OwnedFd> {
    if answer < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: each caller passes what Linux just opened for it, so nothing else owns it.
    Ok(unsafe { OwnedFd::from_raw_fd(answer) })
}

pub struct Poll {
    descriptor: OwnedFd,
    events: Vec<libc::epoll_event>,
}

impl Poll {
    pub fn new() -> io::Result<Self> {
        // SAFETY: the call takes no pointer.
        let descriptor = owned(unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) })?;
        Ok(Self {
            descriptor,
            events: vec![libc::epoll_event { events: 0, u64: 0 }; 256],
        })
    }

    pub fn watch(&self, descriptor: &impl AsRawFd, token: u64, flags: i32) -> io::Result<()> {
        let mut event = libc::epoll_event {
            events: flags.cast_unsigned(),
            u64: token,
        };
        // SAFETY: `event` lives through the call, which only reads it.
        match unsafe {
            libc::epoll_ctl(
                self.descriptor.as_raw_fd(),
                libc::EPOLL_CTL_ADD,
                descriptor.as_raw_fd(),
                &mut event,
            )
        } {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        }
    }

    /// The token and flags of each event, after a wait of so many milliseconds at most, or for ever if that is -1.
    pub fn wait(&mut self, millis: i32) -> io::Result<impl Iterator<Item = (u64, i32)> + use<>> {
        let (start, room) = (self.events.as_mut_ptr(), self.events.len() as i32);
        // SAFETY: Linux writes at most `room` events from `start` on, which are all ours.
        let count = unsafe { libc::epoll_wait(self.descriptor.as_raw_fd(), start, room, millis) };
        let error = io::Error::last_os_error();
        if count < 0 && error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
        let events = self.events[..count.max(0) as usize].to_vec();
        Ok(events
            .into_iter()
            .map(|it| (it.u64, it.events.cast_signed())))
    }
}
