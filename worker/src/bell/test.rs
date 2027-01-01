use super::Bell;
use std::sync::{Barrier, PoisonError};
use std::thread;
use std::time::Duration;

#[test]
fn a_ring_targets_the_current_waiter() {
    let bell = Bell::default();
    bell.sleep(Duration::ZERO, || true);
    let registered = Barrier::new(2);
    thread::scope(|scope| {
        scope.spawn(|| {
            registered.wait();
            bell.ring();
        });
        scope.spawn(|| {
            bell.sleep(Duration::from_secs(30), || {
                // Check the target after registration, even if park returns spuriously.
                let target = bell
                    .sleeper
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .as_ref()
                    .map(thread::Thread::id);
                registered.wait();
                assert_eq!(target, Some(thread::current().id()));
                true
            });
        });
    });
}
