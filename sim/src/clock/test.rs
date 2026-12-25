use super::RelativeClock;

#[test]
fn only_the_next_timer_fires_without_skew() {
    let mut clock = RelativeClock::new(2, 0);
    let deadlines = [Some(10), Some(7)];
    assert_eq!(clock.next_fire(0, &deadlines), None);
    assert_eq!(clock.next_fire(1, &deadlines), Some(7));
    assert_eq!(clock.until_next(&deadlines), Some(7));
    clock.reach(1, 7);
    assert_eq!([clock.now(0), clock.now(1)], [7, 7]);
}

#[test]
fn a_clock_runs_ahead_by_the_skew_at_most() {
    let mut clock = RelativeClock::new(2, 3);
    assert_eq!(clock.next_fire(0, &[Some(10), Some(7)]), Some(10));
    assert_eq!(clock.next_fire(0, &[Some(11), Some(7)]), None);
    clock.reach(0, 10);
    assert_eq!([clock.now(0), clock.now(1)], [10, 7]);
    // One that is behind still fires at its own time.
    assert_eq!(clock.next_fire(1, &[None, Some(8)]), Some(8));
}

#[test]
fn a_deadline_in_the_past_fires_now() {
    let mut clock = RelativeClock::new(1, 0);
    clock.pass(5);
    assert_eq!(clock.next_fire(0, &[Some(2)]), Some(5));
}

#[test]
fn rebasing_keeps_the_differences() {
    let mut clock = RelativeClock::new(2, 3);
    clock.reach(0, 10);
    assert_eq!(clock.rebase(), 7);
    assert_eq!([clock.now(0), clock.now(1)], [3, 0]);
    assert_eq!(clock.rebase(), 0);
}
