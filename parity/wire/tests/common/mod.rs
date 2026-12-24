//! Both ends of a connection over moq-net's in-memory transport: moq-net's own session, and ours.

#![allow(dead_code, reason = "each test file uses what it needs")]

#[path = "../../src/driver.rs"]
pub mod driver;

use driver::Driver;
use moq_net::transport::memory;
use moq_net::{Client, Server, Session, Version, origin};
use moq_session::Endpoint;
use std::future::poll_fn;
use std::pin::Pin;
use std::sync::LazyLock;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::time::{Instant, Sleep};

/// Long enough for any host. Only a claim that is lost waits for time to pass, and that is less than a second.
const TIMEOUT: Duration = Duration::from_secs(20);

/// Where our endpoints' time starts.
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

pub fn run(test: impl Future<Output = ()>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        tokio::time::timeout(TIMEOUT, test)
            .await
            .expect("somebody waits for nothing")
    });
}

/// A producer that a session serves, or fills. Its sessions pass on what others announced if it `forwards`.
pub fn origin(forwards: bool) -> origin::Producer {
    let mut config = origin::Config::default();
    config.proxy = forwards;
    let (producer, driver) = origin::Producer::new(config);
    tokio::spawn(moq_net::clock::run(driver));
    producer
}

/// What moq-net's end serves, and what it fills with what our end announces.
#[derive(Clone, Copy, Default)]
pub struct Theirs<'a> {
    pub publish: Option<&'a origin::Producer>,
    pub subscribe: Option<&'a origin::Producer>,
    /// It takes ours for another relay, and trades routes with it if both forward.
    pub is_relay: bool,
}

impl Theirs<'_> {
    fn subscriber(&self) -> Option<origin::Producer> {
        let link = if self.is_relay {
            origin::Link::Peer
        } else {
            origin::Link::Local
        };
        Some(self.subscribe?.clone().with_link(link))
    }
}

/// moq-net at one end, which dials or accepts, and ours at the other. A stream holds `room` bytes.
pub async fn connect(
    theirs: Theirs<'_>,
    is_client: bool,
    room: usize,
    endpoint: Endpoint,
) -> (Session, Driver) {
    let version: Version = "moq-lite-07".parse().unwrap();
    let mut config = memory::Config::default();
    config.protocol = Some(version.alpn().to_string());
    config.stream_buffer = room;
    let (transport, ours) = memory::pair(config);
    let mut driver = Driver::new(endpoint, ours);
    let now = kio::clock::now();
    let connecting = async {
        if is_client {
            let mut client = Client::new().with_versions(version.into());
            if let Some(it) = theirs.publish {
                client = client.with_publisher(it.consume());
            }
            if let Some(it) = theirs.subscriber() {
                client = client.with_subscriber(it);
            }
            client.connect(now, transport).await.unwrap()
        } else {
            let mut server = Server::new().with_versions(version.into());
            if let Some(it) = theirs.publish {
                server = server.with_publisher(it.consume());
            }
            if let Some(it) = theirs.subscriber() {
                server = server.with_subscriber(it);
            }
            server.accept(now, transport).await.unwrap()
        }
    };
    let mut connecting = std::pin::pin!(connecting);
    let (session, theirs) = poll_fn(|cx| {
        driver.poll(cx);
        connecting.as_mut().poll(cx)
    })
    .await;
    tokio::spawn(moq_net::clock::run(theirs));
    (session, driver)
}

/// Drives our end, as time passes too.
pub fn drive(driver: &mut Driver, timer: &mut Option<Pin<Box<Sleep>>>, cx: &mut Context<'_>) {
    loop {
        let now = START.elapsed().as_millis() as u64;
        driver.endpoint.advance(now);
        driver.poll(cx);
        let due = driver.endpoint.due();
        if due == u64::MAX {
            return;
        }
        let mut sleep = Box::pin(tokio::time::sleep_until(
            *START + Duration::from_millis(due),
        ));
        if sleep.as_mut().poll(cx).is_pending() {
            *timer = Some(sleep);
            return;
        }
    }
}

/// Drives our end until `done` gives something.
pub async fn until<T>(driver: &mut Driver, mut done: impl FnMut(&mut Driver) -> Option<T>) -> T {
    let mut timer = None;
    poll_fn(|cx| {
        drive(driver, &mut timer, cx);
        match done(driver) {
            Some(it) => Poll::Ready(it),
            None => {
                // It may have asked for more.
                drive(driver, &mut timer, cx);
                Poll::Pending
            }
        }
    })
    .await
}

/// The same while moq-net's end does something.
pub async fn during<T>(driver: &mut Driver, theirs: impl Future<Output = T>) -> T {
    let mut timer = None;
    let mut theirs = std::pin::pin!(theirs);
    poll_fn(|cx| {
        drive(driver, &mut timer, cx);
        theirs.as_mut().poll(cx)
    })
    .await
}
