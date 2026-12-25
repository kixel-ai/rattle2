//! What is about the session itself: tokens and what they give, probes, and how it goes away. Time is tokio's, and passes at
//! once when nobody has anything to do.

use super::{Ours, during, named, origin, published, read_theirs, until, write_ours, write_theirs};
use crate::driver::{Driver, Outcome};
use bytes::Bytes;
use moq_net::auth::Grant;
use moq_net::bandwidth::Rate;
use moq_net::goaway::Goaway;
use moq_net::server::Handshake;
use moq_net::setup::Token as Credential;
use moq_net::track::{Range, Subscription};
use moq_net::transport::poll::{BiStreams, SendOptions, SendStream, Session as Transport};
use moq_net::transport::{Address, Metrics, Probe, memory};
use moq_net::{
    Client, Error, Prefix, Prefixes, Server, Session, SessionError, StreamError, Version,
};
use moq_session::{
    Config, Endpoint, Estimate, Event, Info, Limits, Origin, Probing, RangeLimits, Rights, Start,
    Stream, Token,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::Poll;
use std::time::Duration;

const UNAUTHORIZED: u32 = 2;
const EXPIRED: u32 = 0x18;
const GOAWAY_TIMEOUT: u32 = 0x10;

pub fn run(test: impl Future<Output = ()>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .unwrap();
    runtime.block_on(async {
        // An hour that takes no time, if all wait for nothing.
        tokio::time::timeout(Duration::from_secs(3600), test)
            .await
            .expect("somebody waits for nothing")
    });
}

/// The in-memory transport, with an estimate that the test sets, and a sender that probes.
struct Metered {
    inner: memory::Session,
    rate: Arc<AtomicU64>,
    probe: Probe,
}

struct Measured(u64);

impl Metrics for Measured {
    fn rtt(&self) -> Option<Duration> {
        Some(Duration::from_millis(10))
    }

    fn estimated_send_rate(&self) -> Option<Rate> {
        Some(Rate::from_bps(self.0))
    }
}

type Sender = <memory::Session as Transport>::SendStream;
type Receiver = <memory::Session as Transport>::RecvStream;
type Failure = <memory::Session as Transport>::Error;
type Group = <Sender as SendStream>::Group;

impl Transport for Metered {
    type SendStream = Sender;
    type RecvStream = Receiver;
    type Error = Failure;

    fn poll_accept_uni(&self, waiter: &kio::Waiter) -> Poll<Result<Receiver, Failure>> {
        self.inner.poll_accept_uni(waiter)
    }

    fn poll_accept_bi(&self, waiter: &kio::Waiter) -> Poll<Result<BiStreams<Self>, Failure>> {
        self.inner.poll_accept_bi(waiter)
    }

    fn poll_open_uni(
        &self,
        waiter: &kio::Waiter,
        options: SendOptions<'_, Group>,
    ) -> Poll<Result<Sender, Failure>> {
        self.inner.poll_open_uni(waiter, options)
    }

    fn poll_open_bi(
        &self,
        waiter: &kio::Waiter,
        options: SendOptions<'_, Group>,
    ) -> Poll<Result<BiStreams<Self>, Failure>> {
        self.inner.poll_open_bi(waiter, options)
    }

    fn send_group(&self, priority: i64) -> Option<Group> {
        self.inner.send_group(priority)
    }

    fn send_datagram(
        &self,
        payload: Bytes,
        options: SendOptions<'_, Group>,
    ) -> Result<(), Failure> {
        self.inner.send_datagram(payload, options)
    }

    fn poll_recv_datagram(&self, waiter: &kio::Waiter) -> Poll<Result<Bytes, Failure>> {
        self.inner.poll_recv_datagram(waiter)
    }

    fn max_datagram_size(&self) -> usize {
        self.inner.max_datagram_size()
    }

    fn protocol(&self) -> Option<&str> {
        self.inner.protocol()
    }

    /// The SETUP has the path and the credential, as over QUIC.
    fn address(&self) -> Address {
        Address::Setup
    }

    fn close(&self, code: u32, reason: &str) {
        self.inner.close(code, reason);
    }

    fn poll_closed(&self, waiter: &kio::Waiter) -> Poll<Failure> {
        self.inner.poll_closed(waiter)
    }

    fn metrics(&self) -> impl Metrics {
        Measured(self.rate.load(Ordering::Relaxed))
    }

    fn probe(&self) -> Option<Probe> {
        Some(self.probe.clone())
    }
}

/// What the test sees and sets of moq-net's transport.
pub struct Meter {
    rate: Arc<AtomicU64>,
    probe: Probe,
}

fn transports() -> (Metered, Meter, memory::Session) {
    let mut config = memory::Config::default();
    config.protocol = Some(version().alpn().to_string());
    let (theirs, ours) = memory::pair(config);
    let rate = Arc::new(AtomicU64::new(3_000_000));
    let probe = Probe::new();
    let meter = Meter {
        rate: rate.clone(),
        probe: probe.clone(),
    };
    (
        Metered {
            inner: theirs,
            rate,
            probe,
        },
        meter,
        ours,
    )
}

fn version() -> Version {
    "moq-lite-07".parse().unwrap()
}

fn endpoint(is_client: bool, rights: Rights) -> Endpoint {
    let config = Config {
        limits: Limits {
            streams: 256,
            groups: 32,
        },
        ranges: RangeLimits::new(),
        is_client,
        takes_tokens: true,
        probing: Probing::Increase,
        origin: Origin::new(7),
    };
    let (path, token) = if is_client {
        (Some("/x"), Some(&b"setup"[..]))
    } else {
        (None, None)
    };
    Endpoint::with_config(1 << 22, 4096, 1024, config, rights, path, token)
}

/// moq-net dials us.
pub async fn dialled(client: Client, rights: Rights) -> (Session, Driver, Meter) {
    dial(client, endpoint(false, rights)).await
}

pub async fn dial(client: Client, endpoint: Endpoint) -> (Session, Driver, Meter) {
    let (theirs, meter, ours) = transports();
    let mut driver = Driver::new(endpoint, ours);
    let client = client.with_versions(version().into());
    let connecting = client.connect(kio::clock::now(), theirs);
    let (session, theirs) = during(&mut driver, connecting).await.unwrap();
    tokio::spawn(moq_net::clock::run(theirs));
    (session, driver, meter)
}

/// We dial moq-net, which admits us.
pub async fn accepted<T>(
    server: Server,
    rights: Rights,
    admit: impl FnOnce(&mut Handshake) -> T,
) -> (Session, Driver, Meter, T) {
    let (theirs, meter, ours) = transports();
    let mut driver = Driver::new(endpoint(true, rights), ours);
    let server = server.with_versions(version().into());
    let accept = server.handshake(kio::clock::now(), theirs);
    let mut handshake = during(&mut driver, accept).await.unwrap();
    let admitted = admit(&mut handshake);
    let (session, theirs) = during(&mut driver, handshake.ok()).await.unwrap();
    tokio::spawn(moq_net::clock::run(theirs));
    (session, driver, meter, admitted)
}

pub fn beneath(path: &str) -> Prefixes {
    path.parse::<Prefix>().unwrap().into()
}

pub fn may_subscribe(path: &str) -> Rights {
    let mut rights = Rights::none();
    assert!(rights.subscribe(path));
    rights
}

/// The next event that isn't the peer's SETUP.
async fn event(driver: &mut Driver) -> Event {
    until(driver, |it| {
        loop {
            match it.events.pop_front()? {
                Event::Setup(_) => {}
                event => return Some(event),
            }
        }
    })
    .await
}

pub async fn granted(driver: &mut Driver, token: Token) {
    assert!(matches!(event(driver).await, Event::Granted(it) if it.serial() == token.serial()));
}

pub async fn token(driver: &mut Driver, wanted: &[u8]) -> Stream {
    let Event::Token(it) = event(driver).await else {
        panic!("no token came")
    };
    assert_eq!(driver.endpoint.token(it), Some(wanted));
    it
}

async fn rest(driver: &mut Driver, millis: u64) {
    during(driver, tokio::time::sleep(Duration::from_millis(millis))).await;
}

#[test]
fn their_token_gives_them_our_track_until_it_expires() {
    run(async {
        let (session, mut driver, _) = dialled(Client::new(), Rights::none()).await;
        let track = driver.endpoint.open_track().unwrap();
        assert!(
            driver
                .endpoint
                .publish("a/b", &named("i"), "video", Info::new(), track)
        );
        write_ours(&mut driver.endpoint, track, 0);
        let remote = session.consume_broadcast("a/b").unwrap();
        let all = || Subscription::default().with_ranges([Range::ALL]);

        // The connection itself gives nothing.
        let refused = during(&mut driver, remote.track("video").unwrap().subscribe(all())).await;
        let error = refused.err().unwrap();
        assert!(
            matches!(error, Error::Stream(StreamError::Unauthorized)),
            "{error}"
        );

        let credential = session.auth().add("secret").unwrap();
        let asked = token(&mut driver, b"secret").await;
        let end = driver.now() + 5000;
        assert!(driver.endpoint.grant(asked, may_subscribe("a"), Some(end)));
        during(&mut driver, credential.answered()).await.unwrap();
        let grant = credential.grant().peek().unwrap();
        assert!(grant.subscribe == beneath("a") && grant.publish.is_empty());
        let left = grant
            .expires
            .unwrap()
            .checked_duration_since(kio::clock::Wall::now());
        assert!(
            (4900..=5000).contains(&left.unwrap().as_millis()),
            "{left:?}"
        );

        let subscribing = remote.track("video").unwrap().subscribe(all());
        let mut theirs = during(&mut driver, subscribing).await.unwrap();
        assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, Some(0));
        // The rights last until then, and no longer.
        let left = end - driver.now();
        rest(&mut driver, left - 1).await;
        write_ours(&mut driver.endpoint, track, 1);
        assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, Some(1));
        let error = during(&mut driver, credential.closed()).await;
        assert!(
            matches!(error, Error::Session(SessionError::Expired)),
            "{error}"
        );
        assert_eq!(driver.now(), end);
        write_ours(&mut driver.endpoint, track, 2);
        let error = during(&mut driver, theirs.recv_group())
            .await
            .err()
            .unwrap();
        assert!(
            matches!(error, Error::Stream(StreamError::Unauthorized)),
            "{error}"
        );
        assert_eq!(driver.closed, None);
    });
}

#[test]
fn their_token_is_refused_or_withdrawn() {
    run(async {
        let (session, mut driver, _) = dialled(Client::new(), Rights::none()).await;
        let track = driver.endpoint.open_track().unwrap();
        assert!(
            driver
                .endpoint
                .publish("a/b", &named("i"), "video", Info::new(), track)
        );
        write_ours(&mut driver.endpoint, track, 0);

        let credential = session.auth().add("bad").unwrap();
        let asked = token(&mut driver, b"bad").await;
        assert!(driver.endpoint.refuse(asked, UNAUTHORIZED, "no such"));
        let error = during(&mut driver, credential.closed()).await;
        assert!(
            matches!(error, Error::Session(SessionError::Unauthorized)),
            "{error}"
        );

        // With a code that says that nobody decided, it comes again.
        let credential = session.auth().add("good").unwrap();
        let asked = token(&mut driver, b"good").await;
        assert!(driver.endpoint.refuse(asked, 1, "ask later"));
        let asked = token(&mut driver, b"good").await;
        assert!(driver.now() >= 1000);
        assert!(driver.endpoint.grant(asked, may_subscribe("a"), None));
        during(&mut driver, credential.answered()).await.unwrap();
        // What it gives changes, and its end too.
        let end = driver.now() + 60_000;
        assert!(driver.endpoint.grant(asked, Rights::all(), Some(end)));
        let mut watch = credential.grant();
        while watch.read().is_none_or(|it| it.expires.is_none()) {
            during(&mut driver, watch.changed()).await.unwrap();
        }

        let remote = session.consume_broadcast("a/b").unwrap();
        let subscribing = remote.track("video").unwrap();
        let mut theirs = during(&mut driver, subscribing.subscribe(Subscription::default()))
            .await
            .unwrap();
        assert_eq!(during(&mut driver, read_theirs(&mut theirs)).await, Some(0));
        drop((watch, credential));
        let ended = during(&mut driver, theirs.recv_group()).await;
        assert!(ended.is_err());
        rest(&mut driver, 100).await;
        assert!(!driver.endpoint.grant(asked, Rights::all(), None));
        assert_eq!(driver.closed, None);
    });
}

/// What moq-net gives us changes with each verdict, and so does what we may have.
#[test]
fn our_token_gives_us_their_track() {
    run(async {
        let (origin, _route, track) = published();
        write_theirs(&track, 0);
        let server = Server::new().with_publisher(origin.consume());
        let admit = |it: &mut Handshake| {
            assert_eq!(it.path(), "/x");
            assert!(it.token().is_some_and(|it| it.value == b"setup"));
            it.auth().authorize(&Grant::default());
            it.requests()
        };
        let (_session, mut driver, _, mut requests) = accepted(server, Rights::all(), admit).await;
        let ours = driver.endpoint.present(b"secret").unwrap();
        let request = during(&mut driver, requests.next()).await.unwrap();
        assert_eq!(request.token().as_ref(), b"secret");
        assert!(!driver.endpoint.may_subscribe("a/b"));
        let issued = request.accept(Grant::default().with_subscribe(beneath("a")));
        granted(&mut driver, ours).await;
        assert!(driver.endpoint.may_subscribe("a/b"));
        assert!(!driver.endpoint.may_subscribe("ab") && !driver.endpoint.may_publish("a/b"));

        let sink = driver.endpoint.open_track().unwrap();
        let mut reader = Ours::new(&mut driver.endpoint, sink);
        driver
            .endpoint
            .subscribe("a/b", None, "video", Start::Oldest, None, 0, sink)
            .unwrap();
        until(&mut driver, |it| {
            (reader.read(&mut it.endpoint) == [0]).then_some(())
        })
        .await;
        issued.update(Grant::default().with_publish(beneath("c")));
        granted(&mut driver, ours).await;
        assert!(!driver.endpoint.may_subscribe("a/b") && driver.endpoint.may_publish("c/d"));
        let outcome = until(&mut driver, |it| it.outcome.take()).await;
        assert_eq!(outcome, Outcome::Refused(0x3b));

        issued.revoke(SessionError::Expired, "it is over");
        assert!(
            matches!(event(&mut driver).await, Event::Denied(it, EXPIRED) if it.serial() == ours.serial())
        );
        assert_eq!(driver.endpoint.reason(ours), Some("it is over"));
        assert!(!driver.endpoint.may_publish("c/d"));
        assert_eq!(driver.closed, None);
    });
}

/// A server that can't decide yet is asked again, less and less often.
#[test]
fn we_present_a_token_again() {
    run(async {
        let admit = |it: &mut Handshake| it.requests();
        let (_session, mut driver, _, mut requests) =
            accepted(Server::new(), Rights::all(), admit).await;
        let ours = driver.endpoint.present(b"secret").unwrap();
        let mut before = driver.now();
        for wait in [0, 1000, 2000, 4000, 8000, 16_000, 30_000, 30_000] {
            let request = during(&mut driver, requests.next()).await.unwrap();
            assert_eq!(driver.now() - before, wait);
            before = driver.now();
            request.reject(SessionError::Internal, "ask later");
        }
        let request = during(&mut driver, requests.next()).await.unwrap();
        let _issued = request.accept(Grant::moq());
        granted(&mut driver, ours).await;
        // It is withdrawn while the next one waits.
        let other = driver.endpoint.present(b"other").unwrap();
        let request = during(&mut driver, requests.next()).await.unwrap();
        driver.endpoint.withdraw(other);
        during(&mut driver, request.closed()).await;
        assert!(driver.endpoint.may_publish("c/d"));
        assert_eq!(driver.closed, None);
    });
}

/// moq-net answers for the connection itself.
#[test]
fn our_connection_has_rights() {
    run(async {
        let (origin, _route, _track) = published();
        let server = Server::new().with_publisher(origin.consume());
        let end = kio::clock::Wall::now() + Duration::from_secs(9);
        let grant = Grant::default()
            .with_subscribe(beneath("a"))
            .with_expires(end);
        let admit = |it: &mut Handshake| it.auth().authorize(&grant);
        let (session, mut driver, _, ()) = accepted(server, Rights::all(), admit).await;
        let ours = driver.endpoint.present(&[]).unwrap();
        granted(&mut driver, ours).await;
        assert!(driver.endpoint.may_subscribe("a/b") && !driver.endpoint.may_subscribe("b"));
        session
            .auth()
            .authorize(&Grant::default().with_subscribe(beneath("a/c")));
        granted(&mut driver, ours).await;
        assert!(!driver.endpoint.may_subscribe("a/b") && driver.endpoint.may_subscribe("a/c"));
        assert_eq!(driver.closed, None);
    });
}

/// moq-net's client asks what the connection may do, which we answer without the application.
#[test]
fn their_connection_has_rights() {
    run(async {
        let client = Client::new()
            .with_url("moqt://example.com/their/path".parse().unwrap())
            .with_token(Credential {
                kind: Credential::OUT_OF_BAND,
                value: b"theirs".to_vec(),
            });
        let (session, mut driver, _) = dialled(client, may_subscribe("a")).await;
        let mut watch = session.auth().grant();
        while watch.read().is_none() {
            during(&mut driver, watch.changed()).await.unwrap();
        }
        assert!(watch.read().unwrap().subscribe == beneath("a"));
        assert_eq!(driver.endpoint.peer_path(), Some("/their/path"));
        assert_eq!(driver.endpoint.peer_token(), Some(&b"theirs"[..]));
        let end = driver.now() + 700;
        driver.endpoint.permit(may_subscribe("c"), Some(end));
        while watch.read().is_some_and(|it| it.subscribe != beneath("c")) {
            during(&mut driver, watch.changed()).await.unwrap();
        }
        while watch.read().is_some_and(|it| !it.subscribe.is_empty()) {
            during(&mut driver, watch.changed()).await.unwrap();
        }
        assert_eq!(driver.now(), end);
        assert_eq!(driver.closed, None);
    });
}

#[test]
fn we_drain() {
    for is_client in [false, true] {
        run(async {
            let (session, mut driver) = either(is_client).await;
            let uri = if is_client { "" } else { "https://b/x" };
            rest(&mut driver, 100).await;
            let start = driver.now();
            assert!(driver.endpoint.goaway(uri, Some(5000)));
            let heard = kio::wait(|waiter| session.draining().poll(waiter));
            assert_eq!(during(&mut driver, heard).await.unwrap().uri(), uri);
            assert_eq!(driver.closed, None);
            let error = during(&mut driver, session.closed()).await;
            assert!(
                matches!(error, Error::Session(SessionError::GoawayTimeout)),
                "{error}"
            );
            assert_eq!(driver.closed, Some(GOAWAY_TIMEOUT));
            assert!((5000..5200).contains(&(driver.now() - start)));
        });
    }
}

#[test]
fn they_drain() {
    for is_client in [false, true] {
        run(async {
            let (session, mut driver) = either(is_client).await;
            let goaway = if is_client {
                Goaway::redirect("https://b/x")
            } else {
                Goaway::new()
            };
            session
                .goaway(goaway.with_timeout(Some(Duration::from_secs(5))))
                .unwrap();
            assert!(matches!(event(&mut driver).await, Event::Goaway(_)));
            let uri = if is_client { "https://b/x" } else { "" };
            assert_eq!(driver.endpoint.goaway_uri(), Some(uri));
            assert!(driver.endpoint.present(b"new").is_none());
            // We leave before their deadline.
            driver.endpoint.finish_session();
            let error = during(&mut driver, session.closed()).await;
            assert!(
                matches!(error, Error::Session(SessionError::Cancel)),
                "{error}"
            );
            assert_eq!(driver.closed, Some(0));
            assert!(driver.now() < 5000);
        });
    }
}

/// A session with all rights, whichever side dials.
async fn either(is_client: bool) -> (Session, Driver) {
    if is_client {
        let (session, driver, _, ()) = accepted(
            Server::new().with_publisher(origin().consume()),
            Rights::all(),
            |_| {},
        )
        .await;
        (session, driver)
    } else {
        let (session, driver, _) = dialled(Client::new(), Rights::all()).await;
        (session, driver)
    }
}

#[test]
fn they_hear_our_estimate() {
    run(async {
        let (session, mut driver, _) = dialled(Client::new(), Rights::all()).await;
        let estimate = |bitrate| Estimate {
            bitrate: Some(bitrate),
            rtt: Some(20),
        };
        driver.endpoint.set_estimate(estimate(5_000_000));
        let mut rate = session.recv_bandwidth().unwrap();
        assert_eq!(
            during(&mut driver, rate.changed()).await.unwrap(),
            Some(Rate::from_bps(5_000_000))
        );
        let start = driver.now();
        // Half as much more is news at once, and a little more is some seconds later.
        driver.endpoint.set_estimate(estimate(7_500_000));
        assert_eq!(
            during(&mut driver, rate.changed()).await.unwrap(),
            Some(Rate::from_bps(7_500_000))
        );
        assert!(driver.now() - start <= 100);
        driver.endpoint.set_estimate(estimate(7_600_000));
        assert_eq!(
            during(&mut driver, rate.changed()).await.unwrap(),
            Some(Rate::from_bps(7_600_000))
        );
        let passed = driver.now() - start;
        assert!((5_000..=10_100).contains(&passed), "{passed}");
        // They want more, and we could send so much.
        let _viewer = session.viewers().watch(Rate::from_bps(9_000_000)).unwrap();
        assert!(matches!(event(&mut driver).await, Event::Target(_)));
        assert_eq!(driver.endpoint.target(), Some(9_000_000));
        assert_eq!(driver.closed, None);
    });
}

#[test]
fn we_hear_their_estimate() {
    run(async {
        let (_session, mut driver, meter, ()) =
            accepted(Server::new(), Rights::all(), |_| {}).await;
        driver.endpoint.want_estimate(true);
        driver.endpoint.set_target(Some(8_000_000));
        assert!(matches!(event(&mut driver).await, Event::Estimate(_)));
        let estimate = driver.endpoint.estimate();
        assert_eq!(
            (estimate.bitrate, estimate.rtt),
            (Some(3_000_000), Some(10))
        );
        meter.rate.store(6_000_000, Ordering::Relaxed);
        assert!(matches!(event(&mut driver).await, Event::Estimate(_)));
        assert_eq!(driver.endpoint.estimate().bitrate, Some(6_000_000));
        assert_eq!(meter.probe.target(), Rate::from_bps(8_000_000));
        // It asks no more, and then again.
        driver.endpoint.want_estimate(false);
        rest(&mut driver, 1000).await;
        assert_eq!(driver.endpoint.estimate().bitrate, None);
        assert_eq!(meter.probe.target(), Rate::ZERO);
        driver.endpoint.want_estimate(true);
        while driver.endpoint.estimate().bitrate != Some(6_000_000) {
            event(&mut driver).await;
        }
        assert_eq!(driver.closed, None);
    });
}
