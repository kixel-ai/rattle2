//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

use fanout::{Log, Polled, Publisher, Refused, Subscription};

fn agrees(function: fn(&[u8]) -> u64) {
    let cases = include_str!("../../../rattle/fanout/mir/cases.txt");
    let answers = include_str!("../../../rattle/fanout/mir/fanout_cases.txt");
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
fn fanout_cases() {
    agrees(fanout::fanout_cases);
}

fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(0x100000001b3)
}

fn read(reader: &mut Subscription, now: u64, seen: u64) -> u64 {
    match reader.poll(now) {
        Polled::Message(it) => {
            let stamp = [it.seq(), it.group(), it.route(), it.time()];
            let seen = stamp.into_iter().fold(seen, fold);
            it.payload().iter().copied().map(u64::from).fold(seen, fold)
        }
        Polled::Empty => fold(seen, 1000),
        Polled::Closed => fold(seen, 1001),
    }
}

/// What `fanout_cases` does in Rattle, but each call crosses from safe Rust, and each wake calls back into it.
fn from_safe_rust(bytes: &[u8]) -> u64 {
    let capacity = [1, 3, 40, 70][bytes.len() % 4];
    let mut publisher = Publisher::new(capacity, 40).expect("not 0");
    let log: Log = publisher.log();
    let alarm = log.alarm(7);
    let mut readers: Vec<Subscription> = Vec::new();
    let mut hash: u64 = 0xcbf29ce484222325;
    let (mut now, mut group) = (0_u64, 0_u64);
    for &it in bytes {
        let number = u64::from(it / 16);
        let mut woken = 0;
        let mut wake = |worker: u64| woken = fold(woken, worker);
        let answer = match it % 16 {
            kind @ 0..=5 => {
                now += number % 4;
                let route = publisher.route();
                let (route, of) = match kind {
                    0 => (route.wrapping_sub(1), group),
                    1 => (route, group.saturating_sub(number)),
                    _ => (route, group + number / 4),
                };
                match publisher.publish(route, of, now, vec![it, kind], &mut wake) {
                    Ok(seq) => {
                        group = of + 1;
                        seq
                    }
                    Err(Refused::Stale) => 1000,
                    Err(Refused::Repeated) => 1001,
                    Err(Refused::Shut) => 1002,
                    Err(Refused::Exhausted) => 1003,
                }
            }
            6 | 7 => {
                let mut last = 0;
                for _ in 0..number * 3 {
                    let route = publisher.route();
                    if let Ok(seq) = publisher.publish(route, group, now, Vec::new(), &mut wake) {
                        group += 1;
                        last = seq;
                    }
                }
                last
            }
            8 => {
                group = 0;
                publisher.switch().unwrap_or(1000)
            }
            9 => {
                now += number * 4;
                publisher.expire(now);
                now
            }
            10 | 11 => {
                readers.push(match number % 2 {
                    0 => log.subscribe(),
                    _ => log.share().subscribe_live(),
                });
                if readers.len() > 4 {
                    readers.swap_remove((number % 4) as usize);
                }
                readers.len() as u64
            }
            12 if number == 15 => {
                publisher.close(&mut wake);
                0
            }
            12 => alarm.take().into(),
            _ => match readers.pop() {
                Some(mut reader) => {
                    let seen = (0..=number).fold(0, |seen, _| read(&mut reader, now, seen));
                    let seen = fold(fold(seen, reader.missed()), reader.expired());
                    readers.insert(0, reader);
                    seen
                }
                None => 0,
            },
        };
        hash = fold(fold(hash, woken), answer);
    }
    hash
}

#[test]
fn fanout_cases_from_safe_rust() {
    agrees(from_safe_rust);
}
