//! Whether an answer still counts for the front or the judge that asked, as moq's `ask`, `standing`, `stale` and `alternate_stale` have it.
//! In a script, a route that changes voids what it was asked, so few of these cases come up there. Nor does the end of the origin.

use moq_origin::{
    Asked, Bounds, End, Limits, Link, Origin, Reach, Routes, Sample, Seat, Server, Sight, Told,
    Verdict, Way,
};

const SIGHT: Sight = Sight {
    exclude: None,
    is_local: false,
    is_upstream: false,
    max_hops: None,
    is_own: false,
    node: None,
};

/// What a session says of its stream.
fn told(identity: &str, cost: u64) -> Told {
    Told {
        identity: identity.to_string(),
        is_minted: false,
        epoch: 0,
        hops: Vec::new(),
        cost,
        auth: None,
        via: 0,
        peer: None,
        node: None,
        is_primary: false,
        lowest: None,
        above: 0,
        showing: 0,
        is_draining: false,
        is_available: true,
        is_marked: false,
    }
}

fn announce(routes: &mut Routes, told: Told, server: Server) -> u64 {
    let limits = Limits {
        closed: Vec::new(),
        veiled: Vec::new(),
        exact: None,
        is_alone: false,
    };
    let origin = Origin {
        below: 0,
        server,
        link: Link::Peer,
        priority: 0,
        is_local: false,
        is_shown: true,
    };
    routes
        .announce("live", told, limits, origin)
        .expect("a path and an identity")
}

fn table() -> Routes {
    Routes::new(Bounds {
        fronts: 4,
        has_standby: true,
    })
}

// ---- A front

/// The same for this run of its publisher.
fn run(identity: &str, cost: u64, epoch: u64) -> Told {
    Told {
        epoch,
        ..told(identity, cost)
    }
}

fn front(routes: &mut Routes) -> u64 {
    match routes.request("live", SIGHT, Link::Peer, None, false) {
        Some(Seat::New(front)) => front,
        seat => panic!("{seat:?}"),
    }
}

const FIRST: (&str, bool) = ("first", false);

#[test]
fn only_the_best_route_refuses_for_the_front() {
    let mut routes = table();
    let best = announce(&mut routes, told("first", 1), Server::Session);
    let other = announce(&mut routes, told("first", 9), Server::Session);
    let front = front(&mut routes);
    assert!(routes.is_best(front, best, &[]));
    assert!(!routes.is_best(front, other, &[]));
    assert!(
        routes.is_best(front, other, &[best]),
        "the best one was tried"
    );
    assert!(!routes.is_best(front, best, &[best, other]), "none is left");
}

#[test]
fn asking_a_route_that_stands_but_serves_nothing_is_a_refusal() {
    let mut routes = table();
    let served = announce(&mut routes, told("first", 1), Server::Session);
    let nobody = announce(&mut routes, told("first", 9), Server::Nobody);
    let front = front(&mut routes);
    assert_eq!(routes.ask(front, served), Some(Way::Server));
    assert_eq!(routes.ask(front, nobody), Some(Way::Refused));
    assert!(routes.retract(nobody, End::Ended));
    assert_eq!(routes.ask(front, nobody), Some(Way::Gone));
}

#[test]
fn a_front_takes_no_answer_of_another_stream() {
    let mut routes = table();
    let route = announce(&mut routes, told("first", 1), Server::Session);
    let front = front(&mut routes);
    assert_eq!(routes.is_late(front, route, FIRST, 0, &[]), Some(false));
    // The route has moved to another stream, and is excluded, so nothing else tells.
    assert!(routes.update(route, told("second", 1)));
    assert_eq!(routes.is_late(front, route, FIRST, 0, &[route]), Some(true));
    // It has the stream again, but the front has got another one since.
    assert!(routes.update(route, told("first", 1)));
    assert!(routes.serves(front, Some(("second", false, 0))));
    assert_eq!(routes.is_late(front, route, FIRST, 0, &[route]), Some(true));
}

#[test]
fn a_front_takes_no_answer_of_an_earlier_run() {
    let mut routes = table();
    let route = announce(&mut routes, run("first", 1, 1), Server::Session);
    let front = front(&mut routes);
    assert_eq!(routes.is_late(front, route, FIRST, 1, &[]), Some(false));
    let later = announce(&mut routes, run("first", 1, 2), Server::Session);
    assert_eq!(routes.is_late(front, route, FIRST, 1, &[]), Some(true));
    assert_eq!(
        routes.is_late(front, route, FIRST, 1, &[later]),
        Some(false),
        "that one was tried"
    );
    // Even if the route has gone since. Its answer still counts for as long as nothing later has the path.
    assert!(routes.retract(route, End::Lost));
    assert_eq!(routes.is_late(front, route, FIRST, 1, &[]), Some(true));
    assert_eq!(routes.is_late(front, route, FIRST, 2, &[]), Some(false));
}

#[test]
fn another_route_of_a_front_counts_while_it_keeps_the_stream() {
    let mut routes = table();
    announce(&mut routes, told("first", 1), Server::Session);
    let other = announce(&mut routes, told("first", 9), Server::Session);
    let front = front(&mut routes);
    assert_eq!(routes.is_other_late(front, other, FIRST), Some(false));
    assert!(routes.update(other, told("second", 9)));
    assert_eq!(routes.is_other_late(front, other, FIRST), Some(true));
    assert!(routes.retract(other, End::Lost));
    assert_eq!(routes.is_other_late(front, other, FIRST), Some(true));
}

// ---- A judge

/// A judge of the stream `served`, which has asked the route of `rival`. Gives both routes and the judge.
fn asking() -> (Routes, u64, u64, u64) {
    let mut routes = table();
    let served = announce(&mut routes, told("served", 1), Server::Session);
    let rival = announce(&mut routes, told("rival", 9), Server::Session);
    let judge = routes.judge("live", ("served", false)).expect("a path");
    let sample = Sample {
        id: 1,
        sight: SIGHT,
        widest: 0,
        extent: None,
        owes: false,
        swept: 0,
        is_heard: false,
        is_news: false,
    };
    let (verdict, _) = routes.judge_looks(judge, vec![sample], 0).expect("a judge");
    assert_eq!(verdict, Verdict::Ask(rival));
    let other = routes.rival(judge).expect("it asked");
    assert_eq!(
        (other.route, other.identity.as_str(), other.asked),
        (rival, "rival", Asked::Waiting)
    );
    (routes, served, rival, judge)
}

#[test]
fn an_answer_of_the_rival_counts() {
    let (routes, served, rival, judge) = asking();
    assert_eq!(
        routes.is_judge_late(judge, rival, ("rival", false)),
        Some(false)
    );
    assert_eq!(
        routes.is_judge_late(judge, served, ("served", false)),
        Some(true),
        "it is no rival of its own"
    );
    assert_eq!(
        routes.is_judge_late(judge, served, ("rival", false)),
        Some(true),
        "that route has another stream"
    );
    assert_eq!(
        routes.is_judge_late(judge + 1, rival, ("rival", false)),
        None
    );
}

#[test]
fn an_answer_is_late_when_the_route_is_gone() {
    let (mut routes, _, rival, judge) = asking();
    assert!(routes.retract(rival, End::Lost));
    // Even before the judge heard of it.
    assert_eq!(
        routes.is_judge_late(judge, rival, ("rival", false)),
        Some(true)
    );
}

#[test]
fn an_answer_is_late_when_the_route_has_another_stream() {
    let (mut routes, _, rival, judge) = asking();
    assert!(routes.update(rival, told("later", 9)));
    assert_eq!(
        routes.is_judge_late(judge, rival, ("rival", false)),
        Some(true)
    );
    routes.judge_selects(judge, 0);
    assert_eq!(
        routes.rival(judge).map(|it| it.identity),
        Some("later".to_string())
    );
    assert_eq!(
        routes.is_judge_late(judge, rival, ("rival", false)),
        Some(true)
    );
}

#[test]
fn an_answer_is_late_when_the_judge_watches_another_stream() {
    let (mut routes, served, rival, judge) = asking();
    // The one that was watched has the path now, so there is nothing to judge.
    assert!(routes.update(served, told("served", 99)));
    routes.judge_selects(judge, 0);
    assert_eq!(routes.rival(judge), None);
    assert_eq!(
        routes.is_judge_late(judge, rival, ("rival", false)),
        Some(true)
    );
}

// ---- A listing

/// Everything at any depth.
fn all() -> Reach {
    Reach {
        root: String::new(),
        allowed: vec![String::new()],
        sight: SIGHT,
        veils: None,
        is_covering: false,
        holes: Vec::new(),
        exact: None,
        is_ranked: false,
        is_lookup: false,
    }
}

#[test]
fn a_listing_of_an_origin_that_has_ended_is_empty_and_in_sync() {
    let mut routes = table();
    announce(&mut routes, told("one", 0), Server::Session);
    let before = routes.open_list(all()).expect("a scope");
    assert_eq!(routes.pending(before), 1);
    routes.end();
    let after = routes.open_list(all()).expect("a scope");
    assert_eq!(routes.pending(after), 0);
    assert_eq!(routes.is_synced(after), Some((true, true)));
    assert!(routes.next(after).is_none());
    // What the other one has yet to read stays.
    assert_eq!(
        routes.next(before).map(|it| it.name),
        Some("live".to_string())
    );
    routes.close_list(after);
}
