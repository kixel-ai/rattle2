//! What safe Rust can do with the crate, beyond what the interpreter's cases reach.

use boundary::{Column, count_if, deposit, first_digit, mask, remaining, reverse};
use std::thread;

#[test]
fn an_invariant_holds_of_every_value() {
    for number in (0..20).chain([u32::MAX]) {
        match Column::try_from(number) {
            Ok(column) => {
                assert!(number < 8);
                assert_eq!(mask(column), 1 << number);
                assert_eq!(u32::from(column), number);
            }
            Err(()) => assert!(number >= 8),
        }
    }
}

#[test]
fn borrows_cross_both_ways() {
    for len in 0..70u8 {
        let mut bytes: Vec<u8> = (0..len).collect();
        reverse(&mut bytes);
        assert!(bytes.iter().copied().eq((0..len).rev()));
    }
    assert_eq!(first_digit("é, ٣ and 7"), Some(7));
    assert_eq!(first_digit("é"), None);
    assert_eq!(first_digit(""), None);
}

#[test]
fn a_callback_keeps_its_state() {
    let mut seen = String::new();
    let count = count_if(b"rattle", &mut |it| {
        seen.push(char::from(it));
        it == b't'
    });
    assert_eq!((count, seen.as_str()), (2, "rattle"));

    // One callback may call the crate again.
    let inner = count_if(b"abc", &mut |it| {
        count_if(b"aab", &mut |other| it == other) == 1
    });
    assert_eq!(inner, 1);
}

#[test]
fn time_stops_at_the_ends_of_the_clock() {
    const NUMBERS: [u64; 5] = [0, 1, 1_000_000_007, u64::MAX - 1, u64::MAX];
    for now in NUMBERS {
        for start in NUMBERS {
            for timeout in NUMBERS {
                let expected = start.saturating_add(timeout).saturating_sub(now);
                assert_eq!(remaining(now, start, timeout), expected);
            }
        }
    }
}

/// The lock and its `Vec` are Rattle's own, and every thread here is Rust's.
#[test]
#[cfg_attr(target_family = "wasm", ignore = "it has no threads")]
fn threads_share_a_lock() {
    const THREADS: u64 = 8;
    let deposits: u64 = if cfg!(miri) { 5 } else { 300 };
    thread::scope(|scope| {
        for thread in 0..THREADS {
            scope.spawn(move || {
                let mut last = 0;
                for it in 0..deposits {
                    let total = deposit(thread * deposits + it);
                    assert!(total >= last, "another thread's deposit is lost");
                    last = total;
                }
            });
        }
    });
    let all = THREADS * deposits;
    assert_eq!(deposit(0), all * (all - 1) / 2);
}
