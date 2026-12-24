//! Which tracks each side says that a broadcast has. Time is tokio's, as in `control`.

use super::announce::{WAYS, both, endpoint, producer, route};
use super::control::run;
use super::{
    Driver, Ours, Theirs, connect, during, link, read_theirs, until, write_ours, write_theirs,
};
use moq_net::broadcast::{Consumer, Kind, Listed as Info, Tracks, TracksEvent, TracksOptions};
use moq_net::origin::Producer;
use moq_net::track::{Range, Subscription};
use moq_net::{Error, StreamError, Timescale, datagram, session, track};
use moq_session::{Endpoint, Listed, Origin, Rights, Start, Stream};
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

fn serves(origin: &Producer, forwards: bool) -> Theirs<'_> {
    Theirs {
        publish: Some(origin),
        subscribe: Some(origin),
        is_relay: forwards,
    }
}

/// Their copy of our broadcast.
async fn found(driver: &mut Driver, origin: &Producer, path: &str) -> Consumer {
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
                let stream = driver.endpoint.list("a/b", identity).unwrap();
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
            assert!(endpoint.publish("a/b", "one", "v", info, video));
            assert!(endpoint.publish_datagrams("a/b", "one", "v", -2, Some(1000)));
            assert!(endpoint.announce("a/b", "one", 1));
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
            assert!(driver.endpoint.publish("a/b", "one", &long, info, audio));
            assert_eq!(
                heard(&mut driver, &mut tracks).await,
                format!("+{long} {PLAIN}")
            );

            // There may be others, and then these are all.
            assert!(driver.endpoint.set_complete("a/b", "one", false));
            assert_eq!(heard(&mut driver, &mut tracks).await, "incomplete");
            assert!(driver.endpoint.set_complete("a/b", "one", true));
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
            let is_finished = true;
            assert!(
                driver
                    .endpoint
                    .unpublish_datagrams("a/b", "one", "v", is_finished)
            );
            assert_eq!(heard(&mut driver, &mut tracks).await, "~d:v");
            assert!(driver.endpoint.unannounce("a/b", "one"));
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
            .subscribe("a/b", "late", Start::Oldest, None, 0, sink);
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
            assert!(publisher.endpoint.announce("a/b", "one", 1));
            assert!(
                publisher
                    .endpoint
                    .publish_datagrams("a/b", "one", "v", 0, None)
            );
            both(&mut publisher, &mut reader, |it| {
                it.endpoint.announced().is_some()
            })
            .await;
            let stream = reader.endpoint.list("a/b", Some("one")).unwrap();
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
            assert!(
                publisher
                    .endpoint
                    .publish_datagrams("a/b", "one", "w", 1, None)
            );
            becomes(&mut publisher, &["+d:w 1 None"]).await;
            assert!(
                publisher
                    .endpoint
                    .unpublish_datagrams("a/b", "one", "v", true)
            );
            becomes(&mut publisher, &["~d:v"]).await;
            assert!(
                publisher
                    .endpoint
                    .unpublish_datagrams("a/b", "one", "w", false)
            );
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
            assert!(endpoint.announce("a/b", "one", 1));
            for it in 0..tracks {
                assert!(endpoint.publish_datagrams("a/b", "one", &it.to_string(), 0, None));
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
            let stream = driver.endpoint.list(path, identity).unwrap();
            assert_eq!(hear(&mut driver, stream).await, "refused 0x36");
        }
        let mut tracks = session.consume_broadcast("x").unwrap().tracks().unwrap();
        let wanted = Error::Stream(StreamError::Unroutable);
        assert_eq!(
            heard(&mut driver, &mut tracks).await,
            format!("refused {wanted}")
        );
        assert!(driver.endpoint.publish_datagrams("x", "one", "v", 0, None));
        driver.endpoint.permit(Rights::none(), None);
        let mut tracks = session.consume_broadcast("x").unwrap().tracks().unwrap();
        let wanted = Error::Stream(StreamError::Unauthorized);
        assert_eq!(
            heard(&mut driver, &mut tracks).await,
            format!("refused {wanted}")
        );
    });
}

/// We stop, and ask once more.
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
