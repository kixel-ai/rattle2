//! What safe Rust can do wrong with a machine, such as answering for a route that nobody asked, and who serves a track when a route goes.

use moq_origin::{Candidate, Config, Id, Kind, Machine, Order, Why};

const SECOND: u64 = 1_000_000_000;
const PASSING: Why = Why::Said {
    number: 7,
    kind: Kind::Passing,
};
const FINAL: Why = Why::Said {
    number: 8,
    kind: Kind::Final,
};

fn config() -> Config {
    Config {
        linger: SECOND,
        has_standby: true,
        tracks: 2,
        alternates: 2,
    }
}

/// A route whose broadcast is the same as that of the others.
fn route(route: u64) -> Candidate {
    Candidate {
        route,
        is_local: false,
        is_carried: true,
        is_claim: false,
        is_draining: false,
    }
}

fn orders(machine: &mut Machine) -> Vec<Order> {
    std::iter::from_fn(|| machine.next()).collect()
}

/// Has this route serve, and gives its source.
fn serve(machine: &mut Machine, by: u64) -> u64 {
    machine.selected(&[], Some(route(by)), false, false);
    let source = machine.attached(by).expect("it was asked");
    orders(machine);
    source
}

/// A machine whose route 1 serves a track that somebody reads.
fn reading() -> (Machine, u64, Id) {
    let mut machine = Machine::new(config());
    let source = serve(&mut machine, 1);
    let track = machine.open_track(false, None, 0).expect("a place");
    machine.wanted(track);
    assert!(orders(&mut machine).contains(&Order::Query { track, source }));
    machine.track_info(track, source, false, Ok(0));
    assert_eq!(orders(&mut machine), [Order::Splice { track, source }]);
    (machine, source, track)
}

#[test]
fn an_answer_that_nobody_waits_for_changes_nothing() {
    let (mut machine, source, track) = reading();
    let before = machine.view(track);
    assert_eq!(machine.attached(1), None, "so Rust closes it");
    assert_eq!(machine.attached(9), None);
    assert_eq!(machine.alternate_attached(9), None);
    machine.refused(1, FINAL, true);
    machine.alternate_refused(9);
    machine.source_closed(source + 1);
    machine.track_info(track, source, false, Err(FINAL));
    machine.track_ended(track, source + 1, false, Some(FINAL), true);
    assert_eq!(machine.view(track), before);
    assert_eq!(orders(&mut machine), []);
}

#[test]
fn an_old_track_is_not_the_one_in_its_place() {
    let (mut machine, source, old) = reading();
    machine.unwanted(old, 0);
    let track = machine.open_track(false, Some(old), 0).expect("its place");
    assert_eq!(track.slot, old.slot);
    machine.wanted(track);
    orders(&mut machine);
    let before = machine.view(track);
    machine.track_info(old, source, false, Ok(0));
    machine.unwanted(old, 0);
    machine.forgotten(old);
    let nowhere = Id {
        slot: u32::MAX,
        serial: track.serial,
    };
    machine.forgotten(nowhere);
    assert_eq!((machine.view(old), machine.view(nowhere)), (None, None));
    assert_eq!(machine.view(track), before);
    assert_eq!(orders(&mut machine), []);
}

#[test]
fn there_are_as_many_tracks_as_it_was_told() {
    let (mut machine, _, track) = reading();
    let other = machine.open_track(true, None, 0).expect("another place");
    assert_eq!(machine.open_track(false, None, 0), None);
    machine.forgotten(track);
    assert_eq!(machine.open_track(false, None, 0), None, "it is still read");
    machine.forgotten(other);
    assert!(machine.open_track(false, None, 0).is_some());
}

#[test]
fn an_end_gives_back_each_source_once() {
    let (mut machine, source, track) = reading();
    machine.alternates(vec![route(2)]);
    let other = machine.alternate_attached(2).expect("it was asked");
    orders(&mut machine);
    machine.close();
    let mut last = orders(&mut machine);
    let sources: Vec<_> = last
        .extract_if(.., |it| matches!(it, Order::Detach { .. }))
        .map(|it| match it {
            Order::Detach { source, .. } => source,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(sources, [source, other]);
    let why = None;
    assert_eq!(
        last,
        [Order::End(Why::Closed), Order::Release { track, why }]
    );
    machine.close();
    machine.wanted(track);
    machine.selected(&[], Some(route(3)), false, false);
    assert_eq!((machine.attached(3), machine.is_over()), (None, true));
    assert_eq!(orders(&mut machine), []);
}

/// The new source has refused the track, so that is the verdict once the old copy is gone.
#[test]
fn a_closing_source_that_was_replaced_leaves_nobody_waiting() {
    let (mut machine, first, track) = reading();
    let second = serve(&mut machine, 3);
    machine.track_info(track, second, false, Err(FINAL));
    let view = machine.view(track).expect("a track");
    assert_eq!(view.spliced, Some(first), "it goes on with the old copy");
    orders(&mut machine);
    machine.track_ended(track, first, true, Some(PASSING), false);
    let why = FINAL;
    assert!(orders(&mut machine).contains(&Order::Abort { track, why }));
}

/// One route may be asked twice at once: to serve, and for a track's standby.
#[test]
fn a_standby_that_nobody_needs_leaves_the_request_to_serve() {
    let (mut machine, _, _) = reading();
    machine.alternates(vec![route(2)]);
    assert!(orders(&mut machine).contains(&Order::RequestAlternate(2)));
    machine.selected(&[], Some(route(2)), false, false);
    assert_eq!(orders(&mut machine), [Order::Request(2)]);
    machine.alternates(vec![route(1)]);
    let last = orders(&mut machine);
    assert!(last.contains(&Order::AbandonAlternate(2)));
    assert!(!last.contains(&Order::Abandon(2)));
    assert_eq!(machine.alternate_attached(2), None);
    assert!(machine.attached(2).is_some(), "it is still asked to serve");
}
