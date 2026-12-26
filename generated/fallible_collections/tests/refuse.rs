//! What the collections do when the allocator refuses: at each allocation of a script in turn, alone and for good. Each
//! refusal has to come back as an error that changes nothing, and in the end nothing may be left on the heap.

use fallible_collections::{ByteDeque, ByteMap};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::{HashMap, VecDeque};

/// Rust's allocator, which counts what this thread has of it, and refuses as `REFUSE` says.
struct Refusing;

#[derive(Clone, Copy, PartialEq)]
enum Refuse {
    Nothing,
    /// The allocation with this number.
    Only(usize),
    /// It and all after it.
    From(usize),
}

thread_local! {
    static REFUSE: Cell<Refuse> = const { Cell::new(Refuse::Nothing) };
    static COUNTS: Cell<bool> = const { Cell::new(false) };
    static ASKED: Cell<usize> = const { Cell::new(0) };
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static LARGEST: Cell<usize> = const { Cell::new(0) };
}

/// More than any script needs. ASan and Miri abort at a block that no machine has, and a 32-bit host may well have it.
const MOST: usize = 1 << 24;

/// Any block over `MOST` is refused. Else, only what the collection itself asks for counts, and may be refused.
fn is_refused(size: usize) -> bool {
    if size > MOST {
        return true;
    }
    if !COUNTS.get() {
        return false;
    }
    LARGEST.set(LARGEST.get().max(size));
    let number = ASKED.replace(ASKED.get() + 1);
    match REFUSE.get() {
        Refuse::Nothing => false,
        Refuse::Only(it) => number == it,
        Refuse::From(it) => number >= it,
    }
}

fn given(block: *mut u8) -> *mut u8 {
    if !block.is_null() {
        LIVE.set(LIVE.get() + 1);
    }
    block
}

// SAFETY: null is how an allocator refuses, and `System` does the rest.
unsafe impl GlobalAlloc for Refusing {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if is_refused(layout.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's.
        given(unsafe { System.alloc(layout) })
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        LIVE.set(LIVE.get() - 1);
        // SAFETY: the caller's.
        unsafe { System.dealloc(block, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if is_refused(layout.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's.
        given(unsafe { System.alloc_zeroed(layout) })
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if is_refused(size) {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's.
        unsafe { System.realloc(block, layout, size) }
    }
}

#[global_allocator]
static HEAP: Refusing = Refusing;

/// Lets the allocator refuse this call alone, and says whether it did.
fn asks<T>(call: impl FnOnce() -> T) -> (T, bool) {
    let before = ASKED.get();
    COUNTS.set(true);
    let answer = call();
    COUNTS.set(false);
    let refused = match REFUSE.get() {
        Refuse::Nothing => false,
        Refuse::Only(it) => (before..ASKED.get()).contains(&it),
        Refuse::From(it) => ASKED.get() > before.max(it),
    };
    (answer, refused)
}

/// Runs a script with no refusal, and then once for each allocation and way to refuse it. Gives how many allocations it asks for.
fn refuse_each(script: impl Fn()) -> usize {
    let run = |refuse| {
        ASKED.set(0);
        REFUSE.set(refuse);
        let before = LIVE.get();
        script();
        REFUSE.set(Refuse::Nothing);
        assert_eq!(LIVE.get(), before, "a block is left on the heap");
        ASKED.get()
    };
    let count = run(Refuse::Nothing);
    for it in 0..count {
        run(Refuse::Only(it));
        run(Refuse::From(it));
    }
    count
}

fn steps(count: u32) -> impl Iterator<Item = (u32, Vec<u8>)> {
    let mut state = 0x9e37_79b9_u32;
    (0..count).map(move |_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state >> 8, vec![(state >> 24) as u8; (state % 5) as usize])
    })
}

fn deque_script() {
    let mut ours = ByteDeque::new();
    let mut rusts: VecDeque<Vec<u8>> = VecDeque::new();
    for (random, item) in steps(120) {
        let copy = item.clone();
        match random % 9 {
            0..=2 => match asks(|| ours.try_push_back(item)) {
                (Ok(()), refused) => {
                    assert!(!refused);
                    rusts.push_back(copy);
                }
                (Err(back), refused) => assert!(refused && back == copy),
            },
            3..=4 => match asks(|| ours.try_push_front(item)) {
                (Ok(()), refused) => {
                    assert!(!refused);
                    rusts.push_front(copy);
                }
                (Err(back), refused) => assert!(refused && back == copy),
            },
            5 => assert_eq!(asks(|| ours.pop_front()).0, rusts.pop_front()),
            6 => assert_eq!(asks(|| ours.pop_back()).0, rusts.pop_back()),
            7 => assert_eq!(ours.front(), rusts.front().map(Vec::as_slice)),
            _ => {
                let more = (random / 9 % 40) as usize;
                let (is_there, refused) = asks(|| ours.try_reserve(more));
                assert_eq!(is_there, !refused);
            }
        }
        assert_eq!(
            (ours.len(), ours.is_empty()),
            (rusts.len(), rusts.is_empty())
        );
    }
    // Half is taken out, and dropping the rest is up to the deque.
    for _ in 0..rusts.len() / 2 {
        assert_eq!(ours.pop_front(), rusts.pop_front());
    }
}

fn map_script() {
    let mut ours = ByteMap::new(1, 2);
    let mut rusts: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
    for (step, (random, value)) in steps(if cfg!(miri) { 64 } else { 160 }).enumerate() {
        let key = vec![(random % 61) as u8; 2];
        match random / 61 % 8 {
            0..=3 => {
                let (key_copy, value_copy) = (key.clone(), value.clone());
                match asks(|| ours.try_insert(key, value)) {
                    (Ok(had), refused) => {
                        assert!(!refused);
                        assert_eq!(had, rusts.insert(key_copy, value_copy));
                    }
                    (Err(back), refused) => {
                        assert!(refused && !rusts.contains_key(&key_copy));
                        assert_eq!(back, (key_copy, value_copy));
                    }
                }
            }
            4..=5 => assert_eq!(asks(|| ours.remove(&key)).0, rusts.remove(&key)),
            6 => {
                if let (Some(ours), Some(rusts)) = (ours.get_mut(&key), rusts.get_mut(&key)) {
                    ours.fill(9);
                    rusts.fill(9);
                }
            }
            _ => {
                let more = (random % 50) as usize;
                let (is_there, refused) = asks(|| ours.try_reserve(more));
                assert_eq!(is_there, !refused);
            }
        }
        assert_eq!(
            (ours.len(), ours.is_empty()),
            (rusts.len(), rusts.is_empty())
        );
        // Miri takes milliseconds for a lookup.
        if cfg!(miri) && step % 8 != 7 {
            continue;
        }
        for number in 0..61 {
            let key = [number; 2];
            assert_eq!(ours.get(&key), rusts.get(&key[..]).map(Vec::as_slice));
        }
    }
}

#[test]
fn deque_survives_each_refusal() {
    let count = refuse_each(deque_script);
    assert!(count > 3, "{count} allocations");
}

#[test]
fn map_survives_each_refusal() {
    let count = refuse_each(map_script);
    assert!(count > 3, "{count} allocations");
}

/// `try_reserve` says that so many more need no memory, so no refusal can stop them.
#[test]
fn reserved_room_is_there() {
    let most: u8 = if cfg!(miri) { 40 } else { 200 };
    for count in 0..most {
        let items: Vec<Vec<u8>> = (0..count).map(|it| vec![it]).collect();
        let (mut deque, mut map) = (ByteDeque::new(), ByteMap::new(3, 4));
        for it in 0..count / 3 {
            deque.try_push_back(vec![it]).expect("memory");
            deque.pop_front();
            map.try_insert(vec![it, it], Vec::new()).expect("memory");
        }
        assert!(deque.try_reserve(count.into()) && map.try_reserve(count.into()));
        let copies = items.clone();
        ASKED.set(0);
        REFUSE.set(Refuse::From(0));
        COUNTS.set(true);
        let all = items.into_iter().all(|it| deque.try_push_back(it).is_ok())
            & copies
                .into_iter()
                .all(|it| map.try_insert(it, Vec::new()).is_ok());
        COUNTS.set(false);
        REFUSE.set(Refuse::Nothing);
        assert!(all, "{count} more");
        assert_eq!(ASKED.get(), 0);
    }
}

/// Three quarters of a table can be full, so a table of 4, 8, 16 or 32 has room for as many as that, and for no more.
#[test]
fn a_table_is_no_larger_than_it_has_to_be() {
    let block = |count| {
        LARGEST.set(0);
        let (is_there, _) = asks(|| ByteMap::new(9, 10).try_reserve(count));
        assert!(is_there);
        LARGEST.get()
    };
    for quarter in [1, 2, 4, 8] {
        let full = 3 * quarter;
        assert_eq!(block(full), quarter * block(1));
        assert_eq!(block(full + 1), 2 * block(full));
    }
}

/// No capacity is too much to ask for: it is an error, not an overflow.
#[test]
fn too_many_is_an_error() {
    let (mut deque, mut map) = (ByteDeque::new(), ByteMap::new(5, 6));
    deque.try_push_back(vec![1]).expect("memory");
    map.try_insert(vec![1], vec![2]).expect("memory");
    for shift in 0..8 {
        assert!(!deque.try_reserve(usize::MAX >> shift));
        assert!(!map.try_reserve(usize::MAX >> shift));
    }
    assert_eq!(
        (deque.front(), map.get(&[1])),
        (Some(&[1][..]), Some(&[2][..]))
    );
}

/// Entries that move back over the end of the table stay found, however many come and go. No removal takes memory.
#[test]
fn churn_takes_no_memory() {
    let mut map = ByteMap::new(7, 8);
    // Twelve stay, and the next one comes before the oldest goes.
    assert!(map.try_reserve(13));
    let rounds: u32 = if cfg!(miri) { 200 } else { 20_000 };
    ASKED.set(0);
    for round in 0..rounds {
        let key = round.to_le_bytes().to_vec();
        let ((), _) = asks(|| map.try_insert(key, Vec::new()).map(|_| ()).expect("room"));
        if let Some(old) = round.checked_sub(12) {
            assert!(asks(|| map.remove(&old.to_le_bytes())).0.is_some());
        }
        for recent in round.saturating_sub(11)..=round {
            assert!(map.get(&recent.to_le_bytes()).is_some());
        }
    }
    assert_eq!(ASKED.get(), 0);
}
