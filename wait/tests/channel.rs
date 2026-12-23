//! `Channel`, and the engine itself, on real threads.

use rattle_wait::{Channel, Closed, Key, Notifier, Numbers, Poll, Registered, Scheduler};
use std::num::NonZeroUsize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::task::{self, Wake, Waker};
use std::thread;

#[derive(Default)]
struct Count(AtomicUsize);

impl Count {
    fn waker() -> (Arc<Count>, Waker) {
        let count = Arc::new(Count::default());
        (count.clone(), Waker::from(count))
    }

    fn get(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn above(limit: u32) -> impl FnMut(&u32) -> task::Poll<u32> {
    move |it| match *it > limit {
        true => task::Poll::Ready(*it),
        false => task::Poll::Pending,
    }
}

#[test]
fn a_write_wakes_each_reader_once() {
    let channel = Channel::new(0);
    let (mut one, mut two) = (channel.reader(), channel.reader());
    let ((count, waker), (other, other_waker)) = (Count::waker(), Count::waker());
    assert!(one.poll(&waker, above(0)).is_pending());
    // A second poll replaces the waker, and doesn't wait twice.
    assert!(two.poll(&waker, above(0)).is_pending());
    assert!(two.poll(&other_waker, above(0)).is_pending());

    channel.write(|it| *it = 1).expect("open");
    channel.write(|it| *it = 2).expect("open");
    assert_eq!((count.get(), other.get()), (1, 1));
    assert_eq!(one.poll(&waker, above(0)), task::Poll::Ready(Ok(2)));

    assert!(one.poll(&waker, above(2)).is_pending());
    assert!(two.poll(&other_waker, above(2)).is_pending());
    drop(two);
    drop(channel);
    assert_eq!((count.get(), other.get()), (2, 1));
    assert_eq!(one.poll(&waker, above(2)), task::Poll::Ready(Err(Closed)));
    assert_eq!(one.poll(&waker, above(1)), task::Poll::Ready(Ok(2)));
}

#[test]
fn a_panic_in_a_write_still_wakes() {
    let channel = Channel::new(0);
    let mut reader = channel.reader();
    let (count, waker) = Count::waker();
    assert!(reader.poll(&waker, above(0)).is_pending());
    let write = || {
        channel.write(|it| {
            *it = 1;
            panic!("on purpose");
        })
    };
    assert!(catch_unwind(AssertUnwindSafe(write)).is_err());
    assert_eq!(count.get(), 1);
    assert_eq!(reader.poll(&waker, above(0)), task::Poll::Ready(Ok(1)));
}

/// A waker that uses the channel which woke it.
#[test]
fn a_waker_may_call_back_in() {
    struct Again(Arc<Channel<u32>>, AtomicBool);

    impl Wake for Again {
        fn wake(self: Arc<Self>) {
            if !self.1.swap(true, Ordering::SeqCst) {
                self.0.write(|it| *it += 1).expect("open");
            }
        }
    }

    let channel = Arc::new(Channel::new(0));
    let mut reader = channel.reader();
    let waker = Waker::from(Arc::new(Again(channel.clone(), AtomicBool::new(false))));
    assert!(reader.poll(&waker, above(0)).is_pending());
    channel.write(|it| *it += 1).expect("open");
    assert_eq!(reader.poll(&waker, above(0)), task::Poll::Ready(Ok(2)));
}

/// The new reader has the slot of the old one, but not its number.
#[test]
fn a_slot_is_used_again() {
    let channel = Channel::new(0);
    let (old, old_waker) = Count::waker();
    let mut reader = channel.reader();
    assert!(reader.poll(&old_waker, above(0)).is_pending());
    drop(reader);
    let (new, new_waker) = Count::waker();
    let mut reader = channel.reader();
    assert!(reader.poll(&new_waker, above(0)).is_pending());
    channel.write(|it| *it = 1).expect("open");
    assert_eq!((old.get(), new.get()), (0, 1));
}

#[test]
fn values_are_compared_by_what_they_do() {
    let notifier = Notifier::new();
    let Poll::Pending(wait) = notifier.poll(Key::VersionGt(0)) else {
        panic!("nothing was published")
    };
    let copy = notifier.clone();
    assert_eq!(notifier, copy);
    assert_eq!(notifier.register(1, wait), Registered::Waiting);
    assert_ne!(notifier, copy);
    assert_eq!(copy.register(1, wait), Registered::Waiting);
    assert_eq!(notifier, copy);
    copy.cancel(1);
    assert_eq!(copy.publish(|_| panic!("nobody waits")), Ok(1));
    assert_ne!(notifier, copy);
}

#[test]
#[cfg_attr(target_family = "wasm", ignore = "it has no threads")]
fn no_reader_on_a_thread_misses_the_last_value() {
    const READERS: usize = 4;
    let last = if cfg!(miri) { 20 } else { 20_000 };
    let channel = Channel::new(0);
    thread::scope(|scope| {
        for _ in 0..READERS {
            let mut reader = channel.reader();
            scope.spawn(move || {
                struct Unpark(thread::Thread);

                impl Wake for Unpark {
                    fn wake(self: Arc<Self>) {
                        self.0.unpark();
                    }
                }

                let waker = Waker::from(Arc::new(Unpark(thread::current())));
                let mut seen = 0;
                while seen < last {
                    match reader.poll(&waker, above(seen)) {
                        task::Poll::Ready(value) => seen = value.expect("it isn't closed yet"),
                        task::Poll::Pending => thread::park(),
                    }
                }
            });
        }
        for _ in 0..last {
            channel.write(|it| *it += 1).expect("open");
        }
    });
}

/// Threads share one scheduler, and run whichever task is ready. If a wake got lost, they would spin forever.
#[test]
#[cfg_attr(target_family = "wasm", ignore = "it has no threads")]
fn tasks_on_threads_pass_every_number() {
    const PRODUCERS: u64 = 3;
    const TASKS: u64 = 6;
    let pushes: u64 = if cfg!(miri) { 10 } else { 5_000 };
    let capacity = NonZeroUsize::new(2).expect("not 0");
    let (numbers, scheduler) = (Numbers::new(capacity), Scheduler::new());
    let left: Vec<AtomicU64> = (0..PRODUCERS).map(|_| AtomicU64::new(pushes)).collect();
    let (producing, running) = (AtomicU64::new(PRODUCERS), AtomicU64::new(TASKS));
    let (count, sum) = (AtomicU64::new(0), AtomicU64::new(0));
    for id in 0..TASKS {
        assert_eq!(scheduler.spawn(), Some(id));
    }

    let run = |id: u64| {
        let wake = |it| {
            scheduler.wake(it);
        };
        let wait = if let Some(left) = left.get(id as usize) {
            let number = left.load(Ordering::Relaxed);
            if number == 0 {
                if producing.fetch_sub(1, Ordering::AcqRel) == 1 {
                    numbers.close(wake);
                }
                return true;
            }
            match numbers.poll_push(number, wake) {
                Poll::Ready(pushed) => {
                    pushed.expect("only the last producer closes it");
                    left.store(number - 1, Ordering::Relaxed);
                    scheduler.wake(id);
                    return false;
                }
                Poll::Pending(wait) => wait,
            }
        } else {
            match numbers.poll_pop(wake) {
                Poll::Ready(Some(number)) => {
                    count.fetch_add(1, Ordering::Relaxed);
                    sum.fetch_add(number, Ordering::Relaxed);
                    scheduler.wake(id);
                    return false;
                }
                Poll::Ready(None) => return true,
                Poll::Pending(wait) => wait,
            }
        };
        if numbers.register(id, wait) == Registered::AlreadyMet {
            scheduler.wake(id);
        }
        false
    };
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while running.load(Ordering::Acquire) > 0 {
                    let Some(id) = scheduler.next() else {
                        thread::yield_now();
                        continue;
                    };
                    if run(id) {
                        scheduler.finish(id);
                        running.fetch_sub(1, Ordering::AcqRel);
                    } else {
                        scheduler.park(id);
                    }
                }
            });
        }
    });
    let total = PRODUCERS * pushes;
    assert_eq!(count.into_inner(), total);
    assert_eq!(sum.into_inner(), total * (pushes + 1) / 2);
}
