//! Has the announcements of `rattle/moq_session` talk with moq-net's own over moq-net's in-memory transport.

mod common;

use common::driver::Driver;
use common::{Theirs, connect, drive, during, origin, run, until};
use moq_net::Identity;
use moq_net::announce::Event;
use moq_net::origin::{Producer, Route, RouteOptions};
use moq_session::{Announced, Endpoint, Limits, Origin, Regions};
use std::collections::BTreeMap;
use std::task::Poll;

const LIMITS: Limits = Limits {
    streams: 256,
    groups: 32,
};

fn endpoint(id: u64, forwards: bool) -> Endpoint {
    let origin = Origin {
        forwards,
        ..Origin::new(id)
    };
    Endpoint::with_origin(1 << 20, 4096, 256, LIMITS, origin)
}

fn regions(paths: &[&str]) -> Regions {
    let mut regions = Regions::new();
    assert!(paths.iter().all(|it| regions.insert(it)));
    regions
}

/// Who dials, how many bytes a stream holds, and whether both sides forward, so that they trade routes.
const WAYS: [(bool, usize, bool); 6] = [
    (true, 1 << 20, false),
    (false, 1 << 20, false),
    (true, 60, false),
    (true, 1 << 20, true),
    (false, 1 << 20, true),
    (false, 60, true),
];

type Broadcasts = BTreeMap<(String, String), u64>;

/// What our end believes that there is, by path and identity, with the epoch of each.
#[derive(Default)]
struct Shown(Broadcasts);

impl Shown {
    fn read(&mut self, driver: &mut Driver) -> &Broadcasts {
        while let Some(it) = driver.endpoint.announced() {
            let key = (
                driver.endpoint.path().to_string(),
                driver.endpoint.identity().to_string(),
            );
            match it {
                Announced::Live { epoch, .. } => {
                    self.0.insert(key, epoch);
                }
                Announced::Ended | Announced::Lost => {
                    assert!(self.0.remove(&key).is_some(), "it was there");
                }
            }
        }
        &self.0
    }

    async fn becomes(&mut self, driver: &mut Driver, wanted: &Broadcasts) {
        until(driver, |it| (self.read(it) == wanted).then_some(())).await;
        assert_eq!(driver.closed, None);
    }
}

fn route(origin: &Producer, path: &str, identity: &str, epoch: u64) -> Route {
    let identity: Identity = identity.parse().unwrap();
    let options = RouteOptions::default().with_identity(identity, epoch);
    origin.route(path, options).unwrap()
}

fn broadcasts(all: &[(&str, &str, u64)]) -> Broadcasts {
    all.iter()
        .map(|(path, identity, epoch)| ((path.to_string(), identity.to_string()), *epoch))
        .collect()
}

#[test]
fn we_hear_what_they_announce() {
    for (is_client, room, forwards) in WAYS {
        run(async {
            let origin = origin(forwards);
            let first = route(&origin, "a/b", "one", 1);
            let _other = route(&origin, "b/c", "two", 1);
            let theirs = Theirs {
                publish: Some(&origin),
                // moq-net only trades routes on one origin for both directions.
                subscribe: Some(&origin),
                is_relay: forwards,
            };
            let (_session, mut driver) =
                connect(theirs, is_client, room, endpoint(7, forwards)).await;
            let mut shown = Shown::default();
            assert!(driver.endpoint.want("a"));
            let mut wanted = broadcasts(&[("a/b", "one", 1)]);
            if forwards {
                // Two that forward tell each other all.
                wanted.extend(broadcasts(&[("b/c", "two", 1)]));
            }
            shown.becomes(&mut driver, &wanted).await;
            until(&mut driver, |it| it.endpoint.is_synced("a").then_some(())).await;

            let long = "x".repeat(300);
            let second = route(&origin, &format!("a/{long}"), "three", 5);
            wanted.extend(broadcasts(&[(&format!("a/{long}"), "three", 5)]));
            shown.becomes(&mut driver, &wanted).await;
            drop(first);
            wanted.remove(&("a/b".into(), "one".into()));
            shown.becomes(&mut driver, &wanted).await;
            drop(second);
            wanted.remove(&(format!("a/{long}"), "three".into()));
            shown.becomes(&mut driver, &wanted).await;
        });
    }
}

/// What moq-net's readers believe that there is at `a` and below it.
struct Heard {
    events: moq_net::announce::Consumer,
    shown: Vec<String>,
}

impl Heard {
    fn new(origin: &Producer) -> Heard {
        let events = origin.consume().announced();
        Heard {
            events,
            shown: Vec::new(),
        }
    }

    async fn becomes(&mut self, driver: &mut Driver, wanted: &[&str]) {
        while self.shown != wanted {
            match during(driver, self.events.next()).await.unwrap() {
                Event::Present(it) => {
                    self.shown.push(it.prefix.as_str().to_string());
                    self.shown.sort();
                }
                Event::Absent(it) => self.shown.retain(|path| path != it.prefix.as_str()),
                _ => unreachable!(),
            }
        }
        assert_eq!(driver.closed, None);
    }
}

#[test]
fn they_hear_what_we_announce() {
    for (is_client, room, forwards) in WAYS {
        run(async {
            let origin = origin(forwards);
            let mut endpoint = endpoint(7, forwards);
            assert!(endpoint.announce("a/b", "one", 1));
            let mut read = Heard::new(&origin);
            let theirs = Theirs {
                publish: Some(&origin),
                subscribe: Some(&origin),
                is_relay: forwards,
            };
            let (_session, mut driver) = connect(theirs, is_client, room, endpoint).await;
            read.becomes(&mut driver, &["a/b"]).await;
            let long = format!("a/{}", "x".repeat(300));
            assert!(driver.endpoint.announce(&long, "two", 1));
            read.becomes(&mut driver, &["a/b", &long]).await;
            // Another run of the same one is no news of its path.
            assert!(driver.endpoint.announce("a/b", "one", 2));
            assert!(driver.endpoint.unannounce(&long, "two"));
            read.becomes(&mut driver, &["a/b"]).await;
            assert!(driver.endpoint.announce("c", "three", 1));
            read.becomes(&mut driver, &["a/b", "c"]).await;
            driver.endpoint.leave();
            read.becomes(&mut driver, &[]).await;
        });
    }
}

#[test]
fn their_relay_carries_what_we_announce_to_us() {
    for (room, forwards) in [(1 << 20, false), (1 << 20, true), (60, true)] {
        run(async {
            let relay = origin(true);
            let theirs = || Theirs {
                publish: Some(&relay),
                subscribe: Some(&relay),
                is_relay: forwards,
            };
            let (_first, mut publisher) =
                connect(theirs(), false, room, endpoint(7, forwards)).await;
            let (_second, mut reader) = connect(theirs(), false, room, endpoint(8, forwards)).await;
            assert!(reader.endpoint.want(""));
            let mut shown = Shown::default();
            assert!(publisher.endpoint.announce("a/b", "one", 3));
            assert!(publisher.endpoint.announce("c", "two", 1));
            let wanted = broadcasts(&[("a/b", "one", 3), ("c", "two", 1)]);
            both(&mut publisher, &mut reader, |it| shown.read(it) == &wanted).await;
            assert!(publisher.endpoint.unannounce("c", "two"));
            let wanted = broadcasts(&[("a/b", "one", 3)]);
            both(&mut publisher, &mut reader, |it| shown.read(it) == &wanted).await;
            publisher.endpoint.leave();
            both(&mut publisher, &mut reader, |it| shown.read(it).is_empty()).await;
            assert_eq!((publisher.closed, reader.closed), (None, None));
        });
    }
}

/// Drives both of our ends until `done` says that the second is.
async fn both(first: &mut Driver, second: &mut Driver, mut done: impl FnMut(&mut Driver) -> bool) {
    let mut timers = [None, None];
    std::future::poll_fn(|cx| {
        drive(first, &mut timers[0], cx);
        drive(second, &mut timers[1], cx);
        if done(second) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
}

/// What the peer may be told, what it lets us ask for, and where it may announce, each as it changes.
#[test]
fn regions_hold_with_them() {
    run(async {
        let origin = origin(false);
        let _all = ["a/b", "a/c", "b/a", "c"].map(|path| route(&origin, path, path, 1));
        let theirs = Theirs {
            publish: Some(&origin),
            subscribe: Some(&origin),
            is_relay: false,
        };
        let (session, mut driver) = connect(theirs, true, 1 << 20, endpoint(7, false)).await;
        let seen =
            |paths: &[&str]| broadcasts(&paths.iter().map(|it| (*it, *it, 1)).collect::<Vec<_>>());
        let mut shown = Shown::default();
        assert!(driver.endpoint.want(""));
        shown
            .becomes(&mut driver, &seen(&["a/b", "a/c", "b/a", "c"]))
            .await;
        driver.endpoint.grant(regions(&["a", "c"]));
        shown
            .becomes(&mut driver, &seen(&["a/b", "a/c", "c"]))
            .await;
        driver.endpoint.limit(regions(&["a/b", "b"]));
        shown.becomes(&mut driver, &seen(&["a/b"])).await;
        driver.endpoint.grant(regions(&[""]));
        shown.becomes(&mut driver, &seen(&["a/b", "b/a"])).await;
        driver.endpoint.limit(regions(&[""]));
        shown
            .becomes(&mut driver, &seen(&["a/b", "a/c", "b/a", "c"]))
            .await;
        until(&mut driver, |it| it.endpoint.is_synced("").then_some(())).await;
        // They let us have less, and all again.
        for (granted, left) in [
            ("a", &["a/b", "a/c"][..]),
            ("", &["a/b", "a/c", "b/a", "c"]),
        ] {
            let mut grant = moq_net::auth::Grant::default();
            let granted: moq_net::Prefix = granted.parse().unwrap();
            grant.subscribe = [granted].into_iter().collect();
            session.auth().authorize(&grant);
            shown.becomes(&mut driver, &seen(left)).await;
        }
    });
    run(async {
        let origin = origin(false);
        let mut endpoint = endpoint(7, false);
        for path in ["a/b", "a/c", "b/a", "c"] {
            assert!(endpoint.announce(path, path, 1));
        }
        let mut read = Heard::new(&origin);
        let theirs = Theirs {
            publish: None,
            subscribe: Some(&origin),
            is_relay: false,
        };
        let (_session, mut driver) = connect(theirs, true, 1 << 20, endpoint).await;
        read.becomes(&mut driver, &["a/b", "a/c", "b/a", "c"]).await;
        driver.endpoint.show(regions(&["a/c", "b"]));
        read.becomes(&mut driver, &["a/c", "b/a"]).await;
        driver.endpoint.show(regions(&["a"]));
        read.becomes(&mut driver, &["a/b", "a/c"]).await;
        driver.endpoint.show(regions(&[]));
        read.becomes(&mut driver, &[]).await;
        driver.endpoint.show(regions(&[""]));
        read.becomes(&mut driver, &["a/b", "a/c", "b/a", "c"]).await;
    });
}
