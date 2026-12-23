//! kio's channel, with what `wait-port` does.

use std::task::{Poll, Waker};

fn main() {
    parity_size::answer(|first, rest| {
        let producer = kio::Producer::new(0u64);
        let consumer = producer.consume();
        let waiter = kio::Waiter::new(Waker::noop().clone());
        let mut woken = 0;
        for &byte in rest {
            *producer.write().ok()? += u64::from(byte);
            let poll = consumer.poll(&waiter, |it| match **it > u64::from(first) {
                true => Poll::Ready(()),
                false => Poll::Pending,
            });
            woken += u8::from(poll.is_ready());
        }
        Some(vec![woken])
    });
}
