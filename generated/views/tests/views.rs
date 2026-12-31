//! Values that MIR keeps, read from safe Rust: some by a plain `&`, and the others through views. `own_cases` reads each field itself
//! and has to get what Rattle's interpreter got.

use std::num::NonZero;
use views::{
    Cut, CutRef, Cutter, Entry, EntryRef, EventRef, Fixed, Item, ItemRef, Level, Name, NameRef,
    OnlyRef, Reading, Shape, Size, Store, Tile, Weight, borrowed_entry_number,
};

const CASES: &str = include_str!("../../../rattle/views/mir/cases.txt");

fn next(number: u64, more: u64) -> u64 {
    number.wrapping_mul(31).wrapping_add(more)
}

fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(7, |number, &it| next(number, it.into()))
}

fn tile_number(tile: &Tile) -> u64 {
    let mut number = match tile.shape {
        Shape::Empty => 1,
        Shape::Dot(it) => 2 + u64::from(it),
        Shape::Line { width, to } => next(width.into(), to.into()),
    };
    number = next(
        number,
        match tile.level {
            Level::Low => 3,
            Level::High => 200,
        },
    );
    number = next(
        number,
        match tile.weight {
            Weight::Light => 0,
            Weight::Heavy(it) => it,
        },
    );
    number = next(number, tile.owner.map_or(0, |it| it.get().into()));
    for it in &tile.spans {
        number = next(number, it.map_or(0, |it| it.get().into()));
    }
    assert_eq!(tile.number(), number, "MIR reads another tile");
    number
}

fn reading_number(reading: Reading) -> u64 {
    match reading {
        Reading::Missing => 1,
        Reading::Exact(it) => next(2, it),
        Reading::Rough { low, high } => next(low, high),
    }
}

fn name_number(name: NameRef) -> u64 {
    match name {
        NameRef::Unknown => 1,
        NameRef::Text(it) => hash(it.as_bytes()),
        NameRef::Parts { all, last } => {
            let last = last.map_or(300, u64::from);
            all.fold(last, |number, it| next(number, hash(it.as_bytes())))
        }
    }
}

fn item_number(item: ItemRef) -> u64 {
    let number = next(item.id().map_or(5, u64::from), hash(item.name().as_bytes()));
    assert_eq!(item.number(), number, "MIR reads another item");
    number
}

fn entry_number(entry: EntryRef) -> u64 {
    let mut number = entry.id().map_or(9, u64::from);
    number = next(number, hash(entry.key()));
    number = next(number, hash(entry.bytes()));
    for it in entry.tiles() {
        number = next(number, tile_number(it));
    }
    for it in entry.items() {
        number = next(number, item_number(it));
    }
    number = next(number, name_number(entry.name()));
    number = next(number, reading_number(entry.reading()));
    number = next(number, entry.first().map_or(11, item_number));
    let (first, second) = entry.pair();
    number = next(number, first.into());
    number = next(number, second.map_or(12, |it| hash(it.as_bytes())));
    for it in entry.slots() {
        number = next(number, it.map_or(13, u64::from));
    }
    number = next(
        number,
        match entry.outcome() {
            Ok(it) => hash(it.as_bytes()),
            Err(it) => reading_number(it),
        },
    );
    number = next(
        number,
        match entry.event() {
            EventRef::Note(it) => hash(it.as_bytes()),
            EventRef::Frame { size, span } => {
                let size = match size {
                    Size::Unknown => 14,
                    Size::Bytes(it) => it,
                };
                next(next(size, span.start.into()), span.end.into())
            }
        },
    );
    let OnlyRef::Pair(name, count) = entry.only();
    number = next(next(number, hash(name.as_bytes())), count.into());
    assert_eq!(entry.number(), number, "MIR reads another entry");
    number
}

/// What `views_cases` does in Rattle, but Rust reads each field.
fn own_cases(bytes: &[u8]) -> u64 {
    let mut store = Store::new();
    let mut number = 0;
    for &it in bytes {
        store.push(it);
        // MIR writes through the `&`, which the view's address has to allow.
        number = next(number, store.panel().gauge().add(it.into()).into());
    }
    for (at, it) in store.tiles().iter().enumerate() {
        number = next(number, tile_number(it));
        assert_eq!(store.tile(at), Some(it));
    }
    assert!(store.tile(bytes.len()).is_none());
    let entries: Vec<EntryRef> = (0..).map_while(|at| store.entry(at)).collect();
    for it in &entries {
        assert_eq!(borrowed_entry_number(*it), it.number());
        number = next(number, entry_number(*it));
        assert_eq!(it.tail(), it.bytes().get(1..).unwrap_or_default());
        number = next(number, hash(it.tail()));
        number = next(number, it.item(9).map_or(0, item_number));
    }
    next(number, store.panel().mark().map_or(0, u64::from))
}

#[test]
fn rust_reads_what_the_interpreter_does() {
    record::replay(CASES, "views_cases", own_cases);
}

fn store(bytes: &[u8]) -> Store {
    let mut store = Store::new();
    bytes.iter().for_each(|&it| store.push(it));
    store
}

fn is_copy<T: Copy + Send + Sync>(_: T) {}

#[test]
fn a_view_is_an_address() {
    let store = store(&[8, 9, 10, 11, 12, 13]);
    let entry = store.entry(0).expect("the first starts one");
    is_copy(entry);
    assert_eq!(size_of_val(&entry), size_of::<usize>());
    assert_eq!(size_of::<Option<EntryRef>>(), size_of::<usize>());
    // What it gives lives as long as the store's borrow, and not only as long as the view.
    let (bytes, name) = {
        let entry = store.entry(0).expect("it is there");
        (entry.bytes(), entry.items().next().expect("an item").name())
    };
    assert_eq!((bytes, name), (&[9, 10, 11][..], "éb"));
    // Nothing made a copy.
    assert_eq!(entry.bytes().as_ptr(), bytes.as_ptr());
    assert_eq!(entry.tail().as_ptr(), bytes[1..].as_ptr());

    let (first, last) = store.ends().expect("there are two");
    assert_eq!((first.key()[0], last.key()[0]), (8, 12));
    assert!(store.entry(2).is_none() && Store::new().ends().is_none());
    assert_eq!(store.reading(0), Some(first.reading()));
    let NameRef::Parts { all, last } = store.name(0).expect("it is there") else {
        panic!("8 % 3 is 2");
    };
    assert_eq!((all.collect::<Vec<_>>(), last), (vec!["éa", ""], None));
}

#[test]
fn items_are_a_list() {
    let store = store(&[8, 9, 10, 11, 13, 14]);
    let items = store.entry(0).expect("one entry").items();
    let id = |it: ItemRef| it.id();
    let all: Vec<_> = items.map(id).collect();
    assert_eq!(all, [Some(9), None, Some(11), Some(13), Some(14)]);
    assert_eq!(items.rev().map(id).collect::<Vec<_>>(), {
        let mut all = all.clone();
        all.reverse();
        all
    });
    assert_eq!((items.len(), items.is_empty()), (5, false));
    assert!(items.get(4).is_some() && items.get(5).is_none());
    let mut left = items;
    assert_eq!(left.nth(1).map(id), Some(None));
    assert_eq!(left.next_back().map(id), Some(Some(14)));
    assert_eq!((left.len(), left.get(0).map(id)), (2, Some(Some(11))));
    assert!(left.nth(2).is_none() && left.is_empty());
    assert!(left.next().is_none() && left.next_back().is_none());
    assert!(items.clone().nth(usize::MAX).is_none());
}

#[test]
fn an_owned_copy_has_blocks_of_its_own() {
    let store = store(&[8, 9, 10, 11, 200, 21, 22, 23, 77, 16, 19]);
    let entries = (0..).map_while(|at| store.entry(at));
    let all: Vec<(Entry, u64)> = entries
        .map(|it| {
            let own = it.to_owned();
            assert!(own.bytes.is_empty() || own.bytes.as_ptr() != it.bytes().as_ptr());
            (own, it.number())
        })
        .collect();
    let names: Vec<Name> = (0..3)
        .filter_map(|at| store.name(at).map(NameRef::to_owned))
        .collect();
    let first = store.entry(0).map(EntryRef::to_owned);
    drop(store);
    assert_eq!(first.as_ref(), Some(&all[0].0));
    assert!(all.iter().map(|it| &it.0.name).eq(&names));
    for (own, number) in all {
        assert!(own.slots[0].is_none() && own.key[1..] == [1, 2, 3]);
        // A short one that is Rust's can also have the methods of its view.
        for it in own.items.iter().chain(&own.first) {
            let expected = next(it.id.map_or(5, u64::from), hash(it.name.as_bytes()));
            assert_eq!(it.number(), expected);
            assert!(it.is_same(it));
        }
        assert_ne!(number, 0);
    }
}

#[test]
fn a_method_of_a_view_takes_rusts_own() {
    let store = store(&[8, 9, 13]);
    let entry = store.entry(0).expect("one entry");
    let item = entry.item(13).expect("it has one");
    let mut own = Item {
        id: Some(13),
        name: "éb".into(),
    };
    assert!(item.is_same(&own) && own.is_same(&item.to_owned()));
    own.id = None;
    assert!(!item.is_same(&own));
    assert!(entry.item(14).is_none());
}

#[test]
fn rust_changes_what_it_has_just_as_mir() {
    let mut store = store(&[8, 9]);
    let tile = Tile {
        weight: Weight::Heavy(u64::MAX),
        shape: Shape::Line {
            width: 255,
            to: u32::MAX,
        },
        level: Level::Low,
        owner: None,
        spans: [None, NonZero::new(3)],
    };
    for (shape, owner) in [
        (tile.shape, None),
        (Shape::Dot(true), NonZero::new(1)),
        (Shape::Empty, NonZero::new(u32::MAX)),
        (Shape::Dot(false), None),
    ] {
        let tile = Tile {
            weight: match owner {
                Some(_) => Weight::Light,
                None => tile.weight,
            },
            shape,
            owner,
            ..tile
        };
        *store.tile_mut(1).expect("there are two") = tile;
        assert_eq!(store.tile(1), Some(&tile));
        tile_number(&tile);
        store.tile_mut(1).expect("there are two").level = Level::High;
        assert_eq!(store.tiles()[1].level, Level::High);
        tile_number(&store.tiles()[1]);
    }
    assert_eq!((Level::Low as i32, Level::High as i32), (-3, 200));
}

#[test]
fn a_view_may_lead_to_what_no_reference_changes() {
    let fixed = Fixed::new(Some(1 << 40));
    let shared = &fixed;
    assert_eq!(shared.stamp().at(), Some(1 << 40));
    assert_eq!(shared.stamp().to_owned().at, fixed.stamp().at());
    assert_eq!(Fixed::new(None).stamp().at(), None);
}

#[test]
fn a_view_keeps_the_lifetime_of_its_fields() {
    let text = [3, 4, 5];
    let (field, first, own) = {
        let cutter = Cutter::new(&text, Some(1));
        let cut: CutRef = cutter.cut();
        assert_eq!(cut.field1(), Some(1));
        let own: Cut = cut.to_owned();
        (cut.field0(), cut.first(), own)
    };
    // The cutter is gone, and the text isn't.
    assert_eq!((field, first), (&text[..], Some(&3)));
    assert_eq!((own.0.as_ptr(), own.1), (text.as_ptr(), Some(1)));
}

#[test]
#[cfg_attr(target_family = "wasm", ignore = "it has no threads")]
fn threads_share_a_view() {
    let store = store(&[8, 9, 10, 11, 12, 13]);
    // A `Store` isn't `Sync`, as its gauge isn't, but its entries are.
    let entry = store.entry(0).expect("one entry");
    let number = entry.number();
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(move || assert_eq!(entry_number(entry), number));
        }
    });
}
