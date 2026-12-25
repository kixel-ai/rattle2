//! Borrows that C holds as the runtime, `src/refs.rs`, checks them: each test runs a binding's sequence of calls through the
//! glue's steps and checks the runtime accepts what Rust's borrow checker accepts and fails, with `Outlived` or a lock's
//! status, where it refuses. The Rust program each mirrors is in its comment.

#[path = "../../src/lib.rs"]
#[allow(
    clippy::all,
    unused_imports,
    reason = "the runtime is linted as a crate of its own, and no test uses all of it"
)]
pub mod rt;

use rt::{Lend, Lent, Object, Ref, Status};
use std::cell::Cell;
use std::ffi::c_void;

const WHAT: &str = "refs";

/// `!Clone`, so only a lend or a move can hand it out.
#[derive(Debug, PartialEq)]
struct Entry {
    name: String,
    id: u32,
}

struct Source {
    entries: Vec<Entry>,
}

type Src = Object<Source>;

/// An owned handle, as a binding holds one.
#[derive(Clone, Copy)]
struct Handle(*const c_void);

// SAFETY: a `Source` is `Send` and `Sync`, and each use checks the handle.
unsafe impl Send for Handle {}

fn source() -> Handle {
    let entry = |id| Entry {
        name: format!("e{id}"),
        id,
    };
    Handle(Src::new(Source {
        entries: (0..4).map(entry).collect(),
    }))
}

impl Handle {
    /// A `&self` call.
    fn with<R>(self, f: impl FnOnce(&Source) -> R) -> Result<R, Status> {
        // SAFETY: each handle stays live for the test.
        let source = unsafe { Src::borrow(self.0, WHAT) }?;
        Ok(f(&source))
    }

    /// A `&mut self` call.
    fn with_mut<R>(self, f: impl FnOnce(&mut Source) -> R) -> Result<R, Status> {
        // SAFETY: as above.
        let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
        Ok(f(&mut source))
    }

    /// A close, which drops the value.
    fn close(self) -> Result<(), Status> {
        // SAFETY: as above.
        unsafe { Src::close(self.0, WHAT) }
    }

    /// The glue of `fn f<'a>(&'a self) -> &'a C`.
    fn lend<C>(self, f: impl FnOnce(&Source) -> &C) -> Result<Ref, Status> {
        // SAFETY: as above.
        let source = unsafe { Src::borrow(self.0, WHAT) }?;
        let ptr: *const C = f(&source);
        Ok(Ref::new(ptr, source.lends()))
    }

    /// The glue of `fn f<'a>(&'a mut self) -> (&'a mut C, &'a mut C)`, as `split_at_mut`, whose borrows only C writes through.
    fn split<C>(self, f: impl FnOnce(&mut Source) -> (&mut C, &mut C)) -> Result<[Ref; 2], Status> {
        // SAFETY: as above.
        let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
        let (a, b): (*mut C, *mut C) = {
            let (a, b) = f(&mut source);
            (a, b)
        };
        let lends = [source.lends_mut(), source.lends_mut()];
        assert_eq!(lends[0], lends[1], "one call lends both from one loan");
        Ok([(a, lends[0]), (b, lends[1])].map(|(ptr, lend)| Ref::new(ptr, lend)))
    }

    /// The glue of `fn f<'a>(&'a mut self) -> &'a C`: the `&mut` loan lasts as long as the shared result.
    fn lend_mut<C>(self, f: impl FnOnce(&mut Source) -> &C) -> Result<Ref, Status> {
        // SAFETY: as above.
        let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
        let ptr: *const C = f(&mut source);
        Ok(Ref::new(ptr, source.lends_mut()))
    }
}

/// A `&self` call on a borrow's referent, a `T`.
fn with<T: Sync, R>(r: Ref, f: impl FnOnce(&T) -> R) -> Result<R, Status> {
    // SAFETY: no handle a test lends from is freed, and the borrow's referent is a `T`.
    Ok(f(&*unsafe { Object::<T>::used(r, WHAT) }?))
}

/// The glue of `fn f<'a>(&'a T) -> &'a C` on a borrow.
fn lend<T: Sync, C>(r: Ref, f: impl FnOnce(&T) -> &C) -> Result<Ref, Status> {
    // SAFETY: as in `with`.
    let used = unsafe { Object::<T>::used(r, WHAT) }?;
    let ptr: *const C = f(&used);
    Ok(Ref::new(ptr, used.lends()))
}

fn id(r: Ref) -> Result<u32, Status> {
    with(r, |e: &Entry| e.id)
}

/// `let r = &src.entries[0]; src.len(); r.id; src.push(..); r.id // refused`
#[test]
fn shared_use_keeps_ref_mut_use_ends_it() {
    let src = source();
    let r = src.lend(|s| &s.entries[0]).unwrap();
    src.with(|s| s.entries.len()).unwrap();
    assert_eq!(id(r), Ok(0));
    src.with_mut(|s| s.entries.pop()).unwrap();
    assert_eq!(id(r), Err(Status::Outlived));
}

/// `let r = &src.entries[0]; drop(src); r.id // refused`
#[test]
fn close_ends_ref() {
    let src = source();
    let r = src.lend(|s| &s.entries[0]).unwrap();
    src.close().unwrap();
    assert_eq!(id(r), Err(Status::Outlived));
}

/// `let r = &src.entries[0]; let moved = src; r.id // refused`, where a reservation given back ends nothing.
#[test]
fn move_ends_ref() {
    let src = source();
    let r = src.lend(|s| &s.entries[0]).unwrap();
    let mut takes = rt::Takes::<1>::default();
    // SAFETY: a live handle, which `takes` gives back.
    unsafe { Src::reserve(src.0, &mut takes, WHAT) }.unwrap();
    assert_eq!(id(r), Err(Status::Exclusive));
    drop(takes);
    assert_eq!(id(r), Ok(0));
    let mut takes = rt::Takes::<1>::default();
    // SAFETY: as above, but that the call commits.
    unsafe { Src::reserve(src.0, &mut takes, WHAT) }.unwrap();
    takes.commit();
    // SAFETY: the call reserved it, and moves it out once.
    drop(unsafe { Src::taken(src.0) });
    assert_eq!(id(r), Err(Status::Outlived));
}

/// `let all = &src.entries; let first = &all[0]; let _ = all; first.id`: a borrow lent from a borrow names its lender, so it
/// outlives the one it came from.
#[test]
fn ref_from_ref_flattens() {
    let src = source();
    let all = src.lend(|s| &s.entries).unwrap();
    let first = lend(all, |all: &Vec<Entry>| &all[0]).unwrap();
    assert_eq!(first.node, all.node);
    assert_eq!(id(first), Ok(0));
    src.with_mut(|_| ()).unwrap();
    assert_eq!(id(first), Err(Status::Outlived));
}

/// `let r = &src; let e = &r.entries[0]; r.len(); e.id`, where `r` is what `<T>_as_ref` made: it is checked as the handle is.
#[test]
fn a_ref_of_a_handle() {
    let src = source();
    for r in [Ref::owned(src.0), src.lend(|s| s).unwrap()] {
        let entry = lend(r, |s: &Source| &s.entries[1]).unwrap();
        assert_eq!(id(entry), Ok(1));
    }
    let r = Ref::owned(src.0);
    src.with_mut(|s| s.entries.clear()).unwrap();
    assert_eq!(with(r, |s: &Source| s.entries.len()), Ok(0));
    src.close().unwrap();
    assert_eq!(with(r, |s: &Source| s.entries.len()), Err(Status::Moved));
}

/// `let (a, b) = src.entries.split_at_mut(1); a[0].id; b[0].id; src.len(); a[0].id // refused`: two borrows of one loan stand
/// together, until any direct use of their lender.
#[test]
fn loan_ends_at_direct_use() {
    let src = source();
    let split = || {
        src.split(|s| {
            let (a, b) = s.entries.split_at_mut(1);
            (&mut a[0], &mut b[0])
        })
        .unwrap()
    };
    let [a, b] = split();
    for _ in 0..2 {
        assert_eq!((id(a), id(b)), (Ok(0), Ok(1)));
    }
    assert_eq!(src.with(|s| s.entries.len()), Ok(4));
    assert_eq!([id(a), id(b)], [Err(Status::Outlived); 2]);

    // And at a direct `&mut self` use, and at another `&mut` loan.
    let [a, _] = split();
    src.with_mut(|_| ()).unwrap();
    assert_eq!(id(a), Err(Status::Outlived));
    let ([a, _], [next, _]) = (split(), split());
    assert_eq!(id(a), Err(Status::Outlived));
    assert_eq!(id(next), Ok(0));
}

/// `fn first<'a>(s: &'a mut Source) -> &'a Entry`: the `&mut` loan lasts as long as the shared result, and what is lent from
/// that, so a direct `&self` use of the source ends both.
#[test]
fn mut_param_shared_result() {
    let src = source();
    let r = src.lend_mut(|s| &s.entries[2]).unwrap();
    let name = lend(r, |e: &Entry| &e.name).unwrap();
    assert_eq!(id(r), Ok(2));
    assert_eq!(with(name, |n: &String| n.clone()).as_deref(), Ok("e2"));
    src.with(|_| ()).unwrap();
    assert_eq!(id(r), Err(Status::Outlived));
    assert_eq!(with(name, |_: &String| ()), Err(Status::Outlived));
}

/// While a call through a `&mut` loan of `src` runs, a direct use of `src` fails without ending the loan, on this thread or
/// another: Rust never runs both. No borrow is held between calls.
#[test]
fn direct_use_waits_out_a_loan_in_use() {
    let src = source();
    let r = src.lend_mut(|s| &s.entries[0]).unwrap();
    let during = with(r, |_: &Entry| {
        let here = src.with(|_| ());
        let there = std::thread::spawn(move || src.with(|_| ())).join().unwrap();
        (here, there, src.with_mut(|_| ()))
    });
    let [exclusive, borrowed] = [Status::Exclusive, Status::Borrowed].map(Err);
    assert_eq!(during, Ok((exclusive, exclusive, borrowed)));
    assert_eq!(id(r), Ok(0));
    assert_eq!(src.with(|_| ()), Ok(()));
    assert_eq!(id(r), Err(Status::Outlived));
}

/// `let e: &'static Entry = Box::leak(..)`: a `'static` borrow names no lender, so nothing ends it, nor what is lent from it.
#[test]
fn static_lends_forever() {
    static ID: u32 = 7;
    let r = Ref::new(&raw const ID, Lend::STATIC);
    assert!(!r.is_owned());
    let again = lend(r, |id: &u32| id).unwrap();
    assert_eq!(again, r);
    assert_eq!(with(again, |id: &u32| *id), Ok(7));
}

/// `None` of an `Option<&T>` is null, which a binding checks, and no borrow Rust lent is, not even an empty one, which has a
/// real address.
#[test]
fn none_is_null() {
    assert!(Ref::NONE.is_none());
    let empty = Ref::slice::<u64>(&[], Lend::STATIC);
    assert!(!empty.is_none() && empty.ptr.addr() > 4096);
    assert_eq!(empty.ptr.addr() % align_of::<u64>(), 0);
}

/// A `&[u8]` and a `&str` borrow their lender's bytes, and a part of one borrows the same lender.
#[test]
fn bytes_and_text() {
    let src = source();
    // SAFETY: a live handle.
    let lent = unsafe { Src::lend(src.0, WHAT, |s| s.entries[3].name.as_bytes()) }.unwrap();
    // SAFETY: the borrow is of the entry's name, which is UTF-8.
    let used = unsafe { Lent::text(lent, WHAT) }.unwrap();
    assert_eq!(&*used, "e3");
    let part = Ref::text(&raw const used[1..], used.lends());
    drop(used);
    assert_eq!((part.node, part.len), (lent.node, 1));
    src.close().unwrap();
    // SAFETY: as above, though its lender is gone.
    let used = unsafe { Lent::<[u8]>::slice(part, WHAT) };
    assert_eq!(used.err(), Some(Status::Outlived));
}

/// Text of the caller's own is checked once, as it is borrowed.
#[test]
fn a_view() {
    // SAFETY: each has as many bytes as it says.
    let view = |text: &'static [u8]| unsafe { Ref::view(text.as_ptr(), text.len()) };
    let lent = view("né".as_bytes()).unwrap();
    // SAFETY: `Ref::view` made it.
    assert_eq!(&*unsafe { Lent::text(lent, WHAT) }.unwrap(), "né");
    assert_eq!(view(b"\xff"), None);
    // SAFETY: it has no bytes.
    assert!(unsafe { Ref::view(std::ptr::null(), 0) }.is_some_and(|it| !it.is_none()));
}

/// `let b = &mut bytes[..]; f(b, b) // refused`: a use through a `&mut` loan has it alone, though it ends no loan.
#[test]
fn a_loan_is_used_alone() {
    type Bytes = Object<Vec<u8>>;
    let handle = Bytes::new(vec![1, 2, 3]);
    // SAFETY: a live handle.
    let mut whole = unsafe { Bytes::borrow_mut(handle, WHAT) }.unwrap();
    let items: *mut [u8] = &raw mut whole[..];
    let loan = Ref::slice_mut(items, whole.lends_mut());
    drop(whole);
    // SAFETY: the borrow is of the handle's bytes.
    let all = |r| unsafe { rt::LentMut::<u8>::slice(r, WHAT) };
    let mut one = all(loan).unwrap();
    one[0] = 9;
    assert_eq!(all(loan).err(), Some(Status::Borrowed));
    // SAFETY: as above.
    let shared = unsafe { Lent::<[u8]>::slice(loan, WHAT) };
    assert_eq!(shared.err(), Some(Status::Borrowed));
    let part = Ref::slice_mut(&raw mut one[1..], one.lends());
    drop(one);
    all(part).unwrap()[0] = 8;
    // SAFETY: as above.
    assert_eq!(*unsafe { Bytes::borrow(handle, WHAT) }.unwrap(), [9, 8, 3]);
    assert_eq!(all(part).err(), Some(Status::Outlived));
}

/// Two values that are equal have one hash, which others don't guess.
#[test]
fn a_hash() {
    assert_eq!(rt::hash("one"), rt::hash(&"one".to_string()));
    assert_ne!(rt::hash("one"), rt::hash("other"));
}

/// A value that is `Send` but not `Sync`, `Cell<u32>`, is used by one call at a time: a second `&self` call on the same thread or
/// another is refused while one runs, and any thread may make the next. A shared use ends no borrow of the value.
#[test]
fn not_sync_is_used_alone() {
    type Counter = Object<Cell<u32>>;
    /// What stands for a part of the counter.
    static PART: u32 = 0;
    let counter = Handle(Counter::new(Cell::new(0)));
    let add = move || {
        let Handle(handle) = { counter };
        // SAFETY: a live handle.
        let alone = unsafe { Counter::borrow_alone(handle, WHAT) }?;
        alone.set(alone.get() + 1);
        Ok::<_, Status>(alone.get())
    };
    assert_eq!(add(), Ok(1));
    assert_eq!(std::thread::spawn(add).join().unwrap(), Ok(2));
    // SAFETY: as above.
    let alone = unsafe { Counter::used_alone(Ref::owned(counter.0), WHAT) }.unwrap();
    // A part of it that is `Sync` may be lent, which its next shared use keeps.
    let lend = alone.lends();
    assert_eq!(add(), Err(Status::Borrowed));
    assert_eq!(
        std::thread::spawn(add).join().unwrap(),
        Err(Status::Borrowed)
    );
    drop(alone);
    assert_eq!(add(), Ok(3));
    let part = Ref::new(&raw const PART, lend);
    assert_eq!(with(part, |_: &u32| ()), Ok(()));
    // SAFETY: a live handle.
    let changed = unsafe { Counter::borrow_mut(counter.0, WHAT) };
    *changed.unwrap().get_mut() = 0;
    assert_eq!(with(part, |_: &u32| ()), Err(Status::Outlived));
}

/// `let n = cell.get_mut(); cell.get(); *n // refused`, of a value that is not `Sync`.
#[test]
fn not_sync_use_ends_a_loan() {
    type Counter = Object<Cell<u32>>;
    let counter = Counter::new(Cell::new(1));
    // SAFETY: a live handle.
    let mut whole = unsafe { Counter::borrow_mut(counter, WHAT) }.unwrap();
    let ptr: *const u32 = whole.get_mut();
    let n = Ref::new(ptr, whole.lends_mut());
    drop(whole);
    assert_eq!(with(n, |n: &u32| *n), Ok(1));
    // SAFETY: as above.
    drop(unsafe { Counter::borrow_alone(counter, WHAT) }.unwrap());
    assert_eq!(with(n, |n: &u32| *n), Err(Status::Outlived));
}

/// `f(a, a) // refused`, which then takes neither, and `f(a, b); a // refused`.
#[test]
fn a_call_takes_all_or_nothing() {
    let (one, other) = (source(), source());
    let mut takes = rt::Takes::<2>::default();
    // SAFETY: live handles, which `takes` gives back.
    let mut take = |it: Handle| unsafe { Src::reserve(it.0, &mut takes, WHAT) };
    assert_eq!((take(one), take(one)), (Ok(()), Err(Status::Borrowed)));
    drop(takes);
    let mut takes = rt::Takes::<2>::default();
    for it in [one, other] {
        // SAFETY: as above, but that the call commits.
        unsafe { Src::reserve(it.0, &mut takes, WHAT) }.unwrap();
    }
    takes.commit();
    // SAFETY: the call reserved both, and moves each out once.
    drop(unsafe { [Src::taken(one.0), Src::taken(other.0)] });
    assert_eq!(one.with(|_| ()), Err(Status::Moved));
}

/// Random programs of direct uses, loans, and uses of every borrow made so far, against what Rust's borrow checker says of
/// each: a `&` stands until a `&mut` use, a loan or a close of its lender, and one through a `&mut` until any direct use.
#[test]
fn random_programs() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut random = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % below as u64).unwrap()
    };
    /// A borrow that was made, of what, and whether it is through a `&mut` loan and stands.
    struct Made {
        r: Ref,
        entry: u32,
        lender: usize,
        through_mut: bool,
        stands: bool,
    }
    let (mut refused, mut read) = (0, 0);
    for _ in 0..300 {
        let mut sources = [source(), source()];
        let mut made: Vec<Made> = Vec::new();
        for _ in 0..40 {
            let lender = random(2);
            let src = sources[lender];
            let step = random(8);
            // What each direct use ends.
            made.iter_mut()
                .filter(|it| it.lender == lender && step < 6)
                .for_each(|it| it.stands &= !it.through_mut && matches!(step, 0 | 1));
            let entry = random(4);
            let lent = |r: Result<Ref, Status>, through_mut| Made {
                r: r.unwrap(),
                entry: u32::try_from(entry).unwrap(),
                lender,
                through_mut,
                stands: true,
            };
            match step {
                0 => src.with(|_| ()).unwrap(),
                1 => made.push(lent(src.lend(|s| &s.entries[entry]), false)),
                2 => src.with_mut(|s| s.entries[0].name.push('!')).unwrap(),
                3 => made.push(lent(src.lend_mut(|s| &s.entries[entry]), true)),
                4 => {
                    let split = src.split(|s| {
                        let [a, b, ..] = &mut s.entries[..] else {
                            unreachable!()
                        };
                        (a, b)
                    });
                    for (entry, r) in (0..).zip(split.unwrap()) {
                        let it = lent(Ok(r), true);
                        made.push(Made { entry, ..it });
                    }
                }
                5 => {
                    src.close().unwrap();
                    // SAFETY: its last use, as each borrow of it names only its node.
                    unsafe { Src::free(src.0) };
                    // The next value takes its node.
                    sources[lender] = source();
                }
                // A borrow lent from a borrow is of its lender.
                6 if !made.is_empty() => {
                    let from = &made[random(made.len())];
                    let r = lend(from.r, |e: &Entry| e);
                    assert_eq!(r.is_ok(), from.stands);
                    if let Ok(r) = r {
                        let it = Made { r, ..*from };
                        made.push(it);
                    }
                }
                _ => {}
            }
            for it in &made {
                let want = match it.stands {
                    true => Ok(it.entry),
                    false => Err(Status::Outlived),
                };
                assert_eq!(id(it.r), want);
                match it.stands {
                    true => read += 1,
                    false => refused += 1,
                }
            }
        }
    }
    assert!(read > 10_000 && refused > 10_000, "{read} {refused}");
}
