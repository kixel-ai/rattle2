use super::{Order, PacketFabric};

#[test]
fn a_bag_forgets_in_which_order_packets_were_sent() {
    let [mut one, mut other] = [0; 2].map(|_| PacketFabric::new(Order::Any));
    for it in [1, 2, 2] {
        assert!(one.send(0, 1, it, 1));
    }
    for it in [2, 1, 2] {
        assert!(other.send(0, 1, it, 1));
    }
    assert_eq!(one, other);
    // Equal packets are one choice.
    assert_eq!(one.ways().collect::<Vec<_>>(), [(0, 1, 2)]);
    assert_eq!(one.take(0, 1, 1), Some(2));
    assert_eq!(one.take(0, 1, 1), Some(2));
    assert_eq!(one.take(0, 1, 1), None);
    assert_eq!(one.take(0, 1, 0), Some(1));
    assert!(one.is_empty());
    assert_eq!(one, PacketFabric::new(Order::Any));
}

#[test]
fn a_queue_keeps_the_order() {
    let mut fabric = PacketFabric::new(Order::Mostly);
    for it in [3, 1, 2] {
        fabric.send(0, 1, it, 1);
    }
    assert!(fabric.duplicate(0, 1, 0));
    assert!(!fabric.duplicate(1, 0, 0));
    assert_eq!(fabric.take(0, 1, 1), Some(1));
    let rest = std::iter::from_fn(|| fabric.take(0, 1, 0));
    assert_eq!(rest.collect::<Vec<_>>(), [3, 2, 3]);
}

#[test]
fn a_cut_loses_both_ways_until_it_heals() {
    let mut fabric = PacketFabric::new(Order::Any);
    for (from, to) in [(0, 1), (1, 0), (1, 2)] {
        fabric.send(from, to, 7, 1);
    }
    fabric.cut(1, 0);
    assert!(!fabric.is_up(0, 1));
    assert!(!fabric.send(0, 1, 8, 1));
    assert_eq!(fabric.ways().collect::<Vec<_>>(), [(1, 2, 1)]);
    fabric.heal(0, 1);
    assert!(fabric.send(1, 0, 8, 1));
}

#[test]
fn a_black_hole_takes_the_large_ones() {
    let mut fabric = PacketFabric::new(Order::Any);
    fabric.black_hole(1200);
    assert!(!fabric.send(0, 1, 7, 1201));
    assert!(fabric.send(0, 1, 7, 1200));
}
