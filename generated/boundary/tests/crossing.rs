//! Enums, slices of `Copy` types and `Vec<u8>`, which safe Rust makes, changes and drops itself.

use boundary::{
    Acked, Column, Event, Journal, Only, Part, Refused, Signal, after, after_mut, cut, decode,
    encode, extended, halve, hash, mask, part, swapped, turned, unused, weight,
};

fn number(bytes: &[u8]) -> u64 {
    let all = bytes.iter().take(8);
    all.fold(0, |number, &it| (number << 8) | u64::from(it))
}

fn signal_number(signal: &Signal) -> u64 {
    let mut bytes = Vec::new();
    encode(*signal, &mut bytes);
    assert_eq!(bytes, encoded(*signal), "MIR takes another signal");
    hash(&bytes)
        .wrapping_mul(31)
        .wrapping_add(signal.size() as u64)
}

/// `encode`, but Rust reads the enum.
fn encoded(signal: Signal) -> Vec<u8> {
    let near = |it: Option<Column>| it.map_or(0, mask);
    match signal {
        Signal::Idle => vec![0],
        Signal::Level(level) => [&[1], &level.to_le_bytes()[..]].concat(),
        Signal::Span { start, len } => {
            [&[2], &start.to_le_bytes()[..], &len.to_le_bytes()].concat()
        }
        Signal::At(column) => vec![3, mask(column)],
        Signal::Near(column, is_near) => vec![4, near(column), is_near.into()],
        Signal::Wide(number) => [&[5], &number.to_le_bytes()[..]].concat(),
    }
}

/// `decode`, but Rust makes the enum.
fn decoded(bytes: &[u8]) -> Result<Signal, Refused> {
    let (kind, rest) = bytes.split_first().ok_or(Refused::Short)?;
    let number = number(rest);
    let column = |number: u64| Column::try_from(number as u32);
    Ok(match kind % 8 {
        0 => Signal::Idle,
        1 => Signal::Level(number as u32),
        2 => Signal::Span {
            start: number,
            len: number as u16,
        },
        3 => Signal::At(column(number % 8).expect("it is below 8")),
        4 => Signal::Near(column(number % 16).ok(), number.is_multiple_of(2)),
        5 => Signal::Wide(u128::from(number).wrapping_mul(18446744073709551629)),
        _ => return Err(Refused::Unknown),
    })
}

fn acks_number(acks: &[Acked]) -> u64 {
    let sizes = acks.iter().map(|it| u64::from(1500 - it.size()));
    assert_eq!(unused(acks), sizes.sum::<u64>());
    acks.iter().fold(unused(acks), |number, it| {
        let own = it.packet() ^ u64::from(it.size());
        number.wrapping_mul(31).wrapping_add(own)
    })
}

/// What `crossing_cases` does in Rattle, but each value is Rust's.
fn crossing_cases(bytes: &[u8], seen: &mut [bool; 11]) -> u64 {
    let mut buffer = Vec::new();
    let mut acks = Vec::new();
    let mut event = Event::Closed;
    let mut result: u64 = 0;
    let mut rest = bytes;
    while let Some((&byte, more)) = rest.split_first() {
        seen[usize::from(byte % 11)] = true;
        let some = usize::from(byte / 11 % 4);
        let found = match byte % 11 {
            0 => {
                let (theirs, ours) = (decode(more), decoded(more));
                match (theirs, ours) {
                    (Ok(theirs), Ok(ours)) => {
                        assert_eq!(encoded(theirs), encoded(ours), "MIR gives another signal");
                        encode(ours, &mut buffer);
                        signal_number(&ours)
                    }
                    (Err(theirs), Err(ours)) => {
                        assert_eq!(theirs as u64, ours as u64);
                        theirs as u64
                    }
                    _ => panic!("only one of them refuses {more:?}"),
                }
            }
            1 => match Acked::new(number(more), u16::from(byte) * 8) {
                Some(ack) => {
                    acks.push(ack);
                    acks_number(&acks)
                }
                None => 1,
            },
            2 => {
                halve(&mut acks);
                acks_number(&acks)
            }
            3 => {
                let after = after(&acks, some);
                assert!(std::ptr::eq(after, acks.get(some..).unwrap_or(after)));
                acks_number(after)
            }
            4 => {
                halve(after_mut(&mut acks, some));
                acks_number(&acks)
            }
            5 => {
                event = turned(event);
                0
            }
            6 => weight(std::mem::replace(
                &mut event,
                Event::Data(std::mem::take(&mut buffer)),
            )),
            7 => {
                buffer = extended(buffer, more);
                hash(&buffer)
            }
            8 => match cut(&mut buffer, usize::from(byte / 11)) {
                Some(rest) => hash(&buffer).wrapping_mul(31).wrapping_add(hash(&rest)),
                None => 2,
            },
            9 => match part(more, &acks) {
                Part::Bytes(bytes) => hash(bytes),
                Part::Text(text) => hash(text.as_bytes()).wrapping_add(1),
                Part::Acks { acks } => acks_number(acks),
            },
            _ => {
                let Only::Pair(small, large) = swapped(Only::Pair(byte, number(more) as u32));
                u64::from(small) * 257 + u64::from(large)
            }
        };
        buffer.push(byte);
        result = result.wrapping_mul(31).wrapping_add(found);
        rest = more;
    }
    result
        .wrapping_mul(31)
        .wrapping_add(weight(event))
        .wrapping_add(hash(&buffer))
}

#[test]
fn crossing_values_agree_with_the_interpreter() {
    let cases = include_str!("../../../rattle/boundary/mir/cases.txt");
    let answers = include_str!("../../../rattle/boundary/mir/crossing_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    let mut seen = [false; 11];
    for (case, answer) in cases.lines().zip(answers.lines()) {
        // Miri would take hours for the long ones.
        if cfg!(miri) && case.len() > 2 * 12 {
            continue;
        }
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let found = crossing_cases(&bytes, &mut seen);
        assert_eq!(found.to_string(), answer, "{case}");
    }
    assert_eq!(seen, [true; 11], "the cases don't reach each operation");
}

#[test]
fn a_vec_crosses_without_a_copy() {
    let mut bytes = Vec::with_capacity(100);
    bytes.extend_from_slice(b"rattle");
    let block = bytes.as_ptr();
    // Both have the room that they need.
    encode(Signal::Level(7), &mut bytes);
    assert_eq!((bytes.as_ptr(), bytes.capacity()), (block, 100));
    let bytes = extended(bytes, b"!");
    assert_eq!((bytes.as_ptr(), bytes.capacity()), (block, 100));
    assert_eq!(bytes, b"rattle\x01\x07\0\0\0!");
    // An enum has the block, too. Turning it twice makes a new one.
    let Event::Data(bytes) = turned(turned(Event::Data(bytes))) else {
        panic!("it isn't bytes");
    };
    assert_eq!(bytes[bytes.len() - 12..], *b"rattle\x01\x07\0\0\0!");
}

#[test]
fn either_side_grows_and_frees_a_block() {
    // MIR has no block to start with, and then Rust grows and shrinks the one that MIR made.
    let mut bytes = Vec::new();
    for _ in 0..40 {
        encode(Signal::Wide(u128::MAX), &mut bytes);
        bytes.push(1);
    }
    assert_eq!(bytes.len(), 40 * 18);
    bytes.shrink_to_fit();
    let tail = cut(&mut bytes, 18).expect("it is longer");
    assert_eq!((bytes.len(), tail.len()), (18, 39 * 18));
    assert!(cut(&mut bytes, 19).is_none());
    // Neither has a block after this.
    assert_eq!(cut(&mut bytes, 0).map(|it| it.len()), Some(18));
    assert_eq!((bytes.len(), bytes.capacity()), (0, 0));
    assert_eq!(extended(bytes, b""), b"");
    assert_eq!(cut(&mut Vec::new(), 0), Some(Vec::new()));

    // Rust drops what an enum of MIR's holds, and MIR what one of Rust's does.
    let mut journal = Journal::new();
    journal.push(9);
    let noted = |journal| Event::Noted {
        journal,
        signal: Signal::Near(None, true),
    };
    let Event::Data(bytes) = turned(noted(journal)) else {
        panic!("it isn't bytes");
    };
    assert_eq!(bytes, [4, 0, 1, 9]);
    drop(turned(Event::Data(bytes)));
    assert_eq!(weight(noted(Journal::new())), 7 + 3);
}

#[test]
fn slices_of_a_type_with_an_invariant() {
    assert!(Acked::new(1, 1501).is_none());
    let ack = |packet, size| Acked::new(packet, size).expect("it fits");
    let mut acks = [ack(1, 1500), ack(2, 0), ack(u64::MAX, 301)];
    assert_eq!(unused(&acks), 1500 + 1199);
    halve(after_mut(&mut acks, 1));
    // Rust can move them, since each has the invariant by itself.
    acks.reverse();
    let found = acks.map(|it| (it.packet(), it.size()));
    assert_eq!(found, [(0, 150), (3, 0), (1, 1500)]);
    assert!(after(&acks, 3).is_empty() && after(&acks, 4).is_empty());
    assert!(after_mut(&mut acks, usize::MAX).is_empty() && after_mut(&mut [], 0).is_empty());

    let Part::Acks { acks: same } = part(b"", &acks) else {
        panic!("there are no bytes");
    };
    assert!(std::ptr::eq(same, &acks[..]));
    assert!(matches!(part("é".as_bytes(), &[]), Part::Text("é")));
    assert!(matches!(part(b"\xff", &[]), Part::Bytes(b"\xff")));
}

#[test]
fn a_fieldless_enum_has_its_numbers() {
    let refused = |bytes: &[u8]| decode(bytes).err().map(|it| it as u8);
    assert_eq!((refused(b""), refused(b"\x07")), (Some(3), Some(7)));
    assert_eq!(refused(b"\0"), None);
}
