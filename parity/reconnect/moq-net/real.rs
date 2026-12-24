//! Runs scripts on moq-net's own policy. `patch.sh` adds this to moq-net's module `reconnect`, as `Core` is private to it. What a script
//! means is in `rattle/moq_reconnect/src/scripts.rt`, and this does the same with the real `Core`, with sessions, questions and probes
//! that say when they are dropped.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::rc::Rc;

use super::*;

const SECOND: u64 = 1_000_000_000;

/// The addresses of `scripts.rt` as URLs, and whether each is dialed at fixed socket addresses.
const ADDRESSES: [(&str, bool); 16] = [
    ("https://relay.test/a", false),
    ("https://relay.test/b", false),
    ("https://relay.test:444/a", false),
    ("https://user:secret@relay.test/a?jwt=1#x", false),
    ("https://away.test/", false),
    ("http://relay.test/a", false),
    ("ws://relay.test/a", false),
    ("moqt://relay.test/a", false),
    ("https://localhost/a", false),
    ("https://127.0.0.1/a", false),
    ("unix:/run/moq", false),
    ("foo://relay.test/a", false),
    ("tcp://away.test:1/", false),
    ("https://relay.test/a", true),
    ("https://away.test/", true),
    ("http://10.0.0.1/", false),
];

/// An address of a script, or a URL that a GOAWAY named.
#[derive(Clone)]
struct Address {
    url: Url,
    is_fixed: bool,
}

const URLS: Urls<Address> = Urls {
    url: |it| &it.url,
    fixed: |it| it.is_fixed,
    assign: |url| Address {
        url,
        is_fixed: false,
    },
};

fn address(index: u8) -> Address {
    let (url, is_fixed) = ADDRESSES[usize::from(index % 16)];
    Address {
        url: url.parse().expect("a URL"),
        is_fixed,
    }
}

fn number(it: &Address) -> usize {
    let found = |(url, is_fixed): &(&str, bool)| {
        url.parse::<Url>().as_ref() == Ok(&it.url) && *is_fixed == it.is_fixed
    };
    ADDRESSES
        .iter()
        .position(found)
        .expect("an address of the script")
}

/// An error's text, as `text.rt` has it.
#[derive(Clone)]
struct Text(String);

impl std::fmt::Display for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn said(number: u64) -> Text {
    Text(format!("said {number} "))
}

impl From<Error> for Text {
    fn from(it: Error) -> Self {
        match it {
            Error::Remote(number) => said(number.into()),
            other => panic!("{other}"),
        }
    }
}

impl From<Failure> for Text {
    fn from(it: Failure) -> Self {
        Self(match it {
            Failure::Timeout(_) => "late ".into(),
            Failure::Attempt(_) => "slow ".into(),
            Failure::Redirected => "redirected ".into(),
            Failure::Loop => "loop ".into(),
            Failure::Fixed => "fixed ".into(),
            Failure::Exhausted { last, .. } => {
                format!("exhausted {}", last.unwrap_or("nothing ".into()))
            }
            Failure::Refused(why) => format!(
                "refused {} ",
                match why {
                    it if it.ends_with("is malformed") => "malformed",
                    it if it.ends_with("downgrades the scheme") => "downgrade",
                    it if it.ends_with("to a local address") => "local",
                    it if it.ends_with("leaves the current host") => "host",
                    it if it.ends_with("certificate pin verifies") => "pin",
                    other => panic!("{other}"),
                }
            ),
            other => panic!("{other}"),
        })
    }
}

/// What Rust knows of a session, a question or a probe. The policy asks again each time.
#[derive(Default)]
struct Link {
    is_silent: bool,
    is_accepted: bool,
    is_synced: bool,
    is_idle: bool,
    goaway: Option<goaway::Goaway>,
    closed: Option<u64>,
    /// How the policy ended it, but for a close.
    fate: Option<&'static str>,
}

#[derive(Default)]
struct Shared {
    /// The number of the next dial, probe or question.
    next: u64,
    links: BTreeMap<u64, Link>,
    /// The question and the probe that nobody has answered.
    question: Option<u64>,
    probe: Option<u64>,
    /// The answer to the last question.
    answer: Option<Result<(), u64>>,
    revoked: Option<u64>,
    /// What no caller sees, since the last thing that one does.
    hidden: Vec<(Hidden, String)>,
    /// The sessions that moq dropped as it gave up. It does so before it tells why, and ours just before the end.
    last: Vec<(Hidden, String)>,
    is_over: bool,
    /// The session that was just found to be closed.
    ending: Option<u64>,
}

/// In the order of our port. moq drops a value where it goes out of scope, so only this makes the texts the same. Of two sessions, the
/// newer one goes first.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Hidden {
    Finish,
    Abandon,
    Release(std::cmp::Reverse<u64>),
    Leave,
    Sign,
}

impl Shared {
    fn hide(&mut self, kind: Hidden, text: String) {
        self.hidden.push((kind, text));
    }

    fn number(&mut self) -> u64 {
        self.next += 1;
        self.next - 1
    }
}

type World = Rc<RefCell<Shared>>;

struct Held {
    id: u64,
    world: World,
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut world = self.world.borrow_mut();
        let link = &world.links[&self.id];
        let fate = match (link.fate, link.closed) {
            (Some(fate), _) => fate,
            (None, Some(_)) => "closed",
            (None, None) if world.is_over => "dropped",
            (None, None) => "forgotten",
        };
        let (kind, text) = (
            Hidden::Release(std::cmp::Reverse(self.id)),
            format!("{fate} {} ", self.id),
        );
        if world.is_over && world.ending != Some(self.id) {
            world.last.push((kind, text));
        } else {
            world.hide(kind, text);
        }
    }
}

/// A question, a dial or a probe. If it is a question or a probe, it says so when it is dropped without an answer.
struct Flight {
    id: u64,
    world: World,
}

impl Drop for Flight {
    fn drop(&mut self) {
        let mut world = self.world.borrow_mut();
        let id = Some(self.id);
        if world.question == id || world.probe == id {
            if world.question == id {
                world.question = None;
            } else {
                world.probe = None;
            }
            world.hide(Hidden::Abandon, format!("abandon {} ", self.id));
        }
    }
}

struct Io {
    world: World,
    is_direct: bool,
    is_signed: bool,
}

thread_local! {
    static DIE: Cell<u32> = const { Cell::new(0) };
}

/// Our jitter, which draws an integer.
fn between(least: u128, most: u128) -> Duration {
    let wait = least + (((most - least) * u128::from(DIE.get())) >> 32);
    Duration::from_nanos(u64::try_from(wait).expect("a span"))
}

impl Sessions<Held> for Io {
    type Handle = u64;
    fn handle(&self, it: &Held) -> u64 {
        it.id
    }
    fn is_silent(&self, it: &Held) -> bool {
        self.world.borrow().links[&it.id].is_silent
    }
    fn accepted(&self, it: &Held, _: &kio::Waiter) -> bool {
        self.world.borrow().links[&it.id].is_accepted
    }
    fn goaway(&self, it: &Held, _: &kio::Waiter) -> Poll<crate::Result<goaway::Goaway>> {
        self.world.borrow_mut().ending = None;
        let world = self.world.borrow();
        let link = &world.links[&it.id];
        match (&link.goaway, link.closed) {
            (Some(goaway), _) => Poll::Ready(Ok(goaway.clone())),
            (None, Some(_)) => Poll::Ready(Err(Error::Closed)),
            (None, None) => Poll::Pending,
        }
    }
    fn closed(&self, it: &Held, _: &kio::Waiter) -> Poll<Error> {
        let mut world = self.world.borrow_mut();
        match world.links[&it.id].closed {
            Some(why) => {
                world.ending = Some(it.id);
                Poll::Ready(Error::Remote(why.try_into().expect("a small number")))
            }
            None => Poll::Pending,
        }
    }
    fn idle(&self, it: &Held, _: &kio::Waiter) -> bool {
        self.world.borrow().links[&it.id].is_idle
    }
    fn synced(&self, it: &Held, _: &kio::Waiter) -> bool {
        let world = self.world.borrow();
        let link = &world.links[&it.id];
        link.is_synced || link.closed.is_some()
    }
    fn drain(&mut self, it: &Held) {
        self.world
            .borrow_mut()
            .hide(Hidden::Leave, format!("leave {} ", it.id));
    }
    fn start_close(&mut self, it: &Held) {
        let mut world = self.world.borrow_mut();
        // One that has closed needs no close, and ours asks for none.
        if world.links[&it.id].closed.is_none() {
            world.hide(Hidden::Finish, format!("finish {} ", it.id));
        }
    }
    fn retire(&mut self, it: &Held) {
        self.world
            .borrow_mut()
            .links
            .get_mut(&it.id)
            .expect("a session")
            .fate = Some("overdue");
    }
    fn timeout(&mut self, it: &Held) {
        self.world
            .borrow_mut()
            .links
            .get_mut(&it.id)
            .expect("a session")
            .fate = Some("unanswered");
    }
}

impl Signer<Address, Text, Flight, Flight> for Io {
    fn urls(&self) -> Option<&Urls<Address>> {
        (!self.is_direct).then_some(&URLS)
    }
    fn probe_jitter(delay: Duration) -> Duration {
        between(delay.as_nanos().div_ceil(2), delay.as_nanos())
    }
    fn retry_jitter(delay: Duration) -> Duration {
        between(delay.as_nanos().div_ceil(4), delay.as_nanos())
    }
    fn ended(&self) -> Option<Error> {
        let revoked = self.world.borrow().revoked;
        revoked.map(|it| Error::Remote(it.try_into().expect("a small number")))
    }
    fn request(&mut self, url: &Url, failure: Option<&Text>) -> Option<Flight> {
        if !self.is_signed {
            return None;
        }
        let mut world = self.world.borrow_mut();
        let id = world.number();
        world.question = Some(id);
        world.answer = None;
        // moq gives just the URL.
        let of = |(it, _): &(&str, bool)| it.parse::<Url>().as_ref() == Ok(url);
        let address = ADDRESSES
            .iter()
            .position(of)
            .expect("an address of the script");
        let why = failure.map_or("nothing ", |it| &it.0);
        world.hide(
            Hidden::Sign,
            format!("sign{{probe}} {id} at {address} {why}"),
        );
        drop(world);
        Some(Flight {
            id,
            world: self.world.clone(),
        })
    }
    fn answer(&mut self, it: &Flight, _: &kio::Waiter) -> Poll<Result<Vec<auth::Token>, Text>> {
        let world = self.world.borrow();
        if world.question == Some(it.id) {
            return Poll::Pending;
        }
        match world.answer.expect("an answer") {
            Ok(()) => Poll::Ready(Ok(Vec::new())),
            Err(why) => Poll::Ready(Err(said(why))),
        }
    }
    fn attempt(
        &mut self,
        target: Address,
        signed: Option<Vec<auth::Token>>,
    ) -> (Attempt<Address>, Option<Flight>) {
        assert_eq!(signed.is_some(), self.is_signed);
        let id = self.world.borrow_mut().number();
        let attempt = Attempt {
            target,
            token: None,
            signed: None,
            auth: None,
        };
        let world = self.world.clone();
        (attempt, Some(Flight { id, world }))
    }
    fn commit(&mut self, _: Option<&Flight>) {}
    fn expired(&mut self, failure: Failure) -> Text {
        failure.into()
    }
    fn close(&mut self) {
        self.world.borrow_mut().is_over = true;
    }
}

type Real = Core<Address, Text, Held, Flight, Flight, Io>;

fn at(script: &[u8], index: usize) -> u8 {
    script.get(index).copied().unwrap_or(0)
}

fn pick<T: Copy>(of: [T; 4], by: u8) -> T {
    of[usize::from(by % 4)]
}

fn config(script: &[u8]) -> Config {
    let (one, two, three, extra) = (at(script, 0), at(script, 1), at(script, 2), at(script, 3));
    let (seconds, millis) = (Duration::from_secs, Duration::from_millis);
    let mut config = Config::default();
    config.backoff.initial = pick([seconds(1), seconds(0), millis(200), seconds(3)], one);
    config.backoff.multiplier = pick([2, 0, 1, 3], one / 4);
    config.backoff.max = pick(
        [Some(seconds(30)), None, Some(seconds(2)), Some(seconds(1))],
        one / 16,
    );
    config.backoff.timeout = pick(
        [
            Some(seconds(300)),
            None,
            Some(seconds(10)),
            Some(seconds(0)),
        ],
        one / 64,
    );
    config.backoff.healthy = match extra {
        255 => Duration::ZERO,
        _ => pick([seconds(5), seconds(1), seconds(40), seconds(10)], two),
    };
    config.goaway.redirect = pick(
        [
            Redirect::SameHost,
            Redirect::Follow,
            Redirect::Ignore,
            Redirect::Follow,
        ],
        two / 4,
    );
    config.goaway.handover = pick([seconds(10), seconds(60), seconds(0), seconds(3)], two / 16);
    config.restart = if two / 64 % 2 == 1 {
        Restart::Handoff
    } else {
        Restart::Redial
    };
    config.pinned = two / 128 == 1;
    config.timeout = pick(
        [Some(seconds(10)), None, Some(seconds(3)), Some(seconds(5))],
        three,
    );
    config.once = three / 64 == 3;
    config
}

fn addresses(script: &[u8]) -> Vec<Address> {
    let extra = at(script, 3);
    let (one, two) = (at(script, 4), at(script, 5));
    match extra {
        254 => vec![],
        _ if extra % 4 == 1 => vec![address(one), address(one / 16)],
        _ if extra % 4 == 2 => vec![address(one), address(one / 16), address(two)],
        _ => vec![address(one)],
    }
}

struct Caller {
    core: Real,
    world: World,
    now: u64,
    until: Option<u64>,
    /// The dial in flight.
    dial: Option<u64>,
    is_over: bool,
    out: String,
}

/// What moq's own policy does.
pub fn real(script: &[u8]) -> String {
    let world = World::default();
    let (is_signed, is_direct) = (at(script, 2) / 4 % 2 == 1, at(script, 2) / 16 % 4 == 3);
    let io = Io {
        world: world.clone(),
        is_direct,
        is_signed: is_signed && !is_direct,
    };
    let now = SECOND;
    let Ok(mut core) = Real::new(
        config(script),
        addresses(script),
        Instant::ZERO.saturating_add(Duration::from_nanos(now)),
        io,
    ) else {
        return "invalid ".into();
    };
    core.retry_from_startup = at(script, 2) / 8 % 2 == 1;
    let mut caller = Caller {
        core,
        world,
        now,
        until: None,
        dial: None,
        is_over: false,
        out: String::new(),
    };
    for (index, step) in script.chunks_exact(2).enumerate().skip(3) {
        DIE.set(u32::from(step[1]) * 0x0101_0101);
        caller.step(index as u64, step[0] % 16, step[1]);
        caller.out.push('\n');
        if caller.is_over {
            break;
        }
    }
    if !caller.is_over {
        // Those that the policy has dropped, but didn't tell yet, and those that it still has.
        let mut hidden = std::mem::take(&mut caller.world.borrow_mut().hidden);
        hidden.sort();
        let mut last = std::mem::take(&mut caller.world.borrow_mut().last);
        last.sort();
        hidden.append(&mut last);
        let mut left = Vec::new();
        for (kind, _) in hidden {
            if let Hidden::Release(id) = kind {
                left.push(id.0);
            }
        }
        left.extend(caller.session(true));
        left.extend(caller.session(false));
        for id in left {
            write!(caller.out, "left {id} ").expect("a string");
        }
    }
    std::mem::take(&mut caller.out)
}

impl Caller {
    fn now(&self) -> Instant {
        Instant::ZERO.saturating_add(Duration::from_nanos(self.now))
    }

    fn live(&self) -> Option<u64> {
        match &self.core.phase {
            Phase::Live(live) => Some(live.session.id),
            _ => None,
        }
    }

    fn session(&self, is_old: bool) -> Option<u64> {
        match is_old {
            true => self.core.predecessor.as_ref().map(|it| it.session.id),
            false => self.live(),
        }
    }

    fn link(&mut self, id: Option<u64>, change: impl FnOnce(&mut Link)) {
        if let Some(id) = id {
            change(
                self.world
                    .borrow_mut()
                    .links
                    .get_mut(&id)
                    .expect("a session"),
            );
        }
    }

    fn step(&mut self, index: u64, what: u8, rest: u8) {
        let now = self.now();
        match what {
            0..=2 => self.ask(false),
            3 => self.ask(true),
            4 => {
                self.now = self.now.max(self.until.unwrap_or(self.now + SECOND));
                self.ask(false);
            }
            5 => {
                if let Some(until) = self.until {
                    self.now = self.now.max(until - 1);
                }
                self.ask(false);
            }
            6 => {
                self.now += 1_000_000
                    * [1, 100, 500, 1000, 3000, 5000, 20_000, 300_000][usize::from(rest % 8)]
            }
            7 => {
                if let Some(id) = self.dial.take() {
                    let link = Link {
                        is_silent: rest % 2 == 1,
                        ..Link::default()
                    };
                    self.world.borrow_mut().links.insert(id, link);
                    let world = self.world.clone();
                    self.core.connected(now, Held { id, world });
                    write!(self.out, "connected {id} ").expect("a string");
                    if rest / 2 % 2 == 1 {
                        self.core.fallback(now);
                    }
                }
            }
            8 => {
                if self.dial.take().is_some() {
                    let verdict = pick(
                        [
                            Verdict::Retry,
                            Verdict::Retry,
                            Verdict::Unusable,
                            Verdict::Settled,
                        ],
                        rest,
                    );
                    self.core.failed(now, said(index), verdict);
                }
            }
            9 => {
                let probe = self.world.borrow_mut().probe.take();
                if let Some(id) = probe {
                    let result = if rest % 2 == 1 {
                        Ok(())
                    } else {
                        Err(said(index))
                    };
                    if self.core.probed(now, result) {
                        write!(self.out, "through {id} ").expect("a string");
                        self.dial = Some(id);
                    }
                }
            }
            10 => {
                let mut world = self.world.borrow_mut();
                if let Some(id) = world.question.take() {
                    world.answer = Some(if rest % 4 == 3 { Err(index) } else { Ok(()) });
                    write!(self.out, "answered {id} ").expect("a string");
                }
            }
            11 => {
                let live = self.live();
                self.link(live, |it| {
                    it.is_accepted = true;
                    it.is_synced |= rest % 2 == 1;
                });
            }
            12 => {
                let uri = match rest / 8 {
                    // A URL doesn't say that it is dialed at fixed socket addresses.
                    by @ 0..16 => ADDRESSES[usize::from(by)].0,
                    30 | 31 => "no url",
                    _ => "",
                };
                let deadline = pick([None, Some(0), Some(1), Some(20)], rest / 2);
                let goaway =
                    goaway::Goaway::redirect(uri).with_timeout(deadline.map(Duration::from_secs));
                let session = self.session(rest % 2 == 1);
                self.link(session, |it| {
                    it.goaway.get_or_insert(goaway);
                });
            }
            13 => {
                let session = self.session(rest % 2 == 1);
                self.link(session, |it| {
                    it.closed.get_or_insert(index);
                });
            }
            14 => {
                let session = self.session(rest % 2 == 0);
                self.link(session, |it| it.is_idle = rest / 2 % 2 == 1);
            }
            _ => match rest % 4 {
                1 => {
                    let live = self.live();
                    self.link(live, |it| it.is_synced = true);
                }
                // Our port says which probe to abandon when this restarts them. moq's just forgets it.
                2 => self.core.fallback(now),
                3 if rest >= 192 => {
                    self.world.borrow_mut().revoked.get_or_insert(index);
                }
                _ => self.core.handover(),
            },
        }
    }

    fn ask(&mut self, is_single: bool) {
        for _ in 0..100 {
            let step = self.core.poll(self.now(), &kio::Waiter::noop());
            if matches!(step, Step::Abandon)
                && let Some(id) = self.dial.take()
            {
                (self.world.borrow_mut()).hide(Hidden::Abandon, format!("abandon {id} "));
            }
            let next = self.world.borrow().next;
            let mut hidden = std::mem::take(&mut self.world.borrow_mut().hidden);
            if matches!(step, Step::Abandon) {
                // Ours is no thing of its own, but comes before the next.
                self.world.borrow_mut().hidden = hidden;
                continue;
            }
            hidden.sort();
            if matches!(step, Step::Publish(Change::Done(_))) {
                let mut last = std::mem::take(&mut self.world.borrow_mut().last);
                last.sort();
                hidden.append(&mut last);
            }
            // The policy waits after a question, for a dial or, with a live session, for a probe.
            let probe = if self.live().is_some() { "_probe" } else { "" };
            for (_, text) in hidden {
                self.out.push_str(&text.replace("{probe}", probe));
            }
            match step {
                Step::Abandon => unreachable!(),
                Step::Dial(dial) => {
                    self.dial = Some(next - 1);
                    write!(self.out, "dial {} at {} ", next - 1, number(&dial.target))
                }
                Step::Probe(probe) => {
                    self.world.borrow_mut().probe = Some(next - 1);
                    write!(self.out, "probe {} at {} ", next - 1, number(&probe.target))
                }
                Step::Established(id) => write!(self.out, "established {id} "),
                Step::Publish(Change::Migrating) => write!(self.out, "migrating "),
                Step::Publish(Change::Retired) => write!(self.out, "retired "),
                Step::Publish(Change::Offline(None)) => write!(self.out, "offline nothing "),
                Step::Publish(Change::Offline(Some(why))) => write!(self.out, "offline {why}"),
                Step::Publish(Change::Retrying(why)) => write!(self.out, "retrying {why}"),
                Step::Publish(Change::Done(end)) => {
                    self.is_over = true;
                    let end = end.map_or_else(|why| why.0, |()| "clean ".into());
                    write!(self.out, "done {end}").expect("a string");
                    return;
                }
                Step::Wait(until) => {
                    self.until = until.map(|it| {
                        u64::try_from(it.saturating_duration_since(Instant::ZERO).as_nanos())
                            .expect("a time")
                    });
                    self.out.push_str("wait ");
                    return self.tell();
                }
            }
            .expect("a string");
            if is_single {
                return;
            }
        }
        self.out.push_str("busy ");
    }

    fn tell(&mut self) {
        let out = &mut self.out;
        if let Some(until) = self.until {
            write!(out, "until {until} ").expect("a string");
        }
        if let Phase::Live(live) = &self.core.phase {
            let word = if live.stage.established() {
                "serves"
            } else {
                "live"
            };
            write!(out, "{word} {} ", live.session.id).expect("a string");
        }
        if let Some(old) = &self.core.predecessor {
            let by = old
                .cap
                .at()
                .saturating_duration_since(Instant::ZERO)
                .as_nanos();
            write!(out, "old {} by {by} ", old.session.id).expect("a string");
        }
        out.push_str("to ");
        for it in &self.core.targets {
            write!(out, "{} ", number(it)).expect("a string");
        }
    }
}
