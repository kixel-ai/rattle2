//! The store and `Bytes`, from safe Rust.

use rattle_slab::{Cache, SliceRef, StreamSlab, frame_bytes, piece_bytes};

#[test]
fn a_piece_is_12_bytes() {
    assert_eq!(size_of::<SliceRef>(), 12);
}

#[test]
fn bytes_outlive_their_slab() {
    let mut store = StreamSlab::new(8, 1);
    let piece = store.append(b"abc").expect("room");
    let bytes = piece_bytes(&store, &piece).expect("ours");
    store.release(piece);
    let other = store.append(b"xyz").expect("room");
    assert_eq!(store.get(&other), Some(&b"xyz"[..]));
    assert_eq!(bytes, &b"abc"[..]);
}

/// A reader's slab is used again only once the reader is done.
#[test]
fn a_reader_keeps_its_slab() {
    let mut store = StreamSlab::new(4, 2);
    let mut frame = store.append(b"abcd").expect("room");
    let reader = store.slice(&frame, 1, 2).expect("2 bytes");
    assert!(store.slice(&frame, 3, 2).is_none(), "only 1 byte is left");
    assert_eq!(store.extend(&mut frame, b"e"), 0, "the slab is full");
    store.release(frame);
    let other = store.append(b"wxyz").expect("the second slab");
    assert!(store.append(b"!").is_none(), "both slabs have readers");
    assert_eq!(store.get(&reader), Some(&b"bc"[..]));
    store.release(reader);
    let again = store.append(b"!").expect("the first slab");
    assert_eq!(store.get(&other), Some(&b"wxyz"[..]));
    assert_eq!(store.get(&again), Some(&b"!"[..]));
    assert_eq!(store.allocated(), 8);
    store.release(other);
    store.release(again);
    store.trim();
    assert_eq!(store.allocated(), 0);
}

/// What io_uring does: the kernel fills the rest of a slab, and then the owner publishes it.
#[test]
fn a_socket_fills_the_tail() {
    let mut store = StreamSlab::new(8, 1);
    let tail = store.tail(1).expect("room");
    assert_eq!(tail, [0; 8]);
    tail[..5].copy_from_slice(b"hello");
    let piece = store.publish(5).expect("5 bytes");
    assert_eq!(store.get(&piece), Some(&b"hello"[..]));
    assert_eq!(store.tail(1).map(|tail| tail.len()), Some(3));
    assert!(store.publish(4).is_none());
}

/// `publish` takes only what the last `tail` lent, and only if those bytes are still there.
#[test]
fn a_stale_tail_is_not_published() {
    let mut store = StreamSlab::new(16, 4);
    let old = store.append(b"old").expect("room");
    store.tail(1).expect("room")[..3].copy_from_slice(b"new");
    store.release(old);
    assert!(store.publish(3).is_none(), "the slab was emptied");
    let over = store.append(b"overwritten").expect("room");
    store.release(over);
    let same = store.append(b"old").expect("room");
    assert!(
        store.publish(3).is_none(),
        "it is as full as before, but the bytes are gone"
    );
    store.release(same);

    let mut frame = store.append(b"a").expect("room");
    store.tail(1).expect("room");
    assert_eq!(store.extend(&mut frame, b"b"), 1);
    assert!(store.publish(1).is_none(), "`b` is there");

    store.tail(1).expect("room")[0] = b'c';
    let other = store.append_whole(b"other").expect("another slab");
    store.release(other);
    let piece = store.publish(1).expect("nothing happened to this slab");
    assert_eq!(store.get(&piece), Some(&b"c"[..]));
    assert!(store.publish(1).is_none(), "it was published before");

    store.release(frame);
    store.release(piece);
    store.tail(1).expect("room");
    store.trim();
    assert!(store.publish(1).is_none(), "the slab was freed");
}

/// Whole frames and streams have slabs of their own, but not when there is no other.
#[test]
fn lanes_share_an_empty_slab() {
    let mut store = StreamSlab::new(8, 1);
    for _ in 0..3 {
        let piece = store.append(b"stream").expect("the slab");
        assert!(store.append_whole(b"whole").is_none(), "it has a reader");
        store.release(piece);
        let piece = store.append_whole(b"whole").expect("the same slab");
        assert!(store.append(b"stream").is_none(), "it has a reader");
        store.release(piece);
        store.tail(1).expect("the same slab");
    }
    assert_eq!(store.allocated(), 8);
}

#[test]
fn trim_leaves_room_in_use() {
    let mut store = StreamSlab::new(64, 100);
    let mut pieces = Vec::new();
    for _ in 0..16 {
        pieces.push(store.append(b"abcd").expect("room"));
        pieces.push(store.append_whole(b"efgh").expect("room"));
        store.trim();
    }
    assert_eq!(store.allocated(), 128);
}

/// A piece of another store is refused or answers with that store's bytes, but never reads out of bounds.
#[test]
fn a_foreign_piece_stays_in_bounds() {
    let mut large = StreamSlab::new(64, 2);
    let mut small = StreamSlab::new(4, 1);
    let foreign = large.append(&[7; 64]).expect("room");
    assert_eq!(small.get(&foreign), None);
    let ours = small.append(b"abcd").expect("room");
    assert_eq!(small.get(&foreign), None);
    small.release(foreign);
    drop(ours);
}

#[test]
fn a_frame_is_in_chunks() {
    let mut cache = Cache::new(4, 8, 1 << 20);
    let track = cache.open().expect("a track");
    let group = cache.begin(track).expect("a group");
    assert!(cache.frame(group, 0).is_none(), "no chunk yet");
    let mut left = &b"hello world"[..];
    while !left.is_empty() {
        let count = cache.append(group, left) as usize;
        assert_ne!(count, 0);
        left = &left[count..];
    }
    let grows = cache.frame(group, 0).expect("chunks");
    assert!(!grows.is_finished());
    assert_eq!(frame_bytes(&cache, group, 0), None, "it may still grow");
    assert!(cache.finish(group));
    assert!(cache.frame(group, 0).is_some_and(|it| it.is_finished()));
    assert!(cache.push(group, b"next"));
    assert!(cache.push(group, b""));
    assert!(!cache.push(group, b"more than a slab"));
    assert_eq!(
        frame_bytes(&cache, group, 0).as_deref(),
        Some(&b"hello world"[..])
    );
    assert_eq!(frame_bytes(&cache, group, 1).as_deref(), Some(&b"next"[..]));
    assert_eq!(frame_bytes(&cache, group, 2).as_deref(), Some(&b""[..]));
    assert_eq!(frame_bytes(&cache, group, 3), None);
}
