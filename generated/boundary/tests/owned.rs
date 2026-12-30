//! Types with a destructor, as safe Rust owns, borrows and shares them.

use boundary::{
    Acked, Address, Column, Counter, Event, Journal, Loan, Part, Reader, Shared, Vault, hash,
    joined, longer, returned,
};
use std::panic::{RefUnwindSafe, UnwindSafe, catch_unwind};
use std::thread;

/// What `owned_cases` does in Rattle, but each value is Rust's to keep and to drop.
fn owned_cases(bytes: &[u8]) -> u64 {
    let mut journal = Journal::new();
    let mut other = Journal::new();
    let vault = Vault::new();
    let counter = Counter::new();
    let mut shared = Shared::new();
    let before = returned();
    let mut result: u64 = 0;
    for &byte in bytes {
        let found = match byte % 11 {
            0 => {
                journal.append(std::mem::replace(&mut other, Journal::new()));
                0
            }
            1 => match journal.take() {
                Some(taken) => {
                    let found = taken.bytes().len() as u64;
                    other = taken;
                    found
                }
                None => 1,
            },
            2 => {
                if let Some(first) = journal.bytes_mut().first_mut() {
                    *first = byte;
                }
                0
            }
            3 => hash(longer(&journal, &other).bytes()),
            4 => {
                let mut reader = journal.reader();
                let first = reader.next().map_or(256, u64::from);
                first.wrapping_add(hash(reader.rest()))
            }
            5 => vault.deposit(byte.into()),
            6 => counter.add(byte.into()).into(),
            7 => {
                shared = shared.again();
                shared.add(byte.into()).into()
            }
            8 => hash(Loan::new(byte.into(), journal.bytes()).notes()),
            9 => joined(other.take(), Some(&journal)).finish(),
            _ => {
                other.push(byte);
                0
            }
        };
        journal.push(byte);
        result = result.wrapping_mul(31).wrapping_add(found);
    }
    let all = joined(Some(journal), None).finish();
    result
        .wrapping_mul(31)
        .wrapping_add(all)
        .wrapping_add(returned().wrapping_sub(before))
}

/// No other test here may drop a `Loan`, since `returned` counts those of the whole process.
#[test]
fn owned_values_agree_with_the_interpreter() {
    let cases = include_str!("../../../rattle/boundary/mir/cases.txt");
    let mut seen = [false; 11];
    for case in record::cases(cases, "owned_cases") {
        for it in &case.input {
            seen[usize::from(it % 11)] = true;
        }
        assert_eq!(
            owned_cases(&case.input).to_string(),
            case.answer,
            "{}",
            case.line
        );
    }
    assert_eq!(seen, [true; 11], "the cases don't reach each operation");

    // Each is dropped once, whether Rust or MIR does it, and not at all if it is forgotten.
    let before = returned();
    let loans = [Loan::new(1, b"a"), Loan::new(10, b""), Loan::new(100, b"b")];
    assert_eq!((loans[0].notes(), returned()), (&b"a"[..], before));
    drop(loans);
    assert_eq!(returned(), before + 111);
    let forgotten = std::mem::ManuallyDrop::new(Loan::new(1000, b""));
    assert_eq!((forgotten.notes(), returned()), (&b""[..], before + 111));
}

#[test]
fn borrows_of_owned_types() {
    let mut journal = Journal::new();
    assert!(journal.take().is_none());
    for byte in b"rattle" {
        journal.push(*byte);
    }
    let rest = {
        let mut reader = journal.reader();
        assert_eq!(reader.next(), Some(b'r'));
        reader.rest()
    };
    // It borrows from the journal, and not from the reader.
    assert_eq!(rest, b"attle");
    journal.bytes_mut().reverse();
    assert_eq!(journal.bytes(), b"elttar");

    let empty = Journal::new();
    assert!(std::ptr::eq(longer(&empty, &journal), &journal));
    assert!(std::ptr::eq(longer(&empty, &empty), &empty));
    assert_eq!(joined(None, Some(&journal)).bytes(), b"elttar");
    assert!(joined(None, None).bytes().is_empty());

    let taken = journal.take().expect("it has bytes");
    assert_eq!((taken.bytes(), journal.bytes()), (&b"elttar"[..], &b""[..]));
    assert!(Address::none().is_none());
}

/// The two have one type, so the longer lifetime of the first has to become the second's.
fn left<'a>(readers: [&Reader<'a>; 2]) -> [&'a [u8]; 2] {
    readers.map(Reader::rest)
}

/// Under Miri, this also shows that neither the shorter borrow nor the destructor is undefined behavior.
#[test]
fn a_reader_can_stand_for_one_of_a_shorter_borrow() {
    let mut long = Journal::new();
    long.push(1);
    long.push(2);
    let mut reader = long.reader();
    {
        let mut short = Journal::new();
        short.push(3);
        assert_eq!(left([&reader, &short.reader()]), [&[1, 2][..], &[3]]);
        // Rust drops both here, each by its destructor, and `short` after them.
        let mut both = [long.reader(), short.reader()];
        both.swap(0, 1);
        let firsts: Vec<_> = both.iter_mut().map(Reader::next).collect();
        assert_eq!(firsts, [Some(3), Some(1)]);
    }
    // It still has its own lifetime.
    assert_eq!(reader.next(), Some(1));
    let rest = reader.rest();
    drop(reader);
    assert_eq!(rest, [2]);
}

#[test]
fn a_shared_borrow_can_change_a_value() {
    let counter = Counter::new();
    let (one, two) = (&counter, &counter);
    assert_eq!((one.add(1), two.add(2), one.add(3)), (1, 3, 6));

    let shared = Shared::new();
    let again = shared.again();
    assert_eq!((shared.add(1), again.add(2)), (1, 3));
    drop(shared);
    assert_eq!(again.add(3), 6);
}

struct Probe<T>(std::marker::PhantomData<T>);

/// What a type answers if it lacks the marker. Its own method, for those that have it, comes before this one.
trait Otherwise {
    fn is_send(&self) -> bool {
        false
    }

    fn is_sync(&self) -> bool {
        false
    }

    fn is_ref_unwind_safe(&self) -> bool {
        false
    }
}

impl<T> Otherwise for Probe<T> {}

impl<T: Send> Probe<T> {
    fn is_send(&self) -> bool {
        true
    }
}

impl<T: Sync> Probe<T> {
    fn is_sync(&self) -> bool {
        true
    }
}

impl<T: RefUnwindSafe> Probe<T> {
    fn is_ref_unwind_safe(&self) -> bool {
        true
    }
}

#[test]
fn markers_are_what_rattle_found() {
    macro_rules! markers {
        ($($Type:ty),*) => { [$({
            let probe = Probe::<$Type>(std::marker::PhantomData);
            (stringify!($Type), probe.is_send(), probe.is_sync(), probe.is_ref_unwind_safe())
        }),*] };
    }
    let found = markers![
        Column,
        Journal,
        Reader<'static>,
        Vault,
        Counter,
        Shared,
        Loan,
        Address,
        Acked,
        Event,
        Part<'static>
    ];
    let expected = [
        ("Column", true, true, true),
        ("Journal", true, true, true),
        ("Reader<'static>", true, true, true),
        ("Vault", true, true, false),
        ("Counter", true, false, false),
        ("Shared", false, false, false),
        ("Loan", false, true, true),
        ("Address", true, false, true),
        ("Acked", true, true, true),
        ("Event", true, true, true),
        ("Part<'static>", true, true, true),
    ];
    assert_eq!(
        found, expected,
        "the markers aren't as Rattle and MIR have them"
    );
}

/// The panic is Rust's own, between two calls. None of these needs an `AssertUnwindSafe`.
#[test]
#[cfg_attr(target_family = "wasm", ignore = "it cannot unwind")]
fn a_borrowed_value_is_whole_after_a_panic() {
    fn panics(run: impl FnOnce() -> u64 + UnwindSafe) {
        let error = catch_unwind(run).expect_err("a panic");
        assert!(error.is::<u64>(), "a panic of its own");
    }
    let mut journal = Journal::new();
    journal.push(1);
    journal.push(2);
    // It adds nothing to `returned`, which another test counts.
    let loan = Loan::new(0, b"note");
    let mut reader = journal.reader();
    assert_eq!(reader.next(), Some(1));
    let (lent, noted, read) = (&journal, &loan, &reader);
    panics(|| std::panic::resume_unwind(Box::new(hash(lent.bytes()))));
    panics(|| std::panic::resume_unwind(Box::new(hash(noted.notes()))));
    panics(|| std::panic::resume_unwind(Box::new(hash(read.rest()))));
    assert_eq!((journal.bytes(), loan.notes()), (&[1, 2][..], &b"note"[..]));
    assert_eq!((reader.next(), reader.next()), (Some(2), None));
    // An owned one is dropped as the panic passes it.
    panics(move || std::panic::resume_unwind(Box::new(hash(loan.notes()))));
}

#[test]
#[cfg_attr(target_family = "wasm", ignore = "it has no threads")]
fn threads_share_and_send_owned_types() {
    const THREADS: u64 = 4;
    let deposits: u64 = if cfg!(miri) { 5 } else { 300 };
    let vault = Vault::new();
    let mut journal = Journal::new();
    journal.push(7);
    let counters: Vec<Counter> = thread::scope(|scope| {
        let workers: Vec<_> = (0..THREADS)
            .map(|_| {
                let (vault, journal, counter) = (&vault, &journal, Counter::new());
                scope.spawn(move || {
                    for _ in 0..deposits {
                        vault.deposit(1);
                        counter.add(journal.reader().next().expect("a byte").into());
                    }
                    counter
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|it| it.join().expect("no panic"))
            .collect()
    });
    assert_eq!(vault.deposit(0), THREADS * deposits);
    for counter in counters {
        assert_eq!(u64::from(counter.add(0)), 7 * deposits);
    }
    // This one is dropped by a thread that didn't make it.
    thread::spawn(move || drop((vault, journal)))
        .join()
        .expect("no panic");
}
