//! moq's relay for one chat track: `moq-net`'s sessions and origin as `moq-relay` has them, on workers that each have a queue
//! of tasks, all on this thread. The publisher and the viewers are sessions too, on a queue of their own, so that a
//! benchmark can leave them out. Sessions talk through memory, so there is no QUIC, no socket and no runtime.

use bytes::Bytes;
use kio::clock::{Installed, Instant, Manual};
use moq_net::designs::{Design, configure, enter, taken};
use moq_net::frame::Frame;
use moq_net::{Client, Server, Timescale, Timestamp, Version, cache, clock, origin, track};
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Wake, Waker};
use std::time::Duration;

/// As in moq's `bench/workloads/chat.toml`: a group of one frame of 300 bytes, ten times a second.
const PAYLOAD: usize = 300;
const PERIOD: Duration = Duration::from_millis(100);
/// How late a message may be for moq-bench's viewers.
const MAX_DELAY: Duration = Duration::from_secs(2);

type Work = Pin<Box<dyn Future<Output = ()> + Send>>;

struct Task {
    /// `None` once it is done.
    work: Mutex<Option<Work>>,
    is_queued: AtomicBool,
    queue: Arc<Queue>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        if !self.is_queued.swap(true, Ordering::AcqRel) {
            self.queue.clone().ready.lock().unwrap().push_back(self);
        }
    }
}

/// The tasks of one worker that were woken.
struct Queue {
    worker: Option<usize>,
    ready: Mutex<VecDeque<Arc<Task>>>,
}

impl Queue {
    fn new(worker: Option<usize>) -> Arc<Self> {
        Arc::new(Self {
            worker,
            ready: Mutex::default(),
        })
    }

    fn spawn(self: &Arc<Self>, work: impl Future<Output = ()> + Send + 'static) {
        let task = Arc::new(Task {
            work: Mutex::new(Some(Box::pin(work))),
            is_queued: AtomicBool::new(false),
            queue: self.clone(),
        });
        task.wake();
    }

    /// Polls whatever was woken until nothing is, and returns whether anything was.
    fn run(&self) -> bool {
        enter(self.worker);
        let mut is_any = false;
        loop {
            let Some(task) = self.ready.lock().unwrap().pop_front() else {
                return is_any;
            };
            is_any = true;
            task.is_queued.store(false, Ordering::Release);
            let waker = Waker::from(task.clone());
            let mut work = task.work.lock().unwrap();
            if let Some(it) = &mut *work
                && it
                    .as_mut()
                    .poll(&mut Context::from_waker(&waker))
                    .is_ready()
            {
                *work = None;
            }
        }
    }
}

pub struct Relay {
    viewers: usize,
    clock: Installed,
    /// Its clock is the one that all else reads.
    runtime: tokio::runtime::Runtime,
    outside: Arc<Queue>,
    /// The origin's driver, which `moq-relay` has on a thread of its own, and then the workers.
    inside: Vec<Arc<Queue>>,
    publisher: track::Producer,
    _publishes: Box<dyn std::any::Any + Send>,
    /// How many frames each viewer has read.
    read: Arc<Vec<AtomicUsize>>,
    published: usize,
    /// How many groups readers took from a log in the last call, over all viewers.
    took: u64,
}

fn origin(proxy: bool, queue: &Arc<Queue>) -> origin::Producer {
    let mut config = origin::Config::default();
    config.proxy = proxy;
    // As moq's `bench/fanout/session` has it, so that the cache is soon full, and each group evicts one.
    config.pool = cache::Pool::new(cache::Config::default().with_capacity(64 * 1024));
    let (producer, driver) = origin::Producer::new(config);
    queue.spawn(async move {
        clock::run(driver).await;
    });
    producer
}

fn version() -> Version {
    "moq-lite-07".parse().expect("a version")
}

/// Connects a client outside to the relay on `worker`.
fn link(client: Client, outside: &Arc<Queue>, server: Server, worker: &Arc<Queue>) {
    let mut config = moq_net::transport::memory::Config::default();
    config.protocol = Some(version().alpn().to_string());
    let (near, far) = moq_net::transport::memory::pair(config);
    outside.spawn(async move {
        let (_session, driver) = client
            .connect(kio::clock::now(), near)
            .await
            .expect("a client");
        clock::run(driver).await;
    });
    worker.spawn(async move {
        let (_session, driver) = server
            .accept(kio::clock::now(), far)
            .await
            .expect("a server");
        clock::run(driver).await;
    });
}

fn payload(number: usize) -> Bytes {
    Bytes::from(vec![number as u8; PAYLOAD])
}

/// Whether Callgrind counts from here on. It does when a benchmark starts, and has to when it ends.
#[inline(always)]
fn toggle() {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        /// `CALLGRIND_TOGGLE_COLLECT` of `callgrind.h`.
        const TOGGLE: usize = ((b'C' as usize) << 24) + ((b'T' as usize) << 16) + 2;
        let request = [TOGGLE, 0, 0, 0, 0, 0];
        // SAFETY: Valgrind's marker, as `valgrind.h` has it. Natively it rotates `rdi` by 128 bits in all, and swaps `rbx` with
        // itself. In Valgrind the request reads the six words that `rax` points to, and writes `rdx`.
        unsafe {
            std::arch::asm!(
                "rol rdi, 3", "rol rdi, 13", "rol rdi, 61", "rol rdi, 51", "xchg rbx, rbx",
                in("rax") request.as_ptr(),
                inout("rdx") 0usize => _,
                options(nostack),
            );
        }
    }
}

impl Relay {
    pub fn new(design: Design, workers: usize, viewers: usize) -> Self {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let clock = Manual::new().install(runtime.handle());
        // Or the first message would be at 0.
        clock.advance(PERIOD).unwrap();
        configure(design, workers);
        let _guard = runtime.enter();
        let outside = Queue::new(None);
        let mut inside = vec![Queue::new(None)];
        inside.extend((0..workers).map(|it| Queue::new(Some(it))));

        let relay = origin(true, &inside[0]);
        let local = origin(false, &outside);
        let versions = || version().into();
        link(
            Client::new()
                .with_versions(versions())
                .with_publisher(local.consume()),
            &outside,
            Server::new()
                .with_versions(versions())
                .with_subscriber(relay.clone()),
            &inside[1],
        );
        let broadcast = local.route("room", origin::RouteOptions::hidden()).unwrap();
        let info = track::Info::default()
            .with_timescale(Timescale::MILLI)
            .with_max_age(None);
        let publisher = broadcast.broadcast().create_track("chat", info).unwrap();
        broadcast.announce().unwrap();

        let read: Arc<Vec<AtomicUsize>> =
            Arc::new((0..viewers).map(|_| AtomicUsize::new(0)).collect());
        for viewer in 0..viewers {
            let local = origin(false, &outside);
            link(
                Client::new()
                    .with_versions(versions())
                    .with_subscriber(local.clone()),
                &outside,
                Server::new()
                    .with_versions(versions())
                    .with_publisher(relay.consume()),
                &inside[1 + viewer % workers],
            );
            let read = read.clone();
            outside.spawn(async move {
                let mut follow = local.consume().follow("room", None).unwrap();
                let room = follow
                    .available()
                    .await
                    .expect("it resolves")
                    .expect("it is online");
                let live = track::Range::from(track::Start::Live {
                    min: Some(MAX_DELAY),
                    max: Some(MAX_DELAY),
                });
                let subscription = track::Subscription::default().with_ranges([live]);
                let subscribing = room.track("chat").unwrap().subscribe(subscription);
                let mut track = subscribing.await.expect("a subscription");
                while let Some(mut group) = track.recv_group().await.expect("a live track") {
                    while let Some(frame) = group.read_frame().await.unwrap() {
                        let number = read[viewer].fetch_add(1, Ordering::Relaxed);
                        assert_eq!(
                            frame.payload,
                            payload(number),
                            "viewer {viewer} misses a message"
                        );
                    }
                }
            });
        }
        drop(_guard);
        let mut it = Self {
            viewers,
            clock,
            runtime,
            outside,
            inside,
            publisher,
            _publishes: Box::new((broadcast, local, relay)),
            read,
            published: 0,
            took: 0,
        };
        it.settle();
        // Until each viewer has read, and the cache is full.
        it.frames(64);
        it
    }

    fn settle(&mut self) {
        let _guard = self.runtime.enter();
        while self.outside.run() | self.serve() {}
    }

    /// Has the relay do all that it can.
    fn serve(&self) -> bool {
        let mut is_any = false;
        loop {
            let mut is_more = false;
            for it in &self.inside {
                is_more |= it.run();
            }
            if !is_more {
                return is_any;
            }
            is_any = true;
        }
    }

    /// Publishes so many messages, one every 100 ms and each a group, which every viewer reads. Callgrind counts what the
    /// relay does.
    pub fn frames(&mut self, count: usize) {
        self.groups(count, 1);
    }

    /// The same with so many frames in each group, one every 100 ms.
    pub fn groups(&mut self, count: usize, size: usize) {
        let runtime = self.runtime.handle().clone();
        let _guard = runtime.enter();
        let before = taken();
        // All but the relay's turns is left out.
        toggle();
        for _ in 0..count {
            let first = self.next();
            let mut group = self.publisher.append_group(first).unwrap();
            for _ in 1..size {
                self.turn();
                group.write_frame(self.next()).unwrap();
            }
            // As moq-bench does. With `finish_at`, which says where the group ends, the spike never has a reader join a log.
            group.finish().unwrap();
            self.turn();
        }
        for (viewer, it) in self.read.iter().enumerate() {
            let read = it.load(Ordering::Relaxed);
            assert_eq!(read, self.published, "viewer {viewer} has yet to read");
        }
        self.took = taken() - before;
        toggle();
    }

    fn next(&mut self) -> Frame {
        let now = self.clock.advance(PERIOD).unwrap();
        let at = now.saturating_duration_since(Instant::ZERO).as_millis() as u64;
        let payload = payload(self.published);
        self.published += 1;
        Frame::new(Timestamp::from_millis(at).unwrap(), payload)
    }

    /// The publisher sends what it has, the relay does all that it can, and the viewers read.
    fn turn(&self) {
        self.outside.run();
        toggle();
        self.serve();
        toggle();
        self.outside.run();
    }

    /// What of the last call's groups came from the design's log, and not on moq-net's own path. From 0 to 1.
    pub fn share(&self, groups: usize) -> f64 {
        self.took as f64 / (groups * self.viewers) as f64
    }
}
