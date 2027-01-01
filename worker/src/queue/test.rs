#![expect(clippy::indexing_slicing, reason = "tests")]

use super::queue;
use std::collections::VecDeque;

#[test]
fn queue_is_bounded() {
    let (mut sender, mut receiver) = queue::<u64>(3);
    let push = |it: &mut u64, value| {
        *it = value;
        true
    };
    // It rounds up.
    for value in 0..4 {
        assert!(sender.push_with(|it| push(it, value)));
    }
    assert!(!sender.has_room());
    assert!(!sender.push_with(|_| unreachable!("it is full")));
    assert_eq!(receiver.pop_with(|it| *it), Some(0));
    // What isn't sent leaves its slot free.
    assert!(!sender.push_with(|_| false));
    assert!(sender.push_with(|it| push(it, 4)));
    for value in 1..5 {
        assert_eq!(receiver.pop_with(|it| *it), Some(value));
    }
    assert!(receiver.is_empty());
}

/// Against a `VecDeque`, with every mix of the two ends.
#[test]
fn queue_keeps_order() {
    let mut state = 1_u32;
    for room in [1, 2, 8] {
        let (mut sender, mut receiver) = queue::<Vec<u8>>(room);
        let mut model = VecDeque::new();
        for step in 0..500_u32 {
            state = state.wrapping_mul(0x915f_77f5).wrapping_add(1);
            if state >> 31 == 0 {
                let bytes = step.to_le_bytes()[..(state >> 29) as usize].to_vec();
                let is_sent = sender.push_with(|it| {
                    it.clone_from(&bytes);
                    true
                });
                assert_eq!(is_sent, model.len() < room);
                if is_sent {
                    model.push_back(bytes);
                }
            } else {
                assert_eq!(receiver.pop_with(|it| it.clone()), model.pop_front());
            }
        }
    }
}

#[test]
fn queue_between_threads() {
    let count = if cfg!(miri) { 200 } else { 100_000 };
    let (mut sender, mut receiver) = queue::<Vec<u64>>(4);
    std::thread::scope(|scope| {
        scope.spawn(move || {
            for value in 0..count {
                while !sender.push_with(|it| {
                    it.clear();
                    it.extend([value, value * 3]);
                    true
                }) {
                    std::thread::yield_now();
                }
            }
        });
        for value in 0..count {
            let found = loop {
                match receiver.pop_with(|it| it.clone()) {
                    Some(found) => break found,
                    None => std::thread::yield_now(),
                }
            };
            assert_eq!(found, [value, value * 3]);
        }
    });
}

#[test]
fn oversized_rooms_are_capped() {
    for room in [usize::MAX >> 1, usize::MAX] {
        let (sender, _) = queue::<u8>(room);
        assert_eq!(sender.ring.slots.len(), 65_536);
    }
}
