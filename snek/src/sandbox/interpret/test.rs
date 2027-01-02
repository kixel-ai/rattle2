use super::*;
use crate::cores::{Cores, using};
use std::sync::{
    Arc, Barrier,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

#[test]
fn short_and_empty_cases_are_split_safely() {
    for input in [
        b"".as_slice(),
        b"00\n",
        b"1f\n7e\n00121c0e10\n",
        b"1f\n7e\n00121c0e10",
    ] {
        let chunks = split_cases(input);
        assert_eq!(chunks.concat(), input);
        assert!(chunks.len() <= 32);
    }
}

#[cfg(unix)]
#[test]
fn concurrent_interpreters_share_core_slots() {
    let cores = Cores::new(1).unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let active = Arc::new(AtomicUsize::new(0));
    let maximum = Arc::new(AtomicUsize::new(0));
    thread::scope(|scope| {
        for _ in 0..2 {
            let (barrier, active, maximum) = (barrier.clone(), active.clone(), maximum.clone());
            let descriptor = cores.descriptor.try_clone().unwrap();
            scope.spawn(move || {
                barrier.wait();
                using(&descriptor, || {
                    let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                    maximum.fetch_max(now, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(5));
                    active.fetch_sub(1, Ordering::SeqCst);
                    Ok::<_, anyhow::Error>(())
                })
                .unwrap();
            });
        }
    });
    assert_eq!(maximum.load(Ordering::SeqCst), 1);
}
