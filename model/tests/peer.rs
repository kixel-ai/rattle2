//! The map for a peer's keys.

use rattle_model::PeerMap;

#[test]
fn keeps_the_order() {
    let mut map = PeerMap::new().expect("random numbers");
    for index in 0..200_u64 {
        assert_eq!(map.insert(&index.to_le_bytes(), index), None);
    }
    assert_eq!(map.len(), 200);
    assert_eq!(map.insert(&0_u64.to_le_bytes(), 7), Some(0));
    assert_eq!(map.remove(&1_u64.to_le_bytes()), Some(1));
    assert_eq!(map.get(&1_u64.to_le_bytes()), None);
    // The first was put in again, and is the newest.
    for index in (2..200_u64).chain([0]) {
        assert_eq!(map.pop(), Some(index.to_le_bytes().to_vec()));
    }
    assert!(map.is_empty());
    assert_eq!(map.pop(), None);
}

#[test]
fn takes_any_bytes() {
    let mut map = PeerMap::new().expect("random numbers");
    let keys: [&[u8]; 5] = [b"", b"\0", b"\0\0", &[0xff; 300], "é".as_bytes()];
    for (key, value) in keys.into_iter().zip(0..) {
        assert_eq!(map.insert(key, value), None);
    }
    for (key, value) in keys.into_iter().zip(0..) {
        assert_eq!(map.get(key), Some(value));
    }
}
