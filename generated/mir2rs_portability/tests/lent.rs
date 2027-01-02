//! What a caller lends for one call, and what a result borrows beside that. Each value here is Rust's.

use mir2rs_portability::{
    Bucket, CodingUnit, Event, Header, Material, Mode, Session, Short, Side, coded, header_number,
    limit_or, material_number, submitted, turn, units_number, update_bucket, update_material,
    update_nonzero,
};
use std::num::NonZero;

fn next(number: u64, more: u64) -> u64 {
    number.wrapping_mul(31).wrapping_add(more)
}

fn bytes_number(start: u64, bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(start, |number, &it| next(number, it.into()))
}

/// `material_number`, but Rust reads it.
fn own_material_number(material: &Option<Material>) -> u64 {
    let own = material.as_ref().map_or(7, |it| {
        let start = bytes_number(it.is_even.into(), &it.salt);
        next(bytes_number(start, &it.key), it.key.len() as u64)
    });
    let block = material
        .as_ref()
        .map(|it| (it.key.as_ptr(), it.key.capacity()));
    assert_eq!(material_number(material), own, "MIR reads another one");
    let after = material
        .as_ref()
        .map(|it| (it.key.as_ptr(), it.key.capacity()));
    assert_eq!(block, after);
    own
}

/// `units_number`, but Rust reads each enum.
fn own_units_number(units: &[CodingUnit]) -> u64 {
    let own = units.iter().fold(5, |number, it| {
        let mode = match it.mode {
            Mode::Intra => 1,
            Mode::Pcm => 2,
            Mode::Inter => 3,
            Mode::Skip => 4,
        };
        let side = match it.side {
            Side::Below => 1,
            Side::Same => 2,
            Side::Above => 3,
        };
        let number = next(next(next(number, it.x.into()), mode), side);
        next(bytes_number(number, &it.modes), it.samples.into())
    });
    assert_eq!(units_number(units), own, "MIR reads other units");
    own
}

fn own_header_number(header: &Header) -> u64 {
    let mode = header.mode as u64 + 1;
    let limit = header.limit.unwrap_or(9);
    assert_eq!(limit_or(&header.limit, 9), limit);
    let start = next(mode, limit.into());
    let own = header
        .entries
        .iter()
        .fold(start, |number, &it| next(number, it.into()));
    let own = next(own, own_units_number(&header.units));
    let blocks = (header.units.as_ptr(), header.entries.as_ptr());
    assert_eq!(header_number(header), own, "MIR reads another header");
    assert_eq!(blocks, (header.units.as_ptr(), header.entries.as_ptr()));
    own
}

fn unit(x: u8, mode: Mode) -> CodingUnit {
    CodingUnit {
        x,
        mode,
        modes: [1, 2, 3, x],
        side: Side::Below,
        samples: u32::from(x) * 65537,
    }
}

/// What `lent_cases` does in Rattle, but each value is Rust's.
fn lent_cases(bytes: &[u8], seen: &mut [bool; 9]) -> u64 {
    let mut session = Session::seeded(&[3; 32]);
    let mut out = Vec::new();
    let mut material: Option<Material> = None;
    let mut latest: Option<u64> = None;
    let mut nonzero: Option<NonZero<u64>> = None;
    let mut bucket: Option<Bucket> = None;
    let mut header = Header {
        mode: Mode::Intra,
        limit: None,
        units: Vec::new(),
        entries: Vec::new(),
    };
    let mut result = 0;
    let mut rest = bytes;
    while let Some((&byte, more)) = rest.split_first() {
        seen[usize::from(byte % 9)] = true;
        let found = match byte % 9 {
            0 => {
                let before = out.len();
                match session.receive(more, &mut out) {
                    Ok(Event::Idle) => 1,
                    Ok(Event::Data(body)) => {
                        // It is the caller's, and the reply has the same bytes elsewhere.
                        assert!(std::ptr::eq(body, &more[1..][..body.len()]));
                        assert_eq!(out[before + 1..], *body);
                        bytes_number(2, body)
                    }
                    Err(Short(missing)) => 1000 + u64::from(missing),
                }
            }
            1 => {
                let found = update_material(&mut material, byte);
                assert_eq!(found, own_material_number(&material));
                found
            }
            2 => {
                let all = [Mode::Intra, Mode::Pcm, Mode::Inter, Mode::Skip];
                header
                    .units
                    .push(unit(byte, all[usize::from(byte / 9 % 4)]));
                own_units_number(&header.units)
            }
            3 => {
                turn(&mut header.units);
                let units = &header.units;
                let first = units.iter().position(|it| !matches!(it.mode, Mode::Skip));
                let own = &units[first.unwrap_or(units.len())..];
                let found = coded(units);
                assert_eq!(found.len(), own.len());
                assert!(own.is_empty() || std::ptr::eq(found, own));
                own_units_number(found)
            }
            4 => {
                header.limit = (byte > 100).then_some(byte.into());
                header.entries.push(u32::from(byte) * 65537);
                own_header_number(&header)
            }
            5 => {
                let found = update_material(&mut material, 0);
                assert!(material.is_none());
                assert_eq!(found, 0);
                found
            }
            6 => {
                let time = u64::from(byte / 9);
                let keyframe = byte % 2 == 0;
                let expected_restarted = match latest {
                    Some(last) if time < last => {
                        if keyframe {
                            true
                        } else {
                            false
                        }
                    }
                    _ => false,
                };
                let expected_latest = match latest {
                    Some(last) if time < last && !keyframe => Some(last),
                    _ => Some(time),
                };
                let restarted = submitted(&mut latest, time, keyframe);
                assert_eq!(restarted, expected_restarted);
                assert_eq!(latest, expected_latest);
                let current = latest.map_or(0, |v| v.wrapping_add(1));
                next(current, restarted.into())
            }
            7 => {
                let value = u64::from(byte / 9 % 4);
                let expected_had = nonzero.is_some();
                let had = update_nonzero(&mut nonzero, value);
                assert_eq!(had, expected_had);
                assert_eq!(nonzero, NonZero::new(value));
                let current = nonzero.map_or(0, NonZero::get);
                next(current, had.into())
            }
            _ => update_bucket(&mut bucket, byte / 9),
        };
        result = next(result, found);
        rest = more;
    }
    let tail = bucket
        .as_ref()
        .map_or(0, |it| next(it.total(), it.len() as u64));
    let tail = next(tail, latest.map_or(0, |v| v.wrapping_add(1)));
    let tail = next(tail, nonzero.map_or(0, NonZero::get));
    let end = bytes_number(own_header_number(&header), &out);
    next(next(next(result, session.count()), tail), end)
}

#[test]
fn lent_values_agree_with_the_interpreter() {
    let cases = include_str!("../../../rattle/mir2rs_portability/mir/cases.txt");
    let mut seen = [false; 9];
    for case in record::cases(cases, "lent_cases") {
        let found = lent_cases(&case.input, &mut seen);
        assert_eq!(found.to_string(), case.answer, "{}", case.line);
    }
    assert_eq!(seen, [true; 9], "the cases don't reach each operation");
}

/// The result only keeps the message, so the caller can change the reply and the session while it has it.
#[test]
fn an_event_outlives_the_loan_of_the_reply() {
    let message = [3, 7, 8, 9, 10];
    let mut session = Session::seeded(&[0; 32]);
    let mut out = Vec::with_capacity(1);
    let first = session.receive(&message, &mut out);
    out.push(1);
    let second = session.receive(&message[4..], &mut out);
    drop(session);
    assert_eq!(out, [3, 7, 8, 9, 1]);
    drop(out);
    assert!(matches!(first, Ok(Event::Data(it)) if std::ptr::eq(it, &message[1..4])));
    assert!(matches!(second, Err(Short(10))));
}

/// Each enum is the number that MIR has, and MIR writes one where the caller has it.
#[test]
fn an_enum_of_names_is_changed_in_place() {
    assert_eq!((size_of::<Mode>(), size_of::<Side>()), (1, 2));
    assert_eq!(
        [Side::Below as i16, Side::Same as i16, Side::Above as i16],
        [-1, 0, 300]
    );
    let mut units = [unit(1, Mode::Inter), unit(2, Mode::Skip)];
    turn(&mut units);
    assert_eq!((units[0].mode, units[1].mode), (Mode::Skip, Mode::Intra));
    assert_eq!(units[0].side, Side::Same);
    assert!(std::ptr::eq(coded(&units), &units[1..]));
    turn(&mut units);
    turn(&mut units);
    assert_eq!((units[1].mode, units[1].side), (Mode::Inter, Side::Below));
    assert!(coded(&[unit(3, Mode::Skip)]).is_empty());
}

/// `&mut Option<T>` writes back on every return path, including `None`/`Some` transitions, early returns, and opaque `Drop` handles.
#[test]
fn mutable_option_round_trips_and_drops() {
    // Issue #997 timestamp restart logic: None -> Some, monotonic Some -> Some, early returns.
    let mut latest = None;
    assert!(!submitted(&mut latest, 100, false));
    assert_eq!(latest, Some(100));
    assert!(!submitted(&mut latest, 200, false));
    assert_eq!(latest, Some(200));
    // Early return without keyframe keeps the prior timestamp intact.
    assert!(!submitted(&mut latest, 150, false));
    assert_eq!(latest, Some(200));
    // Early return with keyframe restarts and writes the new timestamp back.
    assert!(submitted(&mut latest, 150, true));
    assert_eq!(latest, Some(150));

    // Niche-optimized `Option<NonZero<u64>>`: None -> None, None -> Some, Some -> Some, Some -> None.
    let mut nz = None;
    assert!(!update_nonzero(&mut nz, 0));
    assert_eq!(nz, None);
    assert!(!update_nonzero(&mut nz, 42));
    assert_eq!(nz, NonZero::new(42));
    assert!(update_nonzero(&mut nz, 99));
    assert_eq!(nz, NonZero::new(99));
    assert!(update_nonzero(&mut nz, 0));
    assert_eq!(nz, None);

    // Non-exact struct with heap `Vec<u8>`: preserves capacity on in-place push and drops cleanly on `Some -> None`.
    let mut material = Some(Material {
        salt: [1, 2, 3, 4],
        key: Vec::with_capacity(8),
        is_even: true,
    });
    let ptr = material.as_ref().unwrap().key.as_ptr();
    let expected = update_material(&mut material, 7);
    assert_eq!(expected, own_material_number(&material));
    let inner = material.as_ref().unwrap();
    assert_eq!(inner.key.as_ptr(), ptr);
    assert_eq!(inner.key, [7]);
    assert!(!inner.is_even);
    assert_eq!(update_material(&mut material, 0), 0);
    assert!(material.is_none());
    assert_ne!(update_material(&mut material, 9), 0);
    assert_eq!(material.as_ref().unwrap().key, [9]);

    // Opaque `Drop` handle owning heap memory (`Lending::Exclusive`): verifies Miri/ASan ownership & aliasing.
    let mut bucket: Option<Bucket> = None;
    assert_eq!(update_bucket(&mut bucket, 0), 0);
    assert!(bucket.is_none());
    // None -> Some
    let total = update_bucket(&mut bucket, 2);
    assert_eq!(total, bytes_number(11, &[2]));
    assert_eq!(bucket.as_ref().unwrap().len(), 1);
    // Some -> Some (in-place mutation)
    let total = update_bucket(&mut bucket, 5);
    assert_eq!(total, bytes_number(11, &[2, 5]));
    assert_eq!(bucket.as_ref().unwrap().len(), 2);
    // Some -> Some (replacement drops the old Bucket inside MIR)
    let total = update_bucket(&mut bucket, 4);
    assert_eq!(total, bytes_number(11, &[4]));
    assert_eq!(bucket.as_ref().unwrap().len(), 1);
    // Some -> None (drops Bucket inside MIR, no double-drop on Rust side)
    assert_eq!(update_bucket(&mut bucket, 3), 0);
    assert!(bucket.is_none());
    // Leave Some(Bucket) populated so Rust's own Drop runs at end of scope.
    assert_eq!(update_bucket(&mut bucket, 1), bytes_number(11, &[1]));
    assert_eq!(bucket.as_ref().unwrap().total(), bytes_number(11, &[1]));

    // Aliasing-sensitive caller: disjoint mutable borrows from an array remain intact across calls.
    let mut slots = [None, Some(500)];
    let (left, right) = slots.split_at_mut(1);
    assert!(!submitted(&mut left[0], 10, false));
    assert!(submitted(&mut right[0], 20, true));
    assert_eq!(slots, [Some(10), Some(20)]);
}
