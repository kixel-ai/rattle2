//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

use wait::{Notifier, Numbers, Scheduler, Snapshot, WaitKey};

fn agrees(function: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/wait/mir/cases.txt");
    let answers = include_str!("../../../rattle/wait/mir/wait_cases.txt");
    assert_eq!(cases.lines().count(), 203);
    assert_eq!(answers.lines().count(), 203);
    for (case, answer) in cases.lines().zip(answers.lines()) {
        // Miri would take hours for the long ones.
        if cfg!(miri) && case.len() > 2 * 24 {
            continue;
        }
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(function(&bytes).to_string(), answer, "{case}");
    }
}

#[test]
fn wait_cases() {
    agrees(wait::wait_cases);
}

fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(0x100000001b3)
}

fn fold_all(hash: u64, snapshot: &Snapshot) -> u64 {
    snapshot.words().iter().copied().fold(hash, fold)
}

fn key(number: u64) -> WaitKey {
    match number % 4 {
        0 => WaitKey::closed(),
        1 => WaitKey::version_gt(number / 4),
        2 => WaitKey::at_least(number / 4),
        _ => WaitKey::room_for(number / 4),
    }
}

/// What `wait_cases` does in Rattle, but each call crosses from safe Rust, and each wake calls back into it.
fn from_safe_rust(bytes: &[u8]) -> u64 {
    let mut notifier = Notifier::new();
    let mut numbers = Numbers::new(bytes.len() % 3 + 1).expect("not 0");
    let mut scheduler = Scheduler::new();
    let mut hash: u64 = 0xcbf29ce484222325;
    for it in bytes {
        let number = u64::from(it / 15);
        let mut woken = 0;
        let mut wake = |waker: u64| {
            woken = fold(woken, waker + 1);
            numbers.cancel(waker);
            if scheduler.wake(waker) {
                woken = fold(woken, 1);
            }
        };
        let answer = match it % 15 {
            0 => match notifier.poll(key(number)) {
                Some(state) => state.version() * 2 + u64::from(state.is_closed()),
                None => 1000,
            },
            1 | 2 => notifier.register(number, key(number)).into(),
            3 => notifier.publish(&mut wake).unwrap_or(1000),
            4 => {
                notifier.cancel(number);
                0
            }
            5 if number > 15 => {
                notifier.close(&mut wake);
                0
            }
            5 | 6 => match numbers.poll_push(number, &mut wake) {
                Some(Ok(())) => 0,
                Some(Err(())) => 1,
                None => 2,
            },
            7 | 8 => match numbers.poll_pop(&mut wake) {
                Some(Some(number)) => number,
                Some(None) => 1000,
                None => 1001,
            },
            9 => numbers.register(number, key(number)).into(),
            10 if number > 15 => {
                numbers.close(&mut wake);
                0
            }
            10 => scheduler.spawn().unwrap_or(1000),
            11 => scheduler.next().unwrap_or(1000),
            12 => scheduler.park(number % 4).into(),
            13 => {
                scheduler.finish(number % 4 + ((number / 8) << 32));
                0
            }
            _ => {
                notifier = notifier.copy();
                numbers = numbers.copy();
                scheduler = scheduler.copy();
                0
            }
        };
        hash = fold(fold(hash, woken), answer);
        hash = fold_all(hash, &notifier.snapshot());
        hash = fold_all(hash, &numbers.snapshot());
        hash = fold_all(hash, &scheduler.snapshot());
    }
    hash
}

#[test]
fn wait_cases_from_safe_rust() {
    agrees(from_safe_rust);
}
