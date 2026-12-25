//! Which tracks each side says that a broadcast has. Time is tokio's, as in `control`.

use super::announce::{WAYS, both, endpoint, producer, route};
use super::control::run;
use super::driver::Outcome;
use super::{
    Driver, Ours, Theirs, connect, during, link, named, read_theirs, until, write_ours,
    write_theirs,
};
use moq_net::broadcast::{Consumer, Kind, Listed as Info, Tracks, TracksEvent, TracksOptions};
use moq_net::origin::{Producer, RouteOptions};
use moq_net::track::{Range, Subscription};
use moq_net::{Error, Retry, StreamError, Timescale, datagram, session, track};
use moq_session::{DatagramTrack, Endpoint, Identity, Listed, Origin, Rights, Start, Stream};
use std::time::Duration;

/// What either side reads: `+name` with what the track says of itself, `-name`, `~name` if it finished, `synced`,
/// `incomplete`, `end`, or why there is no more. A track of datagrams has `d:` before its name.
fn ours(news: Listed, name: &str) -> String {
    let named = |kind| match kind {
        moq_session::Kind::Track => name.to_string(),
        moq_session::Kind::Datagrams => format!("d:{name}"),
    };
    match news {
        Listed::Track(it) => format!(
            "+{name} {} {:?} {:?} {} {:?}",
            it.priority, it.timescale, it.max_age, it.is_compressed, it.refresh_ratio
        ),
        Listed::Datagrams {
            priority,
            timescale,
        } => format!("+d:{name} {priority} {timescale:?}"),
        Listed::Removed(kind) => format!("-{}", named(kind)),
        Listed::Finished(kind) => format!("~{}", named(kind)),
        Listed::Synced => "synced".into(),
        Listed::Incomplete => "incomplete".into(),
        Listed::Ended => "end".into(),
        Listed::Refused(code) => format!("refused {code:#x}"),
    }
}

fn theirs(news: Result<Option<TracksEvent>, Error>) -> String {
    let named = |kind: Kind, name: &str| match kind {
        Kind::Track => name.to_string(),
        Kind::Datagrams => format!("d:{name}"),
        _ => unreachable!(),
    };
    match news {
        Ok(Some(TracksEvent::Added { name, info, .. })) => match info {
            Info::Track(it) => format!(
                "+{name} {} {:?} {:?} {} {:?}",
                it.priority,
                it.timescale.map(|it| it.as_u64()),
                it.max_age.map(|it| it.as_millis() as u64),
                it.compression == track::Compression::Deflate,
                it.refresh.ratio
            ),
            Info::Datagrams(it) => format!(
                "+d:{name} {} {:?}",
                it.priority,
                it.timescale.map(|it| it.as_u64())
            ),
            _ => unreachable!(),
        },
        Ok(Some(TracksEvent::Removed { kind, name, .. })) => format!("-{}", named(kind, &name)),
        Ok(Some(TracksEvent::Finished { kind, name, .. })) => format!("~{}", named(kind, &name)),
        Ok(Some(TracksEvent::Synced)) => "synced".into(),
        Ok(Some(TracksEvent::Incomplete)) => "incomplete".into(),
        Ok(Some(_)) => unreachable!(),
        Ok(None) => "end".into(),
        Err(error) => format!("refused {error}"),
    }
}

/// Offers a new track of datagrams of ours.
pub fn feed(
    endpoint: &mut Endpoint,
    path: &str,
    identity: &Identity,
    name: &str,
    priority: i8,
    timescale: Option<u64>,
) -> DatagramTrack {
    let track = endpoint.open_datagrams().unwrap();
    assert!(endpoint.publish_datagrams(path, identity, name, priority, timescale, track));
    track
}

/// The next that we hear of a listing.
async fn hear(driver: &mut Driver, stream: Stream) -> String {
    let news = until(driver, |it| {
        let news = it.endpoint.listed(stream)?;
        Some(ours(news, it.endpoint.listed_name(stream)))
    })
    .await;
    assert_eq!(driver.closed, None);
    news
}

/// The next that they do.
async fn heard(driver: &mut Driver, tracks: &mut Tracks) -> String {
    let news = during(driver, tracks.next()).await;
    assert_eq!(driver.closed, None);
    theirs(news)
}

const PLAIN: &str = "0 None None false None";

pub fn serves(origin: &Producer, forwards: bool) -> Theirs<'_> {
    Theirs {
        publish: Some(origin),
        subscribe: Some(origin),
        is_relay: forwards,
    }
}

/// Their copy of our broadcast.
pub async fn found(driver: &mut Driver, origin: &Producer, path: &str) -> Consumer {
    let mut follow = origin.consume().follow(path, None).unwrap();
    let found = during(driver, follow.available()).await;
    found.unwrap().unwrap()
}

#[test]
fn we_hear_what_they_have() {
    for (is_client, room, forwards) in WAYS {
        for identity in [None, Some("one")] {
            run(async {
                let origin = producer(forwards);
                let route = route(&origin, "a/b", "one", 1);
                let broadcast = route.broadcast();
                let info = track::Info::default()
                    .with_timescale(Timescale::MILLI)
                    .with_max_age(Duration::from_secs(3))
                    .with_priority(9)
                    .with_refresh(track::Refresh::default().with_ratio(4))
                    .with_compression(track::Compression::Deflate);
                let video = broadcast.create_track("v", info).unwrap();
                let info = datagram::Info::default()
                    .with_timescale(Timescale::MILLI)
                    .with_priority(-2);
                // A track of each kind may have one name.
                let inputs = broadcast.create_datagrams("v", info).unwrap();
                let theirs = serves(&origin, forwards);
                let (_session, mut driver) =
                    link(theirs, is_client, room, endpoint(7, forwards)).await;
                let stream = driver
                    .endpoint
                    .list("a/b", identity.map(named).as_ref())
                    .unwrap();
                let mut first = [
                    hear(&mut driver, stream).await,
                    hear(&mut driver, stream).await,
                ];
                first.sort();
                assert_eq!(
                    first,
                    [
                        "+d:v -2 Some(1000)",
                        "+v 9 Some(1000) Some(3000) true Some(4)"
                    ]
                );
                assert_eq!(hear(&mut driver, stream).await, "synced");

                let long = "x".repeat(300);
                let plain = track::Info::default().with_max_age(None);
                let audio = broadcast.create_track(&*long, plain).unwrap();
                assert_eq!(hear(&mut driver, stream).await, format!("+{long} {PLAIN}"));
                drop(video);
                assert_eq!(hear(&mut driver, stream).await, "-v");
                drop(audio.finish().unwrap());
                assert_eq!(hear(&mut driver, stream).await, format!("~{long}"));
                inputs.finish();
                assert_eq!(hear(&mut driver, stream).await, "~d:v");
                broadcast.close();
                assert_eq!(hear(&mut driver, stream).await, "end");
                assert!(driver.endpoint.listed(stream).is_none());
            });
        }
    }
}

#[test]
fn they_hear_what_we_have() {
    for (is_client, room, forwards) in WAYS {
        run(async {
            let origin = producer(forwards);
            let mut endpoint = endpoint(7, forwards);
            let video = endpoint.open_track().unwrap();
            let info = moq_session::Info {
                priority: 9,
                ..moq_session::Info::new()
            };
            assert!(endpoint.publish("a/b", &named("one"), "v", info, video));
            let feed = feed(&mut endpoint, "a/b", &named("one"), "v", -2, Some(1000));
            assert!(endpoint.announce("a/b", &named("one"), 1));
            let theirs = serves(&origin, forwards);
            let (_session, mut driver) = link(theirs, is_client, room, endpoint).await;
            let remote = found(&mut driver, &origin, "a/b").await;
            let options = {
                let mut options = TracksOptions::default();
                options.resync = true;
                options
            };
            let mut tracks = remote.tracks_with(options).unwrap();
            for wanted in ["+v 9 None None false None", "+d:v -2 Some(1000)", "synced"] {
                assert_eq!(heard(&mut driver, &mut tracks).await, wanted);
            }
            let long = "x".repeat(300);
            let audio = driver.endpoint.open_track().unwrap();
            let info = moq_session::Info::new();
            assert!(
                driver
                    .endpoint
                    .publish("a/b", &named("one"), &long, info, audio)
            );
            assert_eq!(
                heard(&mut driver, &mut tracks).await,
                format!("+{long} {PLAIN}")
            );

            // There may be others, and then these are all.
            assert!(driver.endpoint.set_complete("a/b", &named("one"), false));
            assert_eq!(heard(&mut driver, &mut tracks).await, "incomplete");
            assert!(driver.endpoint.set_complete("a/b", &named("one"), true));
            assert_eq!(heard(&mut driver, &mut tracks).await, "synced");

            // What it listed can be had.
            write_ours(&mut driver.endpoint, audio, 0);
            let asked = Subscription::default().with_ranges([Range::ALL]);
            let subscribing = remote.track(&*long).unwrap().subscribe(asked);
            let mut reader = during(&mut driver, subscribing).await.unwrap();
            assert_eq!(during(&mut driver, read_theirs(&mut reader)).await, Some(0));

            driver.endpoint.finish_track(audio);
            driver.endpoint.close_track(audio);
            assert_eq!(heard(&mut driver, &mut tracks).await, format!("~{long}"));
            driver.endpoint.close_track(video);
            assert_eq!(heard(&mut driver, &mut tracks).await, "-v");
            driver.endpoint.finish_datagrams(feed);
            assert_eq!(heard(&mut driver, &mut tracks).await, "~d:v");
            assert!(driver.endpoint.unannounce("a/b", &named("one")));
            assert_eq!(heard(&mut driver, &mut tracks).await, "end");
        });
    }
}

/// We read a track that their listing named.
#[test]
fn we_get_what_they_listed() {
    run(async {
        let origin = producer(false);
        let route = route(&origin, "a/b", "one", 1);
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        let stream = driver.endpoint.list("a/b", None).unwrap();
        assert_eq!(hear(&mut driver, stream).await, "synced");
        let info = track::Info::default().with_max_age(None);
        let track = route.broadcast().create_track("late", info).unwrap();
        write_theirs(&track, 0);
        assert_eq!(hear(&mut driver, stream).await, format!("+late {PLAIN}"));
        let sink = driver.endpoint.open_track().unwrap();
        let mut reader = Ours::new(&mut driver.endpoint, sink);
        let asked = driver
            .endpoint
            .subscribe("a/b", None, "late", Start::Oldest, None, 0, sink);
        assert!(asked.is_some());
        until(&mut driver, |it| {
            (reader.read(&mut it.endpoint) == [0]).then_some(())
        })
        .await;
    });
}

/// Their relay passes on what we have to another one of ours.
#[test]
fn their_relay_carries_our_tracks_to_us() {
    for (room, forwards) in [(1 << 20, false), (1 << 20, true), (60, true)] {
        run(async {
            let relay = producer(true);
            let theirs = || serves(&relay, forwards);
            let (_first, mut publisher) = link(theirs(), false, room, endpoint(7, forwards)).await;
            let (_second, mut reader) = link(theirs(), false, room, endpoint(8, forwards)).await;
            assert!(reader.endpoint.want("a"));
            assert!(publisher.endpoint.announce("a/b", &named("one"), 1));
            let first = feed(&mut publisher.endpoint, "a/b", &named("one"), "v", 0, None);
            both(&mut publisher, &mut reader, |it| {
                it.endpoint.announced().is_some()
            })
            .await;
            let stream = reader.endpoint.list("a/b", Some(&named("one"))).unwrap();
            let mut said: Vec<String> = Vec::new();
            let mut becomes = async |publisher: &mut Driver, wanted: &[&str]| {
                both(publisher, &mut reader, |it| {
                    while let Some(news) = it.endpoint.listed(stream) {
                        said.push(ours(news, it.endpoint.listed_name(stream)));
                    }
                    said.len() >= wanted.len()
                })
                .await;
                assert_eq!(said, wanted);
                said.clear();
                assert_eq!((publisher.closed, reader.closed), (None, None));
            };
            becomes(&mut publisher, &["+d:v 0 None", "synced"]).await;
            let other = feed(&mut publisher.endpoint, "a/b", &named("one"), "w", 1, None);
            becomes(&mut publisher, &["+d:w 1 None"]).await;
            publisher.endpoint.finish_datagrams(first);
            becomes(&mut publisher, &["~d:v"]).await;
            publisher.endpoint.unpublish_datagrams(other);
            becomes(&mut publisher, &["-d:w"]).await;
        });
    }
}

/// Theirs loses the way to those who list its tracks, and finds it again.
#[test]
fn we_hear_that_theirs_is_incomplete() {
    for (is_client, room) in [(true, 1 << 20), (false, 60)] {
        run(async {
            let origin = producer(false);
            let route = route(&origin, "a/b", "one", 1);
            let lister = route.broadcast().requests().lister().unwrap();
            lister.synced();
            let (_session, mut driver) = connect(Some(&origin), is_client, room).await;
            let stream = driver.endpoint.list("a/b", None).unwrap();
            assert_eq!(hear(&mut driver, stream).await, "synced");
            lister.abort(Error::Stream(StreamError::Unroutable));
            assert_eq!(hear(&mut driver, stream).await, "incomplete");
            let _late = route
                .broadcast()
                .create_track("late", track::Info::default());
            route.set_cost(2).unwrap();
            assert!(hear(&mut driver, stream).await.starts_with("+late "));
            lister.synced();
            assert_eq!(hear(&mut driver, stream).await, "synced");
        });
    }
}

/// Past the limit of either side, only the listing ends.
#[test]
fn a_listing_has_a_limit_on_both_sides() {
    const MOST: usize = 10;
    for tracks in [MOST, MOST + 1] {
        run(async {
            let origin = producer(false);
            let route = route(&origin, "a/b", "one", 1);
            let _tracks: Vec<_> = (0..tracks)
                .map(|it| {
                    route
                        .broadcast()
                        .create_track(it.to_string(), track::Info::default())
                })
                .collect();
            let mut config = super::announce::config(7, false);
            config.origin = Origin {
                tracks: MOST,
                ..config.origin
            };
            let endpoint =
                Endpoint::with_config(1 << 20, 4096, 256, config, Rights::all(), None, None);
            let (_session, mut driver) =
                link(serves(&origin, false), true, 1 << 20, endpoint).await;
            let stream = driver.endpoint.list("a/b", None).unwrap();
            let mut count = 0;
            let end = loop {
                let news = hear(&mut driver, stream).await;
                if !news.starts_with('+') {
                    break news;
                }
                count += 1;
            };
            let wanted = if tracks > MOST {
                "refused 0x3"
            } else {
                "synced"
            };
            assert_eq!((count, &*end), (MOST, wanted));
            // The session goes on.
            let other = driver.endpoint.list("a/c", None).unwrap();
            assert_eq!(hear(&mut driver, other).await, "refused 0x36");
        });
        run(async {
            let origin = producer(false);
            let mut endpoint = endpoint(7, false);
            assert!(endpoint.announce("a/b", &named("one"), 1));
            for it in 0..tracks {
                feed(
                    &mut endpoint,
                    "a/b",
                    &named("one"),
                    &it.to_string(),
                    0,
                    None,
                );
            }
            let mut limits = session::Limits::default();
            limits.tracks = MOST;
            let (_session, mut driver) =
                super::limited(serves(&origin, false), true, 1 << 20, endpoint, limits).await;
            let remote = found(&mut driver, &origin, "a/b").await;
            let mut listing = remote.tracks().unwrap();
            let end = loop {
                let news = heard(&mut driver, &mut listing).await;
                if !news.starts_with('+') {
                    break news;
                }
            };
            if tracks > MOST {
                assert_eq!(end, format!("refused {}", Error::TooManyRequests));
            } else {
                assert_eq!(end, "synced");
            }
            during(&mut driver, tokio::task::yield_now()).await;
            assert_eq!(driver.closed, None);
        });
    }
}

/// What nobody has, or what the rights leave out.
#[test]
fn both_refuse_what_they_have_not() {
    run(async {
        let origin = producer(false);
        let _route = route(&origin, "a/b", "one", 1);
        let (session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        for (path, identity) in [("a/c", None), ("a/b", Some("two"))] {
            let stream = driver
                .endpoint
                .list(path, identity.map(named).as_ref())
                .unwrap();
            assert_eq!(hear(&mut driver, stream).await, "refused 0x36");
        }
        let mut tracks = session.consume_broadcast("x").unwrap().tracks().unwrap();
        let wanted = Error::Stream(StreamError::Unroutable);
        assert_eq!(
            heard(&mut driver, &mut tracks).await,
            format!("refused {wanted}")
        );
        feed(&mut driver.endpoint, "x", &named("one"), "v", 0, None);
        driver.endpoint.permit(Rights::none(), None);
        let mut tracks = session.consume_broadcast("x").unwrap().tracks().unwrap();
        let wanted = Error::Stream(StreamError::Unauthorized);
        assert_eq!(
            heard(&mut driver, &mut tracks).await,
            format!("refused {wanted}")
        );
    });
}

/// Theirs has a broadcast that came to it without an identity, so a session minted one. We list it by what we heard, and
/// announce it to another of theirs, which takes it for the same.
#[test]
fn a_minted_identity_goes_both_ways() {
    for (is_client, room, forwards) in WAYS {
        run(async {
            let origin = producer(forwards);
            let minted = moq_net::fuzz::minted_identity();
            let options = RouteOptions::default().with_identity(minted.clone(), 1);
            let _route = origin.route("a/b", options).unwrap();
            let (_session, mut driver) = link(
                serves(&origin, forwards),
                is_client,
                room,
                endpoint(7, forwards),
            )
            .await;
            assert!(driver.endpoint.want("a"));
            until(&mut driver, |it| it.endpoint.announced()).await;
            let identity = driver.endpoint.identity().unwrap();
            assert_eq!(identity.as_str(), minted.as_str());
            assert!(identity.is_minted());
            let stream = driver.endpoint.list("a/b", Some(&identity)).unwrap();
            assert_eq!(hear(&mut driver, stream).await, "synced");
            // The same text alone is another.
            let other = named(minted.as_str());
            let stream = driver.endpoint.list("a/b", Some(&other)).unwrap();
            assert_eq!(hear(&mut driver, stream).await, "refused 0x36");

            let beyond = producer(forwards);
            let mut ours = endpoint(8, forwards);
            assert!(ours.announce("a/b", &identity, 1));
            feed(&mut ours, "a/b", &identity, "v", 0, None);
            let (_session, mut driver) =
                link(serves(&beyond, forwards), is_client, room, ours).await;
            let mut routes = beyond.consume().routes();
            let route = during(&mut driver, routes.next()).await.unwrap();
            assert_eq!(route.announce.route.identity(), &minted);
            // It asks for what it heard of.
            let remote = found(&mut driver, &beyond, "a/b").await;
            let mut tracks = remote.tracks().unwrap();
            assert_eq!(heard(&mut driver, &mut tracks).await, "+d:v 0 None");
        });
    }
}

/// What a publisher does with its broadcasts of one path, by their numbers.
#[derive(Clone, Copy, Debug)]
enum Act {
    /// It gives a new one a track, and doesn't announce it yet.
    Fill,
    Announce,
    Withdraw,
}

/// Which of them is found then without an identity. The last has no track.
const FOUND: [(Act, usize, &str); 9] = [
    (Act::Fill, 0, ""),
    (Act::Announce, 0, "+d:one "),
    (Act::Fill, 1, "+d:one "),
    (Act::Announce, 1, "+d:two "),
    (Act::Withdraw, 1, "+d:one "),
    (Act::Announce, 1, "+d:two "),
    (Act::Withdraw, 0, "+d:two "),
    (Act::Announce, 0, "+d:two "),
    (Act::Announce, 2, "synced"),
];
const NAMES: [&str; 3] = ["one", "two", "three"];

/// Both choose the same broadcast for a peer that names none, as long as one is announced.
#[test]
fn both_find_the_newest_announced() {
    run(async {
        let origin = producer(false);
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        let mut kept = Vec::new();
        let routes = NAMES.map(|name| {
            let options = RouteOptions::hidden().with_identity(name.parse().unwrap(), 1);
            (name, options)
        });
        let mut made: Vec<moq_net::origin::Route> = Vec::new();
        for (act, number, wanted) in FOUND {
            if number == made.len() {
                let (_, options) = &routes[number];
                made.push(origin.route("a/b", options.clone()).unwrap());
            }
            let route = &made[number];
            match act {
                Act::Fill => {
                    let broadcast = route.broadcast();
                    let info = datagram::Info::default();
                    kept.push(broadcast.create_datagrams(routes[number].0, info).unwrap());
                }
                Act::Announce => route.announce().unwrap(),
                Act::Withdraw => route.withdraw(),
            }
            if !wanted.is_empty() {
                let stream = driver.endpoint.list("a/b", None).unwrap();
                let news = hear(&mut driver, stream).await;
                assert!(news.starts_with(wanted), "{act:?} {number}: {news}");
                driver.endpoint.unlist(stream);
            }
        }
    });
    run(async {
        let origin = producer(false);
        let (session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        for (act, number, wanted) in FOUND {
            let (name, end) = (NAMES[number], &mut driver.endpoint);
            assert!(match act {
                Act::Fill => {
                    feed(end, "a/b", &named(name), name, 0, None);
                    true
                }
                Act::Announce => end.announce("a/b", &named(name), 1),
                Act::Withdraw => end.unannounce("a/b", &named(name)),
            });
            if !wanted.is_empty() {
                let mut tracks = session.consume_broadcast("a/b").unwrap().tracks().unwrap();
                let news = heard(&mut driver, &mut tracks).await;
                assert!(news.starts_with(wanted), "{act:?} {number}: {news}");
                // Until this is over, it would share it with whoever asks next.
                drop(tracks);
                during(&mut driver, tokio::time::sleep(Duration::from_secs(1))).await;
            }
        }
    });
}

/// Several broadcasts of one path have a track `v`, whose groups start at ten times the broadcast's place here. The newest of
/// the path has none, and whoever names no broadcast gets that one. A session minted the first identity.
fn older() -> [moq_net::Identity; 3] {
    let minted = moq_net::fuzz::minted_identity();
    [minted, "one".parse().unwrap(), "two".parse().unwrap()]
}

/// An identity of moq-net's as an application of ours has it, which has to hear of a minted one.
async fn heard_of(identity: &moq_net::Identity) -> Identity {
    let origin = producer(false);
    let options = RouteOptions::default().with_identity(identity.clone(), 1);
    let _route = origin.route("a", options).unwrap();
    let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
    assert!(driver.endpoint.want("a"));
    until(&mut driver, |it| it.endpoint.announced()).await;
    driver.endpoint.identity().unwrap()
}

fn ask(driver: &mut Driver, identity: Option<&Identity>) -> Ours {
    let end = &mut driver.endpoint;
    let sink = end.open_track().unwrap();
    let reader = Ours::new(end, sink);
    let asked = end.subscribe("a/b", identity, "v", Start::Oldest, None, 0, sink);
    assert!(asked.is_some());
    reader
}

/// Our reader has these groups now, and no subscription is over.
async fn has(driver: &mut Driver, reader: &mut Ours, wanted: &[u64]) {
    until(driver, |it| {
        assert_eq!((it.closed, it.outcome), (None, None));
        (reader.read(&mut it.endpoint) == wanted).then_some(())
    })
    .await;
}

async fn outcome(driver: &mut Driver) -> Outcome {
    until(driver, |it| it.outcome.take()).await
}

#[test]
fn we_get_the_broadcast_that_we_name() {
    for (is_client, room, forwards) in WAYS {
        run(async {
            let origin = producer(forwards);
            let identities = older();
            let routes = identities.clone().map(|it| {
                let options = RouteOptions::default().with_identity(it, 1);
                origin.route("a/b", options).unwrap()
            });
            let _newest = route(&origin, "a/b", "newest", 1);
            let [_kept, one, two] = [0, 1, 2].map(|at: usize| {
                let info = track::Info::default().with_max_age(None);
                let track = routes[at].broadcast().create_track("v", info).unwrap();
                write_theirs(&track, at as u64 * 10);
                track
            });
            let theirs = serves(&origin, forwards);
            let (_session, mut driver) = link(theirs, is_client, room, endpoint(7, forwards)).await;
            let mut readers = Vec::new();
            for (at, identity) in identities.iter().enumerate() {
                let mut reader = ask(&mut driver, Some(&heard_of(identity).await));
                has(&mut driver, &mut reader, &[at as u64 * 10]).await;
                readers.push(reader);
            }
            // NOT_FOUND, and UNROUTABLE: the text of a minted one alone is another.
            ask(&mut driver, None);
            assert_eq!(outcome(&mut driver).await, Outcome::Refused(0x33));
            ask(&mut driver, Some(&named(identities[0].as_str())));
            assert_eq!(outcome(&mut driver).await, Outcome::Refused(0x36));

            // One ends, and who has it keeps it, until its track goes too. No other takes its place.
            routes[1].withdraw();
            write_theirs(&one, 11);
            has(&mut driver, &mut readers[1], &[10, 11]).await;
            ask(&mut driver, Some(&named("one")));
            assert_eq!(outcome(&mut driver).await, Outcome::Refused(0x36));
            routes[1].broadcast().close();
            drop(one);
            write_theirs(&two, 21);
            assert_eq!(outcome(&mut driver).await, Outcome::Refused(0x36));
            has(&mut driver, &mut readers[2], &[20, 21]).await;
            assert_eq!(readers[1].read(&mut driver.endpoint), [10, 11]);
            assert!(readers[1].is_over);
            let _finished = two.finish().unwrap();
            assert_eq!(outcome(&mut driver).await, Outcome::Complete);
            assert_eq!(readers[0].read(&mut driver.endpoint), [0]);
            assert!(!readers[0].is_over);
        });
    }
}

#[test]
fn they_get_the_broadcast_that_they_name() {
    for (is_client, room, forwards) in WAYS {
        run(async {
            let origin = producer(forwards);
            let identities = older();
            let mut endpoint = endpoint(7, forwards);
            let mut tracks = Vec::new();
            for (at, identity) in identities.iter().enumerate() {
                let identity = heard_of(identity).await;
                let track = endpoint.open_track().unwrap();
                let info = moq_session::Info::new();
                assert!(endpoint.publish("a/b", &identity, "v", info, track));
                assert!(endpoint.announce("a/b", &identity, 1));
                write_ours(&mut endpoint, track, at as u64 * 10);
                tracks.push(track);
            }
            assert!(endpoint.announce("a/b", &named("newest"), 1));
            let theirs = serves(&origin, forwards);
            let (session, mut driver) = link(theirs, is_client, room, endpoint).await;
            let mut readers = Vec::new();
            for (at, identity) in identities.iter().enumerate() {
                let mut follow = origin.consume().follow("a/b", identity.clone()).unwrap();
                let remote = during(&mut driver, follow.available()).await;
                let remote = remote.unwrap().unwrap().track("v").unwrap();
                // From its first group on, as a gap or the live edge would take a second range.
                let first = at as u64 * 10;
                let asked = Subscription::default().with_ranges([track::Start::Time(first).into()]);
                let subscribing = remote.subscribe(asked);
                let mut reader = during(&mut driver, subscribing).await.unwrap();
                let group = during(&mut driver, read_theirs(&mut reader)).await;
                assert_eq!(group, Some(first));
                readers.push(reader);
            }
            let newest = session.consume_broadcast("a/b").unwrap();
            let subscribing = newest.track("v").unwrap();
            let subscribing = subscribing.subscribe(Subscription::default());
            let refused = during(&mut driver, subscribing).await.err().unwrap();
            assert!(
                matches!(refused, Error::Stream(StreamError::NotFound)),
                "{refused}"
            );

            // As with theirs.
            assert!(driver.endpoint.unannounce("a/b", &named("one")));
            write_ours(&mut driver.endpoint, tracks[1], 11);
            let next = during(&mut driver, read_theirs(&mut readers[1])).await;
            assert_eq!(next, Some(11));
            driver.endpoint.close_track(tracks[1]);
            write_ours(&mut driver.endpoint, tracks[2], 21);
            let failed = during(&mut driver, readers[1].recv_group())
                .await
                .err()
                .unwrap();
            assert!(
                matches!(failed, Error::Stream(StreamError::Unroutable)),
                "{failed}"
            );
            let next = during(&mut driver, read_theirs(&mut readers[2])).await;
            assert_eq!(next, Some(21));
            driver.endpoint.finish_track(tracks[2]);
            assert_eq!(
                during(&mut driver, read_theirs(&mut readers[2])).await,
                None
            );
            assert_eq!(driver.closed, None);
        });
    }
}

/// We stop, and ask once more.
/// A track that goes without an end: the subscriber hears whether its broadcast is still there, which says whether it may ask again.
#[test]
fn a_dropped_track_ends_the_same_on_both_sides() {
    for (is_client, room) in [(true, 1 << 20), (false, 60)] {
        for (is_there, code) in [(true, 0x0), (false, 0x36)] {
            run(async {
                let origin = producer(false);
                let route = route(&origin, "a/b", "one", 1);
                let info = track::Info::default().with_max_age(None);
                let track = route.broadcast().create_track("v", info).unwrap();
                write_theirs(&track, 0);
                let (_session, mut driver) = connect(Some(&origin), is_client, room).await;
                let mut reader = ask(&mut driver, None);
                has(&mut driver, &mut reader, &[0]).await;
                if !is_there {
                    route.withdraw();
                    route.broadcast().close();
                }
                drop(track);
                assert_eq!(outcome(&mut driver).await, Outcome::Refused(code));
            });
            run(async {
                let (session, mut driver) = connect(None, is_client, room).await;
                let track = driver.endpoint.open_track().unwrap();
                let info = moq_session::Info::new();
                let end = &mut driver.endpoint;
                assert!(end.publish("a/b", &named("one"), "v", info, track));
                assert!(end.announce("a/b", &named("one"), 1));
                write_ours(end, track, 0);
                let remote = session.consume_broadcast("a/b").unwrap();
                let subscribing = remote.track("v").unwrap();
                let subscribing = subscribing.subscribe(Subscription::default());
                let mut reader = during(&mut driver, subscribing).await.unwrap();
                let first = during(&mut driver, read_theirs(&mut reader)).await;
                assert_eq!(first, Some(0));
                if !is_there {
                    assert!(driver.endpoint.unannounce("a/b", &named("one")));
                }
                driver.endpoint.close_track(track);
                let error = during(&mut driver, reader.recv_group()).await.err();
                let Some(Error::Stream(it)) = &error else {
                    panic!("{error:?}");
                };
                assert_eq!(it.to_code(), code);
                // What it does about that: it asks this route again, or another one.
                let again = if is_there {
                    Retry::Same
                } else {
                    Retry::Reroute
                };
                assert_eq!(error.unwrap().retry(), again);
                assert_eq!(driver.closed, None);
            });
        }
    }
}

#[test]
fn we_can_ask_again() {
    run(async {
        let origin = producer(false);
        let route = route(&origin, "a/b", "one", 1);
        let _video = route.broadcast().create_track("v", track::Info::default());
        let (_session, mut driver) = connect(Some(&origin), true, 1 << 20).await;
        for _ in 0..200 {
            let stream = driver.endpoint.list("a/b", None).unwrap();
            assert!(hear(&mut driver, stream).await.starts_with("+v "));
            driver.endpoint.unlist(stream);
            until(&mut driver, |_| Some(())).await;
        }
        let stream = driver.endpoint.list("a/b", None).unwrap();
        assert!(hear(&mut driver, stream).await.starts_with("+v "));
        assert_eq!(hear(&mut driver, stream).await, "synced");
    });
}
