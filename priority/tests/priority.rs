//! What a caller sees of the lock, the handles and the wakers. `just parity moq_priority` compares the ranks with moq's.

use rattle_priority::{Order, Priority, PriorityHandle, PriorityQueue};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Wake, Waker};

/// The places of the sorted list. All others share the last rank.
const PLACES: u64 = 255;

#[derive(Default)]
struct Count(AtomicUsize);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

impl Count {
    fn get(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
}

fn waiter(wake: &Arc<Count>) -> kio::Waiter {
    kio::Waiter::new(Waker::from(wake.clone()))
}

fn group(group: u64) -> Priority {
    Priority::new(0, 0, group)
}

#[test]
fn wakes_whoever_moved_once_and_nobody_else() {
    let queue = PriorityQueue::default();
    let mut streams: Vec<_> = (0..64)
        .map(|it| {
            let (mut handle, wake) = (queue.insert(group(it)), Arc::<Count>::default());
            handle.watch(&waiter(&wake));
            (handle, wake)
        })
        .collect();
    let counts = |streams: &[(PriorityHandle, Arc<Count>)]| -> Vec<usize> {
        streams.iter().map(|it| it.1.get()).collect()
    };
    // Each new one went ahead of those before it.
    assert!(counts(&streams)[..63].iter().all(|it| *it == 1));

    for (handle, wake) in &mut streams {
        assert!(handle.poll_next(&waiter(wake)).is_ready() || handle.current() == 0);
    }
    let before = counts(&streams);
    let _last = queue.insert(Priority::new(-1, 0, 0));
    assert_eq!(counts(&streams), before);
    let first = queue.insert(Priority::new(1, 0, 0));
    let after = counts(&streams);
    assert!(before.iter().zip(&after).all(|(was, is)| was + 1 == *is));
    // Nobody is parked now, so nobody is woken.
    drop(first);
    assert_eq!(counts(&streams), after);
}

#[test]
fn a_number_that_is_used_again_has_nobody_parked() {
    let queue = PriorityQueue::default();
    let mut keeps = queue.insert(group(9));
    let mut gone = queue.insert(group(1));
    let wake = Arc::<Count>::default();
    gone.watch(&waiter(&wake));
    drop(gone);
    assert_eq!(Arc::strong_count(&wake), 1, "its waker went with it");
    let again = queue.insert(group(1));
    let _ahead = queue.insert(group(5));
    drop(again);
    assert_eq!(wake.get(), 0);
    assert_eq!(keeps.current(), 0);
}

#[test]
fn the_last_waiter_is_the_one_that_is_woken() {
    let queue = PriorityQueue::default();
    let mut handle = queue.insert(group(0));
    let (one, other) = (Arc::<Count>::default(), Arc::<Count>::default());
    handle.watch(&waiter(&one));
    handle.watch(&waiter(&other));
    assert_eq!(Arc::strong_count(&one), 1);
    let _first = queue.insert(group(1));
    assert_eq!((one.get(), other.get()), (0, 1));
}

#[test]
fn steer_gives_the_new_rank_and_does_nothing_twice() {
    let queue = PriorityQueue::default();
    let mut high = queue.insert(group(2));
    let mut low = queue.insert(group(1));
    let wake = Arc::<Count>::default();
    high.watch(&waiter(&wake));
    assert_eq!(low.steer(1, Order::Descending), 0);
    assert_eq!(wake.get(), 1);
    assert_eq!(high.poll_next(&waiter(&wake)), Poll::Ready(1));
    assert_eq!(low.steer(1, Order::Descending), 0);
    assert_eq!(wake.get(), 1);
    assert_eq!((low.send_order(), high.send_order()), (255, 254));
}

#[test]
fn what_overflows_moves_up_when_a_place_is_free() {
    let queue = PriorityQueue::default();
    let mut placed: Vec<_> = (0..PLACES).map(|it| queue.insert(group(it + 9))).collect();
    let mut over = queue.insert(group(0));
    let wake = Arc::<Count>::default();
    assert_eq!(over.watch(&waiter(&wake)), u8::MAX);
    placed.pop();
    assert_eq!(wake.get(), 1);
    assert_eq!(over.current(), 254);
}

/// A task that the wake polls at once, as some executors do.
struct Inline {
    task: Mutex<Option<PriorityHandle>>,
    polls: AtomicUsize,
}

impl Wake for Inline {
    fn wake(self: Arc<Self>) {
        self.polls.fetch_add(1, Ordering::Relaxed);
        let waiter = kio::Waiter::new(Waker::from(self.clone()));
        if let Ok(mut task) = self.task.try_lock()
            && let Some(handle) = task.as_mut()
        {
            while handle.poll_next(&waiter).is_ready() {}
        }
    }
}

#[test]
fn a_waker_may_use_the_queue() {
    let queue = PriorityQueue::default();
    let inline = Arc::new(Inline {
        task: Mutex::new(Some(queue.insert(group(0)))),
        polls: AtomicUsize::new(0),
    });
    Wake::wake(inline.clone());
    for ahead in 1..=3 {
        drop(queue.insert(group(ahead)));
    }
    // Each came and went.
    assert_eq!(inline.polls.load(Ordering::Relaxed), 7);
    inline.task.lock().expect("no panic").take();
}

/// Its last drop uses the queue too, which locks once more.
#[expect(dead_code, reason = "only its drop does something")]
struct Holds(Mutex<Option<PriorityHandle>>);

#[expect(
    clippy::manual_noop_waker,
    reason = "what counts is what it holds, which goes with it"
)]
impl Wake for Holds {
    fn wake(self: Arc<Self>) {}
}

#[test]
fn a_waker_that_goes_may_have_a_handle() {
    let queue = PriorityQueue::default();
    let mut handle = queue.insert(group(0));
    for next in [1, 2] {
        let holds = Arc::new(Holds(Mutex::new(Some(queue.insert(group(next))))));
        handle.watch(&kio::Waiter::new(Waker::from(holds)));
    }
    drop(handle);
    assert_eq!(queue.insert(group(0)).current(), 0);
}

struct Panics;

impl Wake for Panics {
    fn wake(self: Arc<Self>) {
        panic!("the executor's");
    }
}

#[test]
#[cfg_attr(target_family = "wasm", ignore = "it can't unwind")]
fn a_waker_that_panics_leaves_no_stream_behind() {
    let queue = PriorityQueue::default();
    let mut first = queue.insert(group(1));
    first.watch(&kio::Waiter::new(Waker::from(Arc::new(Panics))));
    let insert = std::panic::AssertUnwindSafe(|| drop(queue.insert(group(2))));
    assert!(std::panic::catch_unwind(insert).is_err());
    assert_eq!(first.current(), 0);
}

#[test]
#[cfg_attr(target_family = "wasm", ignore = "it has no threads")]
fn threads_share_a_queue() {
    let queue = PriorityQueue::default();
    std::thread::scope(|scope| {
        for thread in 0..4 {
            let queue = queue.clone();
            scope.spawn(move || {
                let wake = Arc::<Count>::default();
                let mut open = Vec::new();
                for step in 0..if cfg!(miri) { 40 } else { 400 } {
                    let mut handle = queue.insert(Priority::new(thread, thread as u64, step));
                    handle.watch(&waiter(&wake));
                    open.push(handle);
                    if step % 3 == 0 {
                        open.swap_remove(step as usize % open.len());
                    }
                    if let Some(first) = open.first_mut() {
                        first.steer((step % 5) as i8, Order::Ascending);
                    }
                }
            });
        }
    });
    // All of them left.
    let mut only = queue.insert(group(0));
    assert_eq!(only.current(), 0);
    let mut next = queue.insert(Priority::new(-1, 0, 0));
    assert_eq!(next.current(), 1);
}
