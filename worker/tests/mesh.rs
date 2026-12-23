//! Two or three workers on one thread, so each step is known.

use rattle_worker::{Config, Reader, Worker, mesh};

fn workers(count: u32, depth: u32, room: usize) -> Vec<Worker> {
    let mut config = Config::default();
    config.depth = depth;
    config.slab = 256;
    config.room = room;
    let mut all = mesh(count, config);
    for it in &mut all {
        assert_eq!(it.engine.track(0), Some(0));
    }
    all
}

fn settle(all: &mut [Worker]) {
    while all.iter_mut().map(Worker::pump).filter(|it| *it).count() > 0 {}
}

/// Takes all that the readers of a worker can have.
fn drain(worker: &mut Worker) -> Vec<(u64, Vec<u8>)> {
    let mut all = Vec::new();
    while let Some(reader) = worker.engine.poll() {
        let sequence = worker.engine.sequence(reader).expect("a group");
        all.push((
            sequence,
            worker.engine.bytes(reader).expect("its bytes").to_vec(),
        ));
        assert!(worker.engine.done(reader));
    }
    all
}

fn publish(worker: &mut Worker, count: u8) {
    for it in 0..count {
        assert!(worker.engine.publish(0, &[it; 3]).is_some());
    }
}

fn sequences(all: Vec<(u64, Vec<u8>)>) -> Vec<u64> {
    all.into_iter().map(|it| it.0).collect()
}

fn open(worker: &mut Worker) -> Reader {
    worker.engine.open(0).expect("a reader")
}

#[test]
fn a_late_reader_starts_at_the_newest() {
    let mut all = workers(2, 8, 8);
    publish(&mut all[0], 5);
    let local = open(&mut all[0]);
    let remote = open(&mut all[1]);
    settle(&mut all);
    for it in &mut all {
        assert_eq!(drain(it), [(4, vec![4; 3])]);
    }
    assert_eq!(all[0].engine.lost(local), Some(0));
    assert_eq!(all[1].engine.lost(remote), Some(0));
    assert_eq!(all[1].engine.publish(0, b"not mine"), None);
}

/// Nobody waits for a slow worker, which then loses the oldest groups and counts them.
#[test]
fn a_full_queue_drops_the_oldest() {
    let mut all = workers(2, 4, 2);
    let reader = open(&mut all[1]);
    settle(&mut all);
    // The other worker doesn't take anything, so 2 are in the queue, and of the rest 4 are left.
    for _ in 0..10 {
        publish(&mut all[0], 1);
        all[0].pump();
    }
    settle(&mut all);
    assert_eq!(sequences(drain(&mut all[1])), [6, 7, 8, 9]);
    assert_eq!(all[1].engine.taken(reader), Some(4));
    // The first two did arrive, but were overwritten there.
    assert_eq!(all[1].engine.lost(reader), Some(6));
}

#[test]
fn a_reader_counts_what_it_lost() {
    let mut all = workers(1, 4, 2);
    let reader = open(&mut all[0]);
    publish(&mut all[0], 1);
    let held = all[0].engine.poll().expect("the first group");
    publish(&mut all[0], 10);
    // It is gone from the track, but not from who sends it.
    assert_eq!(all[0].engine.bytes(held), Some(&[0; 3][..]));
    assert!(all[0].engine.done(held));
    assert_eq!(sequences(drain(&mut all[0])), [7, 8, 9, 10]);
    assert_eq!(all[0].engine.lost(reader), Some(6));
    assert_eq!(all[0].engine.taken(reader), Some(5));
}

#[test]
fn a_switch_loses_nothing() {
    let mut all = workers(3, 16, 2);
    for it in &mut all {
        open(it);
    }
    settle(&mut all);
    publish(&mut all[0], 5);
    // Four of those have yet to leave when the track moves.
    assert!(all[0].engine.switch(0, 1));
    assert_eq!(all[0].engine.publish(0, b"not mine now"), None);
    assert_eq!(all[1].engine.publish(0, b"not mine yet"), None);
    settle(&mut all);
    publish(&mut all[1], 3);
    settle(&mut all);
    for it in &mut all {
        assert_eq!(sequences(drain(it)), [0, 1, 2, 3, 4, 5, 6, 7]);
    }
}

#[test]
fn an_eviction_reaches_every_worker() {
    let mut all = workers(2, 16, 8);
    let readers: Vec<Reader> = all.iter_mut().map(open).collect();
    settle(&mut all);
    publish(&mut all[0], 6);
    settle(&mut all);
    assert!(!all[1].engine.evict(0, 4));
    assert!(all[0].engine.evict(0, 4));
    settle(&mut all);
    for (it, reader) in all.iter_mut().zip(readers) {
        let newest = drain(it).pop().expect("a group");
        assert_eq!(newest, (5, vec![5; 3]));
        assert_eq!(
            it.engine
                .taken(reader)
                .zip(it.engine.lost(reader))
                .map(|(a, b)| a + b),
            Some(6)
        );
    }
}

/// A closed reader's bytes are given back, and its number isn't another's.
#[test]
fn a_closed_reader_is_gone() {
    let mut all = workers(2, 2, 8);
    for _ in 0..1000 {
        let one = open(&mut all[1]);
        let two = open(&mut all[1]);
        settle(&mut all);
        publish(&mut all[0], 1);
        settle(&mut all);
        let sending = all[1].engine.poll().expect("a group");
        assert!(all[1].engine.close(one));
        assert!(!all[1].engine.close(one));
        assert!(all[1].engine.close(two));
        assert_eq!(all[1].engine.bytes(sending), None);
        assert_eq!(all[1].engine.poll().map(|_| ()), None);
        settle(&mut all);
        // Nobody reads there, so no group goes there.
        publish(&mut all[0], 1);
        assert!(!all[0].pump());
    }
    assert!(all[1].engine.allocated() <= 3 * 256);
}

#[test]
fn a_reader_that_comes_back_starts_at_the_newest() {
    let mut all = workers(2, 8, 8);
    let first = open(&mut all[1]);
    settle(&mut all);
    publish(&mut all[0], 1);
    settle(&mut all);
    assert_eq!(sequences(drain(&mut all[1])), [0]);
    assert!(all[1].engine.close(first));
    // The source publishes more before it hears that nobody reads here, and more after that.
    publish(&mut all[0], 1);
    let mut bytes = Vec::new();
    let late = all[0].engine.send(1, &mut bytes).expect("a group");
    settle(&mut all);
    all[1].engine.receive(0, late, &bytes);
    publish(&mut all[0], 20);
    settle(&mut all);
    let second = open(&mut all[1]);
    settle(&mut all);
    assert_eq!(sequences(drain(&mut all[1])), [21]);
    assert_eq!(all[1].engine.lost(second), Some(0));
}

#[test]
fn a_reader_starts_at_the_newest_where_a_track_was() {
    let mut all = workers(2, 8, 8);
    publish(&mut all[0], 3);
    assert!(all[0].engine.switch(0, 1));
    settle(&mut all);
    publish(&mut all[1], 20);
    settle(&mut all);
    let reader = open(&mut all[0]);
    settle(&mut all);
    assert_eq!(sequences(drain(&mut all[0])), [22]);
    assert_eq!(all[0].engine.lost(reader), Some(0));
}
