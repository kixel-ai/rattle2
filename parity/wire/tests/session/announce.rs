//! What each side announces, and what the rights let through. Time is tokio's, as in `control`.

use super::control::{accepted, beneath, dial, dialled, granted, may_subscribe, run, token};
use super::{Driver, Theirs, during, link, named, until};
use moq_net::announce::Event;
use moq_net::auth::Grant;
use moq_net::origin::{self, Producer, Route, RouteOptions};
use moq_net::server::Handshake;
use moq_net::{Client, Identity, Server, SessionError};
use moq_session::{Announced, Config, Endpoint, Limits, Origin, Probing, RangeLimits, Rights};
use std::collections::BTreeMap;
use std::task::Poll;

/// How long moq-net keeps a broadcast that was lost, in case it comes back another way: 32 hops of 25 ms each.
const LOST: u64 = 800;

/// The sessions of this one pass on what others announced if it `forwards`.
pub(super) fn producer(forwards: bool) -> Producer {
    let mut config = origin::Config::default();
    config.proxy = forwards;
    let (producer, driver) = Producer::new(config);
    tokio::spawn(moq_net::clock::run(driver));
    producer
}

pub(super) fn config(id: u64, forwards: bool) -> Config {
    Config {
        limits: Limits {
            streams: 256,
            groups: 32,
        },
        // Only then may a peer say its path.
        ranges: RangeLimits::new(),
        is_client: false,
        takes_tokens: false,
        probing: Probing::None,
        origin: Origin {
            forwards,
            ..Origin::new(id)
        },
    }
}

pub(super) fn endpoint(id: u64, forwards: bool) -> Endpoint {
    let config = config(id, forwards);
    Endpoint::with_config(1 << 20, 4096, 256, config, Rights::all(), None, None)
}

fn rights(subscribe: &[&str], publish: &[&str]) -> Rights {
    let mut rights = Rights::none();
    assert!(subscribe.iter().all(|it| rights.subscribe(it)));
    assert!(publish.iter().all(|it| rights.publish(it)));
    rights
}

/// Who dials, how many bytes a stream holds, and whether both sides forward, so that they trade routes.
pub(super) const WAYS: [(bool, usize, bool); 6] = [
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
                driver.endpoint.identity().unwrap().as_str().to_string(),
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

pub(super) fn route(origin: &Producer, path: &str, identity: &str, epoch: u64) -> Route {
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
            let origin = producer(forwards);
            let first = route(&origin, "a/b", "one", 1);
            let _other = route(&origin, "b/c", "two", 1);
            let theirs = Theirs {
                publish: Some(&origin),
                // moq-net only trades routes on one origin for both directions.
                subscribe: Some(&origin),
                is_relay: forwards,
            };
            let (_session, mut driver) = link(theirs, is_client, room, endpoint(7, forwards)).await;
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
            let origin = producer(forwards);
            let mut endpoint = endpoint(7, forwards);
            assert!(endpoint.announce("a/b", &named("one"), 1));
            let mut read = Heard::new(&origin);
            let theirs = Theirs {
                publish: Some(&origin),
                subscribe: Some(&origin),
                is_relay: forwards,
            };
            let (_session, mut driver) = link(theirs, is_client, room, endpoint).await;
            read.becomes(&mut driver, &["a/b"]).await;
            let long = format!("a/{}", "x".repeat(300));
            assert!(driver.endpoint.announce(&long, &named("two"), 1));
            read.becomes(&mut driver, &["a/b", &long]).await;
            // Another run of the same one is no news of its path.
            assert!(driver.endpoint.announce("a/b", &named("one"), 2));
            assert!(driver.endpoint.unannounce(&long, &named("two")));
            read.becomes(&mut driver, &["a/b"]).await;
            assert!(driver.endpoint.announce("c", &named("three"), 1));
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
            let relay = producer(true);
            let theirs = || Theirs {
                publish: Some(&relay),
                subscribe: Some(&relay),
                is_relay: forwards,
            };
            let (_first, mut publisher) = link(theirs(), false, room, endpoint(7, forwards)).await;
            let (_second, mut reader) = link(theirs(), false, room, endpoint(8, forwards)).await;
            assert!(reader.endpoint.want(""));
            let mut shown = Shown::default();
            assert!(publisher.endpoint.announce("a/b", &named("one"), 3));
            assert!(publisher.endpoint.announce("c", &named("two"), 1));
            let wanted = broadcasts(&[("a/b", "one", 3), ("c", "two", 1)]);
            both(&mut publisher, &mut reader, |it| shown.read(it) == &wanted).await;
            assert!(publisher.endpoint.unannounce("c", &named("two")));
            let wanted = broadcasts(&[("a/b", "one", 3)]);
            both(&mut publisher, &mut reader, |it| shown.read(it) == &wanted).await;
            publisher.endpoint.leave();
            both(&mut publisher, &mut reader, |it| shown.read(it).is_empty()).await;
            assert_eq!((publisher.closed, reader.closed), (None, None));
        });
    }
}

/// Drives both of our ends until `done` says that the second is.
pub(super) async fn both(
    first: &mut Driver,
    second: &mut Driver,
    mut done: impl FnMut(&mut Driver) -> bool,
) {
    std::future::poll_fn(|cx| {
        first.poll(cx);
        second.poll(cx);
        if done(second) {
            return Poll::Ready(());
        }
        Poll::Pending
    })
    .await;
}

/// What they let us subscribe to, whether we ask for that or not, and what we let them publish.
#[test]
fn we_hear_what_the_rights_let_through() {
    for asks in [false, true] {
        run(async {
            let origin = producer(false);
            let _all = ["a/b", "a/c", "b/a", "c"].map(|path| route(&origin, path, path, 1));
            let theirs = Theirs {
                publish: Some(&origin),
                subscribe: Some(&origin),
                is_relay: false,
            };
            let (session, mut driver) = link(theirs, true, 1 << 20, endpoint(7, false)).await;
            if asks {
                let token = driver.endpoint.present(&[]).unwrap();
                granted(&mut driver, token).await;
            }
            assert!(driver.endpoint.want(""));
            // What they let us subscribe to and we let them publish, and what is left.
            let all = ["a/b", "a/c", "b/a", "c"];
            let steps: [(&[&str], &[&str], &[&str]); 6] = [
                (&[""], &[""], &all),
                (&["a", "c"], &[""], &["a/b", "a/c", "c"]),
                (&["a", "c"], &["a/b", "b"], &["a/b"]),
                (&[""], &["a/b", "b"], &["a/b", "b/a"]),
                (&["b"], &[], &[]),
                (&[""], &[""], &all),
            ];
            let mut shown = Shown::default();
            for (subscribe, publish, left) in steps {
                let mut grant = Grant::moq();
                grant.subscribe = subscribe.iter().map(|it| it.parse().unwrap()).collect();
                session.auth().authorize(&grant);
                driver.endpoint.permit(rights(&[""], publish), None);
                let left: Vec<_> = left.iter().map(|it| (*it, *it, 1)).collect();
                shown.becomes(&mut driver, &broadcasts(&left)).await;
            }
            until(&mut driver, |it| it.endpoint.is_synced("").then_some(())).await;
        });
    }
}

#[test]
fn they_hear_what_the_rights_let_through() {
    run(async {
        let origin = producer(false);
        let mut endpoint = endpoint(7, false);
        let all = ["a/b", "a/c", "b/a", "c"];
        for path in all {
            assert!(endpoint.announce(path, &named(path), 1));
        }
        let mut read = Heard::new(&origin);
        let theirs = Theirs {
            publish: None,
            subscribe: Some(&origin),
            is_relay: false,
        };
        let (_session, mut driver) = link(theirs, true, 1 << 20, endpoint).await;
        read.becomes(&mut driver, &all).await;
        for (subscribe, left) in [
            (&["a/c", "b"][..], &["a/c", "b/a"][..]),
            (&["a"], &["a/b", "a/c"]),
            (&[], &[]),
            (&[""], &all),
        ] {
            driver.endpoint.permit(rights(subscribe, &[""]), None);
            read.becomes(&mut driver, left).await;
        }
        // It ends by itself.
        let end = driver.now() + 5000;
        driver.endpoint.permit(rights(&["c"], &[""]), Some(end));
        read.becomes(&mut driver, &["c"]).await;
        assert!(driver.now() < end);
        read.becomes(&mut driver, &[]).await;
        assert_eq!(driver.now(), end + LOST);
    });
}

/// Two relays trade routes only once each may be told all. We give theirs nothing before our application has read its SETUP.
#[test]
fn their_relay_waits_for_our_rights() {
    run(async {
        let origin = producer(true);
        let _theirs = route(&origin, "a", "one", 1);
        let theirs = Theirs {
            publish: Some(&origin),
            subscribe: Some(&origin),
            is_relay: true,
        };
        let client = Client::new()
            .with_publisher(origin.consume())
            .with_subscriber(theirs.subscriber().unwrap())
            .with_token(moq_net::setup::Token {
                kind: 0,
                value: b"secret".to_vec(),
            });
        let config = Config {
            takes_tokens: true,
            ..config(7, true)
        };
        let ours = Endpoint::with_config(1 << 20, 4096, 256, config, Rights::none(), None, None);
        let (_session, mut driver, _) = dial(client, ours).await;
        assert!(driver.endpoint.announce("b", &named("two"), 1));
        until(&mut driver, |it| {
            it.events
                .iter()
                .any(|it| matches!(it, moq_session::Event::Setup(_)))
                .then_some(())
        })
        .await;
        driver.endpoint.permit(Rights::all(), None);
        let mut shown = Shown::default();
        let mut read = Heard::new(&origin);
        shown
            .becomes(&mut driver, &broadcasts(&[("a", "one", 1)]))
            .await;
        read.becomes(&mut driver, &["a", "b"]).await;
        assert_eq!(driver.closed, None);
    });
}

/// Their token opens some of what we announce to them, until it ends.
#[test]
fn their_token_gives_them_our_announcements() {
    run(async {
        let origin = producer(false);
        let client = Client::new().with_subscriber(origin.clone());
        let (session, mut driver, _) = dialled(client, Rights::none()).await;
        for path in ["a/b", "c"] {
            assert!(driver.endpoint.announce(path, &named(path), 1));
        }
        let mut read = Heard::new(&origin);
        let _credential = session.auth().add("secret").unwrap();
        let asked = token(&mut driver, b"secret").await;
        assert!(read.shown.is_empty());
        let end = driver.now() + 5000;
        assert!(driver.endpoint.grant(asked, may_subscribe("a"), Some(end)));
        read.becomes(&mut driver, &["a/b"]).await;
        assert!(driver.now() < end);
        read.becomes(&mut driver, &[]).await;
        assert_eq!(driver.now(), end + LOST);
    });
}

/// And ours opens some of what they announce to us, and what we may announce to them.
#[test]
fn our_token_gives_us_their_announcements() {
    run(async {
        let origin = producer(false);
        let _all = ["a/b", "c"].map(|path| route(&origin, path, path, 1));
        let filled = producer(false);
        let mut read = Heard::new(&filled);
        let server = Server::new()
            .with_publisher(origin.consume())
            .with_subscriber(filled.clone());
        let admit = |it: &mut Handshake| {
            it.auth().authorize(&Grant::default());
            it.requests()
        };
        let (_session, mut driver, _, mut requests) = accepted(server, Rights::all(), admit).await;
        for path in ["c/d", "e"] {
            assert!(driver.endpoint.announce(path, &named(path), 1));
        }
        assert!(driver.endpoint.want(""));
        // With the empty one, our end knows what it may do, and otherwise they leave out the same.
        let mut shown = Shown::default();
        for asks in [false, true] {
            let mut connection = None;
            if asks {
                driver.events.clear();
                let empty = driver.endpoint.present(&[]).unwrap();
                let request = during(&mut driver, requests.next()).await.unwrap();
                assert!(request.token().is_empty());
                connection = Some(request.accept(Grant::default()));
                granted(&mut driver, empty).await;
            }
            let ours = driver.endpoint.present(b"secret").unwrap();
            let request = during(&mut driver, requests.next()).await.unwrap();
            let issued = request.accept(Grant::default().with_subscribe(beneath("a")));
            let wanted = broadcasts(&[("a/b", "a/b", 1)]);
            shown.becomes(&mut driver, &wanted).await;
            assert!(read.shown.is_empty());
            issued.update(Grant::default().with_publish(beneath("c")));
            shown.becomes(&mut driver, &Broadcasts::new()).await;
            read.becomes(&mut driver, &["c/d"]).await;
            issued.revoke(SessionError::Expired, "it is over");
            read.becomes(&mut driver, &[]).await;
            driver.endpoint.withdraw(ours);
            drop(connection);
        }
    });
}
