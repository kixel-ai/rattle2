//! Structs with nothing to hide, arrays, tuples, `String`, `Vec`, and callbacks that take and give them. Safe Rust makes,
//! reads, changes and drops each itself.

#[path = "../../oom.rs"]
pub mod oom;

use boundary::{
    Code, Column, Journal, Kind, Message, NoCode, Noisy, Sample, Scale, Shelf, Wide, add_sample,
    chosen, coded, hash, last_mut, last_shelf, mask, piped, repeat, samples_number, scaled, sent,
    sentence, shelves, turn, widest, words,
};
use std::sync::Arc;

fn number(bytes: &[u8]) -> u64 {
    let all = bytes.iter().take(8);
    all.fold(0, |number, &it| (number << 8) | u64::from(it))
}

fn next(number: u64, more: u64) -> u64 {
    number.wrapping_mul(31).wrapping_add(more)
}

/// `samples_number`, but Rust reads the fields.
fn own_samples_number(samples: &[Sample]) -> u64 {
    let own = samples.iter().fold(3, |number, it| {
        let number = next(number, it.at) ^ u64::from(it.level as u16);
        number.wrapping_mul(2).wrapping_add(it.is_last.into())
    });
    assert_eq!(samples_number(samples), own, "MIR reads other samples");
    own
}

/// `Message::number`, but Rust reads the fields.
fn message_number(message: &Message) -> u64 {
    let kind = match &message.kind {
        Kind::Plain => 1,
        Kind::Tagged(tag) => hash(tag.as_bytes()),
        Kind::Levels { levels, pair } => {
            let start = u64::from(pair.0) * 2 + u64::from(pair.1);
            levels
                .iter()
                .fold(start, |it, &level| next(it, level.into()))
        }
    };
    let mut own = next(hash(message.name.as_bytes()), hash(&message.key));
    own = next(own, hash(&message.body));
    own = next(own, own_samples_number(&message.samples));
    own = next(own, kind);
    if let Some((port, column)) = message.route {
        own = next(own.wrapping_add(port.into()), mask(column).into());
    }
    let before = message.clone_parts();
    assert_eq!(oom::counted(|| message.number()), (own, 0));
    assert_eq!(message.clone_parts(), before, "a `&` changed it");
    own
}

/// `Column` has no `PartialEq`, so neither has `Message`.
trait CloneParts {
    fn clone_parts(&self) -> (String, [u8; 4], Vec<u8>, Vec<Sample>, Kind);
}

impl CloneParts for Message {
    fn clone_parts(&self) -> (String, [u8; 4], Vec<u8>, Vec<Sample>, Kind) {
        let it = self.clone();
        (it.name, it.key, it.body, it.samples, it.kind)
    }
}

fn code_number(code: Result<Code, NoCode>) -> u64 {
    match code {
        Ok(code) => {
            let (low, more) = code.into();
            assert_eq!(more, code.gap());
            u64::from(low) * 256 + u64::from(more)
        }
        Err(NoCode::Length(len)) => len as u64 + 100000,
        Err(NoCode::Order { low, high }) => u64::from(low) * 256 + u64::from(high) + 200000,
    }
}

/// What `values_cases` does in Rattle, but each value is Rust's.
fn values_cases(bytes: &[u8], seen: &mut [bool; 13]) -> u64 {
    let mut message = Message {
        name: "start".into(),
        key: [1, 2, 3, 4],
        body: Vec::new(),
        samples: Vec::new(),
        kind: Kind::Plain,
        route: None,
    };
    let mut samples = Vec::new();
    let mut wide = Wide {
        small: 1,
        number: 5,
    };
    let mut scale = Scale(0, 1.5, [1, 2, 3]);
    let mut text = String::from("a é");
    let mut result: u64 = 0;
    let mut rest = bytes;
    while let Some((&byte, more)) = rest.split_first() {
        seen[usize::from(byte % 13)] = true;
        let found = match byte % 13 {
            0 => {
                message.push(byte);
                message_number(&message)
            }
            1 => {
                turn(&mut message.kind);
                message_number(&message)
            }
            2 => {
                let sample = Sample {
                    is_last: false,
                    at: number(more),
                    level: byte.into(),
                };
                assert_eq!(sample, Sample::new(number(more), byte.into()));
                add_sample(&mut samples, sample);
                own_samples_number(&samples)
            }
            3 => {
                if let Some(last) = last_mut(&mut samples) {
                    last.raise(byte.into());
                }
                own_samples_number(&samples)
            }
            4 => {
                wide.grow();
                let other = Wide {
                    small: byte,
                    number: number(more).into(),
                };
                let widest = widest(vec![wide, other]).expect("there are two");
                assert_eq!(widest.number, wide.number.max(other.number));
                assert_eq!(widest.low(), widest.number as u64);
                (widest.number as u64).wrapping_add(widest.small.into())
            }
            5 => {
                scale = scaled(scale);
                let bits = if scale.1.is_nan() {
                    1
                } else {
                    scale.1.to_bits()
                };
                (u64::from(scale.0) * 65536 + u64::from(scale.2[0])) ^ u64::from(bits)
            }
            6 => {
                if text.len() < 200 {
                    let twice = text.repeat(2);
                    repeat(&mut text);
                    assert_eq!(text, twice);
                }
                let words = words(&text);
                assert!(words.iter().eq(text.split(' ')));
                let count = words.len() as u64;
                hash(sentence(words).as_bytes()).wrapping_add(count)
            }
            7 => code_number(Code::try_from(more)),
            8 => code_number(Code::try_from([byte, number(more) as u8])),
            9 => {
                let mut seen: u64 = 0;
                samples = chosen(samples, &mut |mut it, (count, [again, seven])| {
                    let all = [count, again, seven].into_iter();
                    seen = next(seen, all.fold(it.at, |all, it| all ^ u64::from(it)));
                    it.at = it.at.wrapping_add(1);
                    (count % 3 != 2).then_some(it)
                });
                seen ^ own_samples_number(&samples)
            }
            10 => hash(&piped(more, &mut |mut piece| {
                if byte > 100 {
                    piece.push(byte);
                }
                piece
            })),
            11 => {
                message = sent(message, &|message, column| {
                    if byte <= 100 {
                        return Err("refused".into());
                    }
                    let (name, body, kind) = message.into_parts();
                    Ok(Message {
                        name,
                        key: [mask(column); 4],
                        body,
                        samples: Vec::new(),
                        kind,
                        route: None,
                    })
                });
                message_number(&message)
            }
            _ => {
                let (sum, text, written) = coded(more, message.key, usize::from(byte) * 3);
                let written = match written {
                    Ok(it) => it,
                    Err(it) => it + 5000,
                };
                next(sum.into(), hash(&text)).wrapping_add(written as u64)
            }
        };
        result = next(result, found);
        rest = more;
    }
    let mut shelf = Shelf {
        journal: Journal::new(),
        column: Column::try_from(2).expect("it is below 8"),
    };
    let len = shelf.note(9).bytes().len() as u64;
    let noisy = Noisy::new(len).amount() + u64::from(mask(shelf.column));
    let last = last_shelf(shelves(bytes)).map_or(0, |it| hash(it.journal.bytes()));
    let expected = message_number(&message);
    let shared = Arc::new(message);
    let (number, allocations) = oom::counted(|| shared.number());
    assert_eq!((number, allocations), (expected, 0));
    next(result, number).wrapping_add(noisy).wrapping_add(last)
}

#[test]
fn values_agree_with_the_interpreter() {
    let cases = include_str!("../../../rattle/boundary/mir/cases.txt");
    let mut seen = [false; 13];
    for case in record::cases(cases, "values_cases") {
        let found = values_cases(&case.input, &mut seen);
        assert_eq!(found.to_string(), case.answer, "{}", case.line);
    }
    assert_eq!(seen, [true; 13], "the cases don't reach each operation");
}

fn message() -> Message {
    let mut message = Message::new("né", [9; 4]);
    message.body = b"rattle".to_vec();
    message.samples = vec![Sample::new(7, -1)];
    message.kind = Kind::Tagged("tag".into());
    message
}

#[test]
fn a_borrowed_value_keeps_its_blocks() {
    // Both have the room that they need, so nothing moves, and nothing is freed twice.
    let mut it = message();
    it.name.reserve(100);
    it.body.reserve(100);
    it.samples.reserve(100);
    let blocks = |it: &Message| (it.name.as_ptr(), it.body.as_ptr(), it.samples.as_ptr());
    let before = blocks(&it);
    message_number(&it);
    it.push(4);
    it.push(209);
    turn(&mut it.kind);
    assert_eq!(blocks(&it), before);
    assert_eq!((it.name.as_str(), &it.body[6..]), ("néaé", &[4, 209][..]));
    assert_eq!(it.key, [4, 209, 9, 9]);
    assert_eq!(it.samples[0], Sample::new(7, -1));
    let (route, column) = it.route.expect("both have a column");
    assert_eq!((route, u32::from(column)), (1, 1));
    let levels = b"tag".map(|it| u32::from(it) * 65537).to_vec();
    let pair = (3, true);
    assert_eq!(it.kind, Kind::Levels { levels, pair });

    let (name, body) = (it.name.as_ptr(), it.body.as_ptr());
    let parts = it.into_parts();
    assert_eq!((parts.0.as_ptr(), parts.1.as_ptr()), (name, body));
}

/// For the call, MIR has a value of its own that shares each block with Rust's. Miri sees whether that ends what else reads them.
#[test]
fn a_borrowed_value_can_have_other_readers() {
    let mut it = message();
    let levels = Kind::Levels {
        levels: vec![5, 6],
        pair: (1, true),
    };
    for kind in [levels, Kind::Tagged("tag".into()), Kind::Plain] {
        it.kind = kind;
        let (whole, name, body, sample) = (&it, it.name.as_str(), &it.body[..], &it.samples[0]);
        let inner = match &it.kind {
            Kind::Levels { levels, .. } => levels.last().copied(),
            Kind::Tagged(tag) => tag.chars().last().map(u32::from),
            Kind::Plain => None,
        };
        let number = whole.number();
        assert_eq!((name, body), ("né", &b"rattle"[..]));
        assert_eq!(*sample, Sample::new(7, -1));
        assert_eq!(whole.number(), number);
        assert_eq!(inner.is_none(), it.kind == Kind::Plain);
    }
}

#[test]
fn shared_messages_lend_their_buffers_without_allocating() {
    for bytes in [Vec::new(), (0..=u8::MAX).collect()] {
        let mut it = Message::new("", [0; 4]);
        for &byte in &bytes {
            it.push(byte);
        }
        let expected = message_number(&it);
        let shared = Arc::new(it);
        let other = Arc::clone(&shared);
        let (body, samples) = (other.body.as_slice(), other.samples.as_slice());
        assert_eq!(oom::counted(|| shared.number()), (expected, 0));
        assert_eq!(body, bytes);
        assert_eq!(samples.len(), bytes.len());
        if !bytes.is_empty() {
            // Control: a hidden clone of either buffer must trip the counter.
            assert_eq!(oom::counted(|| std::hint::black_box(body.to_vec())).1, 1);
            assert_eq!(oom::counted(|| std::hint::black_box(samples.to_vec())).1, 1);
        }
    }
}

#[test]
fn either_side_grows_and_frees_each_block() {
    let mut samples = Vec::new();
    for at in 0..50 {
        add_sample(&mut samples, Sample::new(at, 0));
        samples.push(Sample::new(at, 1));
    }
    samples.shrink_to_fit();
    add_sample(&mut samples, Sample::new(50, 0));
    assert_eq!(samples.len(), 101);
    let all = chosen(samples, &mut |it, _| Some(it));
    assert!(
        all.iter()
            .enumerate()
            .all(|(at, it)| it.at == at as u64 / 2)
    );
    assert!(chosen(Vec::new(), &mut |_, _| None).is_empty());

    let mut text = String::new();
    repeat(&mut text);
    assert_eq!(text, "");
    text.push('é');
    repeat(&mut text);
    text.shrink_to_fit();
    repeat(&mut text);
    assert_eq!(text, "éééé");
    assert_eq!(words("né  x"), ["né", "", "x"]);
    assert_eq!(sentence(Vec::new()), "");
    assert!(widest(Vec::new()).is_none());
}

#[test]
fn a_callback_owns_what_it_gets() {
    // It keeps some, drops some, and gives others back.
    let mut kept = Vec::new();
    let all = piped(b"abc", &mut |piece| {
        kept.push(piece);
        vec![b'x'; kept.len()]
    });
    assert_eq!((all, kept.concat()), (b"xxxxxx".to_vec(), b"abc".to_vec()));

    let kept = std::cell::RefCell::new(None);
    let other = sent(message(), &|message, _| {
        *kept.borrow_mut() = Some(message);
        Err("kept".into())
    });
    assert_eq!((other.name.as_str(), other.body.len()), ("kept", 0));
    let kept = kept.into_inner().expect("the callback has it");
    assert_eq!((kept.name.as_str(), &kept.body[..]), ("né", &b"rattle"[..]));
}

#[test]
fn a_plain_struct_is_as_rust_would_have_it() {
    // MIR changes it in place.
    let mut samples = [Sample::new(1, 2), Sample::new(3, i16::MAX)];
    let last = last_mut(&mut samples).expect("there are two");
    last.raise(1);
    last.at = 5;
    let expected = Sample {
        is_last: true,
        at: 5,
        level: i16::MIN,
    };
    assert_eq!(samples, [Sample::new(1, 2), expected]);
    assert_eq!(expected.moved(2).at, 7);
    assert!(last_mut(&mut []).is_none());

    // Any float will do.
    let Scale(count, by, all) = scaled(Scale(255, f32::NAN, [1, 2, 3]));
    assert!(count == 0 && by.is_nan() && all == [3, 1, 2]);

    let mut shelf = Shelf {
        journal: Journal::new(),
        column: Column::try_from(1).expect("it is below 8"),
    };
    shelf.note(1).push(2);
    assert_eq!(shelf.journal.bytes(), [1, 2]);
    let journal = shelf.journal;
    assert_eq!(journal.finish(), hash(&[1, 2]));

    let mut shelves = shelves(b"abc");
    assert_eq!(shelves[1].journal.bytes(), b"b");
    shelves.swap_remove(2);
    let last = last_shelf(shelves).expect("two are left");
    assert_eq!((last.journal.bytes(), mask(last.column)), (&b"b"[..], 4));
}

#[test]
fn an_error_can_be_an_enum() {
    let refused = |bytes: &[u8]| Code::try_from(bytes).err();
    assert_eq!(refused(b""), Some(NoCode::Length(0)));
    assert_eq!(refused(&[2, 2]), Some(NoCode::Order { low: 2, high: 2 }));
    assert_eq!(refused(&[2, 3]), None);
    let error = Code::try_from([9, 1]).expect_err("9 is above 1");
    assert_eq!(format!("{error:?}"), "Order { low: 9, high: 1 }");
}

#[test]
fn a_stand_in_works_on_buffers() {
    // Three bytes that the key turns to 0x41, 0x0f and 0.
    let (sum, text, written) = coded(&[0x40, 0x0d, 3], [1, 2, 3, 4], 8);
    assert_eq!(
        (text.as_slice(), written),
        (&b"410f00..\x41\x0f\x06\x01"[..], Ok(6))
    );
    assert_eq!(sum, stand_ins::codec::checksum(&text));
    let (_, text, written) = coded(&[0x40, 0x0d], [0; 4], 3);
    assert_eq!(
        (text.as_slice(), written),
        (&b"...\x40\x0d\0\0"[..], Err(1))
    );
    let (_, text, written) = coded(b"", [0; 4], 0);
    assert_eq!((text.as_slice(), written), (&[255, 0][..], Ok(0)));
}
