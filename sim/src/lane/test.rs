use super::Lane;

#[test]
fn a_full_lane_has_its_sender_wait() {
    let mut lane = Lane::<u64>::new(None, false, 0);
    assert_eq!(lane.offer(b"hello", 3), 3);
    lane.fin = true;
    assert!(lane.can_deliver() && !lane.can_write(3) && !lane.ends_now());
    lane.bytes.clear();
    // The end comes only after the rest.
    assert!(!lane.can_deliver() && lane.can_write(3) && !lane.ends_now());
    assert_eq!(lane.offer(b"lo", 3), 2);
    lane.bytes.clear();
    assert!(lane.can_deliver() && lane.ends_now());
}

#[test]
fn a_held_lane_delivers_nothing() {
    let mut lane = Lane::<u64>::new(None, false, 0);
    lane.offer(b"hello", 9);
    lane.is_held = true;
    assert!(!lane.can_deliver());
}

#[test]
fn a_refused_lane_is_over_once() {
    let mut lane = Lane::<u64>::new(None, false, 0);
    lane.offer(b"hello", 9);
    lane.reset = Some(1);
    assert!(lane.can_cut());
    assert!(lane.refuse(7));
    assert!(!lane.refuse(8));
    assert_eq!((lane.stop, lane.bytes.len()), (Some(7), 0));
    assert!(!lane.can_deliver() && !lane.can_cut());
}
