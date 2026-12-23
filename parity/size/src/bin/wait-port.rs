//! A channel over the translated wait core.

use std::task::{Poll, Waker};

fn main() {
    parity_size::answer(|first, rest| {
        let channel = rattle_wait::Channel::new(0u64);
        let mut reader = channel.reader();
        let mut woken = 0;
        for &byte in rest {
            channel.write(|it| *it += u64::from(byte)).ok()?;
            let poll = reader.poll(Waker::noop(), |it| match *it > u64::from(first) {
                true => Poll::Ready(()),
                false => Poll::Pending,
            });
            woken += u8::from(poll.is_ready());
        }
        Some(vec![woken])
    });
}
