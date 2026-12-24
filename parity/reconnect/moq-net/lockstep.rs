//! Our port beside moq-net's own policy, whatever drives that one: moq's tests, its model or our scripts. `patch.sh` adds this to
//! moq-net's module `reconnect`, and gives `Core` a `Twin`.
//!
//! Each call of moq's policy goes to the port too. What both ask for next has to be the same, and so has all that they know, each time
//! included. That goes for the model as well, so moq's state says all of the port's that matters, and its search visits all of both.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ::port::{Address, Clock, Doing, End, Machine, Named, Order, Place, Refusal, State, Tier, Why};

use super::*;

/// Whether the port runs at all. Not while we record what moq's policy does by itself.
pub static IS_ON: AtomicBool = AtomicBool::new(true);

thread_local! {
    /// The random number that moq's policy drew last, if the port hasn't had it.
    static DIE: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Our jitter, which draws an integer. So both wait equally long.
fn between(least: u128, most: u128, die: u32) -> Duration {
    assert_eq!(DIE.replace(Some(die)), None, "two draws in one call");
    let wait = least + (((most - least) * u128::from(die)) >> 32);
    Duration::from_nanos(u64::try_from(wait).expect("a span"))
}

pub fn probe_wait(delay: Duration, die: u32) -> Duration {
    between(delay.as_nanos().div_ceil(2), delay.as_nanos(), die)
}

pub fn retry_wait(delay: Duration, die: u32) -> Duration {
    between(delay.as_nanos().div_ceil(4), delay.as_nanos(), die)
}

fn span(it: Duration) -> u64 {
    u64::try_from(it.as_nanos()).unwrap_or(u64::MAX)
}

fn nanos(it: Instant) -> u64 {
    span(it.saturating_duration_since(Instant::ZERO))
}

/// What the port was told, so that a copy of it can be told the same.
#[derive(Clone, Copy)]
enum Call {
    Next(u64, u32),
    Connected(u64, u64, bool),
    Failed(u64, u64, u64, ::port::Verdict, u32),
    Probed(u64, u64, bool, u32),
    Signed(u64),
    Unsigned(u64, u64),
    Fallback(u64, u64, u32),
    Accepted(u64),
    Synced(u64),
    Idle(u64, bool),
    Goaway(u64, ::port::Goaway),
    Closed(u64, u64),
    Handover,
    Revoked(u64),
    SetClock(Clock, u64),
    Forget,
}

enum Reply {
    Nothing,
    Took(bool),
    Order(Option<Order>),
}

impl Call {
    fn run(self, port: &mut Machine) -> Reply {
        match self {
            Self::Next(now, die) => return Reply::Order(port.next(now, die)),
            Self::Connected(now, id, is_silent) => {
                return Reply::Took(port.connected(now, id, is_silent));
            }
            Self::Failed(now, id, why, verdict, die) => port.failed(now, id, why, verdict, die),
            Self::Probed(now, id, is_reached, die) => {
                return Reply::Took(port.probed(now, id, is_reached, die));
            }
            Self::Signed(id) => return Reply::Took(port.signed(id)),
            Self::Unsigned(id, why) => return Reply::Took(port.unsigned(id, why)),
            Self::Fallback(now, id, die) => port.fallback(now, id, die),
            Self::Accepted(id) => port.accepted(id),
            Self::Synced(id) => port.synced(id),
            Self::Idle(id, is_idle) => port.idle(id, is_idle),
            Self::Goaway(id, goaway) => port.goaway(id, goaway),
            Self::Closed(id, why) => port.closed(id, why),
            Self::Handover => port.handover(),
            Self::Revoked(why) => port.revoked(why),
            Self::SetClock(clock, at) => port.set_clock(clock, at),
            Self::Forget => port.forget(),
        }
        Reply::Nothing
    }
}

/// A call after others.
struct Entry {
    call: Call,
    before: Option<Arc<Entry>>,
}

impl Drop for Entry {
    /// One by one, as a long list would need as deep a stack.
    fn drop(&mut self) {
        let mut before = self.before.take();
        while let Some(mut entry) = before.and_then(Arc::into_inner) {
            before = entry.before.take();
        }
    }
}

/// How the port was made.
struct Begin {
    config: ::port::Config,
    addresses: Vec<Address>,
    now: u64,
}

/// The texts behind the port's numbers.
#[derive(Clone, Default)]
struct Names(Arc<Texts>);

#[derive(Clone, Default)]
struct Texts {
    /// Endpoints, hosts and errors.
    texts: Vec<String>,
    /// The URLs by the port's numbers. A direct target has none.
    addresses: BTreeMap<u64, Option<Url>>,
    /// What moq calls the timeouts of these dials. Only the caller of the policy knows that.
    late: BTreeMap<u64, String>,
    /// How long the policy retries.
    window: Duration,
}

impl Names {
    fn number(&mut self, text: String) -> u64 {
        let found = self.0.texts.iter().position(|it| *it == text);
        let index = found.unwrap_or_else(|| {
            let texts = &mut Arc::make_mut(&mut self.0).texts;
            texts.push(text);
            texts.len() - 1
        });
        index as u64
    }

    fn text(&self, number: u64) -> String {
        self.0.texts[usize::try_from(number).expect("an index")].clone()
    }

    fn address(&mut self, id: u64, url: Option<&Url>, is_fixed: bool) -> Address {
        if !self.0.addresses.contains_key(&id) {
            Arc::make_mut(&mut self.0)
                .addresses
                .insert(id, url.cloned());
        }
        let place = match url {
            Some(url) => Place {
                endpoint: self.number(endpoint(url).to_string()),
                host: self.number(format!("host {:?}", url.host_str())),
                tier: match redirect::scheme_tier(url.scheme()) {
                    2 => Tier::Encrypted,
                    1 => Tier::Plain,
                    _ => Tier::Other,
                },
                is_local: redirect::is_local(url),
            },
            None => Place {
                endpoint: 0,
                host: 0,
                tier: Tier::Other,
                is_local: false,
            },
        };
        Address {
            id,
            place,
            is_fixed,
        }
    }

    fn named(&mut self, uri: &str) -> Named {
        if uri.is_empty() {
            return Named::Nothing;
        }
        let Ok(url) = uri.parse::<Url>() else {
            return Named::Malformed;
        };
        // Those that the caller gave have smaller ones.
        let id = 1000 + self.number(url.to_string());
        Named::There(self.address(id, Some(&url), false))
    }

    /// moq's text of an error. If it is a timeout, the first time decides.
    fn why<E: std::fmt::Display + From<Failure>>(&mut self, it: Why, theirs: Option<&E>) -> String {
        match it {
            Why::Said(number) => self.text(number),
            Why::Slow(id) | Why::Late(id) => {
                if let (None, Some(theirs)) = (self.0.late.get(&id), theirs) {
                    Arc::make_mut(&mut self.0)
                        .late
                        .insert(id, theirs.to_string());
                }
                self.0
                    .late
                    .get(&id)
                    .cloned()
                    .unwrap_or_else(|| format!("{id} is late"))
            }
            Why::Redirected => E::from(Failure::Redirected).to_string(),
            Why::Loop => E::from(Failure::Loop).to_string(),
        }
    }

    fn end<E: std::fmt::Display + From<Failure>>(&mut self, it: End, theirs: Option<&E>) -> String {
        let failure = match it {
            End::Clean => return "clean".into(),
            End::Failed(why) => return self.why(why, theirs),
            End::Exhausted(last) => Failure::Exhausted {
                after: self.0.window,
                last: last.map(|it| self.why::<E>(it, None)),
            },
            End::Refused(why) => Failure::Refused(match why {
                Refusal::Malformed => "the GOAWAY URI is malformed",
                Refusal::Downgrade => "the GOAWAY redirect downgrades the scheme",
                Refusal::Local => "the GOAWAY redirect widens reachability to a local address",
                Refusal::Host => "the GOAWAY redirect leaves the current host",
                Refusal::Pin => "the GOAWAY redirect leaves the host a certificate pin verifies",
            }),
            End::Fixed => Failure::Fixed,
            End::Spent => panic!("2^64 dials"),
        };
        E::from(failure).to_string()
    }

    /// What a caller of moq's policy hears, if this is news. The rest is for Rust alone.
    fn news<E: std::fmt::Display + From<Failure>>(
        &mut self,
        it: &Order,
        theirs: Option<&E>,
    ) -> Option<String> {
        Some(match *it {
            Order::Migrating => "migrating".into(),
            Order::Retired => "retired".into(),
            Order::Offline(None) => "offline".into(),
            Order::Offline(Some(why)) => format!("offline {}", self.why(why, theirs)),
            Order::Retrying(why) => format!("retrying {}", self.why(why, theirs)),
            Order::Done(end) => format!("done {}", self.end(end, theirs)),
            _ => return None,
        })
    }
}

fn error<E>(it: &Change<E>) -> Option<&E> {
    match it {
        Change::Offline(Some(why)) | Change::Retrying(why) | Change::Done(Err(why)) => Some(why),
        _ => None,
    }
}

fn told<E: std::fmt::Display>(it: &Change<E>) -> String {
    match it {
        Change::Migrating => "migrating".into(),
        Change::Retired => "retired".into(),
        Change::Offline(None) => "offline".into(),
        Change::Offline(Some(why)) => format!("offline {why}"),
        Change::Retrying(why) => format!("retrying {why}"),
        Change::Done(Ok(())) => "done clean".into(),
        Change::Done(Err(why)) => format!("done {why}"),
    }
}

/// All that both policies know, without numbers that only one has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
struct Known {
    /// What it does now, and at which address.
    doing: (String, Option<usize>),
    /// When that ends by itself, and whether that is only for the addresses after this one.
    by: Option<(u64, bool)>,
    since: Option<u64>,
    /// What the probe does, its delay and its time.
    probe: Option<(String, u64, Option<u64>)>,
    /// When the time of the old session is up, whether its peer said so, whether it counts, whether it closes, and what a redirect of
    /// its peer would leave.
    old: Option<(u64, bool, bool, bool, Option<String>)>,
    /// Where a redirect sent us.
    moved: Option<String>,
    /// Whether a failure ends the policy.
    is_fast: bool,
    is_wanted: bool,
    delay: u64,
    start: u64,
    last: Option<String>,
    failure: Option<String>,
    walk: Option<String>,
    trail: (Option<String>, u64, u64, bool),
}

/// What moq's policy looks at in a call.
#[derive(Clone, Copy)]
enum Looks {
    Nowhere,
    /// Whether the peer sent a GOAWAY. What watches for that also says when the session has closed, but maybe later than the session.
    Goaway,
    All,
}

/// The port, and what this knows of it. The model's search keeps many copies, so they share what they can.
#[derive(Default)]
pub(super) struct Twin {
    begin: Option<Arc<Begin>>,
    calls: Option<Arc<Entry>>,
    /// `None` in a copy until it is used, or after the end.
    port: Option<Machine>,
    is_over: bool,
    /// The port stays out of it: `IS_ON` was off at the first call, or moq's policy was over by then.
    is_off: bool,
    names: Names,
    /// The dial, the probe and the question that are in flight.
    dial: Option<u64>,
    probe: Option<u64>,
    question: Option<u64>,
    /// The sessions that the port hasn't given back.
    sessions: Vec<u64>,
    /// What the port knows after the last call, as moq's policy does, and what it was told of its sessions.
    known: Arc<Known>,
    facts: Vec<bool>,
}

impl Clone for Twin {
    fn clone(&self) -> Self {
        Self {
            begin: self.begin.clone(),
            calls: self.calls.clone(),
            port: None,
            is_over: self.is_over,
            is_off: self.is_off,
            names: self.names.clone(),
            dial: self.dial,
            probe: self.probe,
            question: self.question,
            sessions: self.sessions.clone(),
            known: self.known.clone(),
            facts: self.facts.clone(),
        }
    }
}

// Two of them are the same if they were told the same, as moq's own state says all the rest: each call sees to that, before and after it.
// Numbers don't count, since there are always new ones.
impl PartialEq for Twin {
    fn eq(&self, other: &Self) -> bool {
        (self.is_over, &self.facts) == (other.is_over, &other.facts)
    }
}

impl Eq for Twin {}

impl Hash for Twin {
    fn hash<H: Hasher>(&self, to: &mut H) {
        (self.is_over, &self.facts).hash(to);
    }
}

impl Twin {
    fn port(&mut self) -> &mut Machine {
        self.port.get_or_insert_with(|| {
            let begin = self.begin.as_ref().expect("a beginning");
            let made = Machine::new(begin.config, begin.addresses.clone().into(), begin.now);
            let mut port = made.unwrap_or_else(|why| panic!("{why:?}"));
            let mut calls = Vec::new();
            let mut entry = self.calls.as_ref();
            while let Some(it) = entry {
                calls.push(it.call);
                entry = it.before.as_ref();
            }
            while let Some(call) = calls.pop() {
                call.run(&mut port);
            }
            port
        })
    }

    fn call(&mut self, call: Call) -> Reply {
        let reply = call.run(self.port());
        let before = self.calls.take();
        self.calls = Some(Arc::new(Entry { call, before }));
        reply
    }

    fn state(&mut self) -> State {
        self.port().state().expect("a policy that goes on")
    }

    fn live(&mut self) -> u64 {
        self.port().live().expect("a live session").0
    }

    fn old(&mut self) -> u64 {
        self.port().old().expect("an old session").0
    }

    /// The first call may come after a test has changed the policy, so this waits for it.
    fn begin<A, E, S, P, D, C>(&mut self, core: &Core<A, E, S, P, D, C>)
    where
        E: std::fmt::Display + From<Failure>,
        C: Signer<A, E, P, D>,
    {
        if matches!(core.phase, Phase::Done) || !IS_ON.load(Ordering::Relaxed) {
            self.is_off = true;
            return;
        }
        let Config {
            backoff,
            goaway,
            restart,
            timeout,
            once,
            pinned,
        } = core.config;
        Arc::make_mut(&mut self.names.0).window = backoff.timeout.unwrap_or_default();
        let urls = core.io.urls();
        let config = ::port::Config {
            backoff: ::port::Backoff {
                initial: span(backoff.initial),
                multiplier: backoff.multiplier,
                max: backoff.max.map(span),
                healthy: span(backoff.healthy),
                window: backoff.timeout.map(span),
            },
            redirect: match goaway.redirect {
                Redirect::Follow => ::port::Redirect::Follow,
                Redirect::SameHost => ::port::Redirect::SameHost,
                Redirect::Ignore => ::port::Redirect::Ignore,
            },
            handover: span(goaway.handover),
            restart: match restart {
                Restart::Redial => ::port::Restart::Redial,
                Restart::Handoff => ::port::Restart::Handoff,
            },
            connect: timeout.map(span),
            is_once: once,
            is_pinned: pinned,
            // Some of moq's tests start with a policy that has had a session.
            is_patient: core.retry_from_startup || core.established,
            is_direct: urls.is_none(),
            is_signed: core.io.is_signed(),
        };
        let mut addresses = Vec::new();
        for (index, target) in core.targets.iter().enumerate() {
            let is_fixed = urls.is_some_and(|urls| (urls.fixed)(target));
            let address = self
                .names
                .address(index as u64, core.io.url(target), is_fixed);
            addresses.push(address);
        }
        self.begin = Some(Arc::new(Begin {
            config,
            addresses,
            now: nanos(core.retry.start),
        }));
        self.known = self.known::<E>(None).into();
    }

    /// Tells the port what the sessions and questions of moq's policy have to say, each when that policy looks for it.
    fn hear<A, E, S, P, D, C>(&mut self, core: &mut Core<A, E, S, P, D, C>, looks: Looks)
    where
        E: std::fmt::Display + From<Error> + From<Failure>,
        C: Sessions<S> + Signer<A, E, P, D>,
    {
        self.follow(core);
        if let Looks::Nowhere = looks {
            return;
        }
        let noop = &kio::Waiter::noop();
        let state = self.state();
        let said = |names: &mut Names, it: Error| names.number(E::from(it).to_string());
        if let (Phase::Live(live), Some(known)) = (&core.phase, state.live) {
            let id = self.live();
            if !known.is_accepted && core.io.accepted(&live.session, noop) {
                self.call(Call::Accepted(id));
            }
            if !known.is_synced && core.io.synced(&live.session, noop) {
                self.call(Call::Synced(id));
            }
            let goaway = core.io.goaway(&live.session, noop);
            if !known.facts.is_closed
                && let Poll::Ready(why) = core.io.closed(&live.session, noop)
                && (matches!(looks, Looks::All) || goaway.is_ready())
            {
                let why = said(&mut self.names, why);
                self.call(Call::Closed(id, why));
            }
            if !known.facts.is_told {
                self.goaway(id, goaway);
            }
        }
        if let (Some(old), Some(known)) = (&core.predecessor, state.old) {
            let id = self.old();
            let is_idle = core.io.idle(&old.session, noop);
            if known.facts.is_idle != is_idle {
                self.call(Call::Idle(id, is_idle));
            }
            if !known.facts.is_told {
                self.goaway(id, core.io.goaway(&old.session, noop));
            }
            if !known.facts.is_closed
                && let Poll::Ready(why) = core.io.closed(&old.session, noop)
            {
                let why = said(&mut self.names, why);
                self.call(Call::Closed(id, why));
            }
        }
        self.answer(core);
        if let Some(why) = core.io.ended() {
            let why = said(&mut self.names, why);
            self.call(Call::Revoked(why));
        }
    }

    fn goaway(&mut self, id: u64, it: Poll<crate::Result<goaway::Goaway>>) {
        if let Poll::Ready(Ok(it)) = it {
            let to = self.names.named(it.uri());
            let deadline = it.timeout().map(span);
            self.call(Call::Goaway(id, ::port::Goaway { to, deadline }));
        }
    }

    fn answer<A, E, S, P, D, C>(&mut self, core: &mut Core<A, E, S, P, D, C>)
    where
        E: std::fmt::Display,
        C: Signer<A, E, P, D>,
    {
        let Some(id) = self.question else { return };
        let pending = match &core.phase {
            Phase::Signing { pending, .. } => pending,
            Phase::Live(live) => match &live.probe {
                Some(Probe {
                    state: Probing::Signing { pending, .. },
                    ..
                }) => pending,
                _ => return,
            },
            _ => return,
        };
        let took = match core.io.answer(pending, &kio::Waiter::noop()) {
            Poll::Pending => return,
            Poll::Ready(Ok(_)) => self.call(Call::Signed(id)),
            Poll::Ready(Err(why)) => {
                let why = self.names.number(why.to_string());
                self.call(Call::Unsigned(id, why))
            }
        };
        assert!(
            matches!(took, Reply::Took(true)),
            "question {id} isn't open"
        );
        self.question = None;
    }

    /// The model sets the times of moq's policy, and forgets what doesn't matter to it.
    fn follow<A, E, S, P, D, C>(&mut self, core: &Core<A, E, S, P, D, C>)
    where
        E: std::fmt::Display + From<Failure>,
        C: Signer<A, E, P, D>,
    {
        let theirs = theirs(core);
        if *self.known == theirs || matches!(core.phase, Phase::Done) {
            return;
        }
        let mine = Arc::clone(&self.known);
        let at = |it: &Known| it.probe.as_ref().and_then(|it| it.2);
        let times = [
            (Clock::By, mine.by.map(|it| it.0), theirs.by.map(|it| it.0)),
            (Clock::Since, mine.since, theirs.since),
            (Clock::Probe, at(&mine), at(&theirs)),
            (
                Clock::Old,
                mine.old.as_ref().map(|it| it.0),
                theirs.old.as_ref().map(|it| it.0),
            ),
        ];
        for (clock, mine, theirs) in times {
            if let (Some(mine), Some(theirs)) = (mine, theirs)
                && mine != theirs
            {
                self.call(Call::SetClock(clock, theirs));
            }
        }
        let delay = |it: &Known| it.probe.as_ref().map(|it| it.1);
        if mine.last != theirs.last || mine.trail != theirs.trail || delay(&mine) != delay(&theirs)
        {
            self.call(Call::Forget);
        }
        self.known = self.known::<E>(None).into();
        assert_eq!(*self.known, theirs, "what a test changed");
    }

    /// The port does what moq's policy just did.
    fn next<A, E, S, P, D, C, H>(
        &mut self,
        core: &mut Core<A, E, S, P, D, C>,
        now: u64,
        step: &Step<A, E, H>,
    ) where
        E: std::fmt::Display + From<Error> + From<Failure>,
        C: Signer<A, E, P, D>,
    {
        let die = DIE.take().unwrap_or(0);
        loop {
            let Reply::Order(order) = self.call(Call::Next(now, die)) else {
                unreachable!()
            };
            let Some(order) = order else {
                assert!(matches!(step, Step::Wait(None)), "the port is over");
                return;
            };
            match (order, step) {
                (Order::Leave(_) | Order::Finish(_), _) => {}
                (Order::Release { id, .. }, _) => {
                    let index = self.sessions.iter().position(|it| *it == id);
                    self.sessions
                        .remove(index.unwrap_or_else(|| panic!("{id} is no session")));
                }
                (Order::Sign { id, .. }, _) => {
                    self.question = Some(id);
                    // moq's policy looks for the answer in the same call.
                    self.answer(core);
                }
                (Order::Abandon(id), _) => {
                    let id = Some(id);
                    let is_told =
                        self.dial == id || (self.probe == id && matches!(step, Step::Abandon));
                    for it in [&mut self.dial, &mut self.probe, &mut self.question] {
                        if *it == id {
                            *it = None;
                        }
                    }
                    if is_told {
                        assert!(matches!(step, Step::Abandon), "moq keeps {id:?}");
                        return;
                    }
                }
                (Order::Established(_), Step::Established(_)) => return,
                (Order::Dial { id, address }, Step::Dial(it)) => {
                    assert_eq!(
                        self.names.0.addresses[&address].as_ref(),
                        core.io.url(&it.target)
                    );
                    self.dial = Some(id);
                    return;
                }
                (Order::Probe { id, address }, Step::Probe(it)) => {
                    assert_eq!(
                        self.names.0.addresses[&address].as_ref(),
                        core.io.url(&it.target)
                    );
                    self.probe = Some(id);
                    return;
                }
                (Order::Wait(at), Step::Wait(theirs)) => {
                    assert_eq!(at, theirs.map(nanos), "ours waits, and moq's");
                    return;
                }
                (order, Step::Publish(change)) => {
                    let ours = self.names.news(&order, error(change));
                    assert_eq!(
                        ours,
                        Some(told(change)),
                        "ours does {order:?}, and moq's this"
                    );
                    if let Order::Done(_) = order {
                        assert!(
                            self.sessions.is_empty(),
                            "nobody closes {:?}",
                            self.sessions
                        );
                        self.is_over = true;
                    }
                    return;
                }
                (order, step) => {
                    let step = match step {
                        Step::Established(_) => "Established".into(),
                        Step::Dial(_) => "Dial".into(),
                        Step::Probe(_) => "Probe".into(),
                        Step::Abandon => "Abandon".into(),
                        Step::Wait(at) => format!("Wait({:?})", at.map(nanos)),
                        Step::Publish(_) => unreachable!(),
                    };
                    panic!("ours does {order:?}, and moq's {step}");
                }
            }
        }
    }

    /// What the port knows. moq's policy says what it calls the timeouts.
    fn known<E: std::fmt::Display + From<Failure>>(
        &mut self,
        theirs: Option<[Option<&E>; 3]>,
    ) -> Known {
        let state = self.state();
        let first = self.port().addresses().first().copied();
        let is_patient = self.begin.as_ref().expect("a beginning").config.is_patient;
        let [last, failure, walk] = theirs.unwrap_or_default();
        let names = &mut self.names;
        let doing = |it: Doing| match it {
            // moq's policy doesn't look before its next step. The facts say so.
            Doing::Answered => format!("{:?}", Doing::Asking),
            it => format!("{it:?}"),
        };
        Known {
            doing: (doing(state.doing), state.index),
            by: state.by.map(|it| (it, state.is_slow)),
            since: state.live.map(|it| it.since),
            probe: state
                .live
                .and_then(|it| it.probe)
                .map(|it| (doing(it.doing), it.delay, it.by)),
            old: state.old.map(|it| {
                let watch = it.watch.map(|it| names.text(it));
                (it.by, it.is_fixed, it.is_running, it.is_closing, watch)
            }),
            moved: match first {
                Some(id) if state.is_moved => names.0.addresses[&id].as_ref().map(Url::to_string),
                _ => None,
            },
            is_fast: !is_patient && !state.is_established,
            is_wanted: state.is_wanted,
            delay: state.delay,
            start: state.start,
            last: state.last.map(|it| names.why(it, last)),
            failure: state.failure.map(|it| names.why(it, failure)),
            walk: state.walk.map(|it| names.why(it, walk)),
            trail: (
                state.trail.mark.map(|it| names.text(it)),
                state.trail.span,
                state.trail.hops,
                state.trail.looped,
            ),
        }
    }

    /// Both know the same after a call.
    fn same<A, E, S, P, D, C>(&mut self, core: &Core<A, E, S, P, D, C>)
    where
        E: std::fmt::Display + From<Failure>,
        C: Signer<A, E, P, D>,
    {
        assert_eq!(DIE.take(), None, "a draw that the port didn't get");
        if self.is_over {
            assert!(
                matches!(core.phase, Phase::Done) && core.queue.is_empty(),
                "only ours is over"
            );
            self.known = Arc::default();
            self.facts.clear();
            return;
        }
        let is_done = matches!(core.phase, Phase::Done);
        let mut errors = core.queue.iter().map(error);
        let mut news = Vec::new();
        let told_by_port = self.port().told();
        for order in told_by_port.iter() {
            if let Order::Migrating | Order::Retired | Order::Offline(_) | Order::Retrying(_) =
                order
            {
                let theirs = errors
                    .next()
                    .unwrap_or_else(|| panic!("ours has yet to tell {order:?}"));
                news.extend(self.names.news(order, theirs));
            }
        }
        // Ours says so by its state.
        assert_eq!(
            errors.count(),
            usize::from(is_done),
            "moq's has more to tell"
        );
        let theirs: Vec<_> = core.queue.iter().map(told).collect();
        assert_eq!(
            news[..],
            theirs[..news.len()],
            "what ours has yet to tell, and moq's"
        );
        let state = self.state();
        assert_eq!(matches!(state.doing, Doing::Over), is_done, "one is over");
        let known = if is_done {
            Known::default()
        } else {
            self.known(
                [
                    core.retry.last.as_ref(),
                    core.failure.as_ref(),
                    core.walk.as_ref(),
                ]
                .into(),
            )
        };
        assert_eq!(known, theirs_or_nothing(core), "what ours knows, and moq's");
        if *self.known != known {
            self.known = known.into();
        }
        self.facts = facts(&state);
        // Something for Rust alone.
        self.facts.push(told_by_port.len() > news.len());
    }
}

/// What the port was told and may still read, for the model's search to tell states apart. moq's model forgets the rest too.
fn facts(it: &State) -> Vec<bool> {
    let mut facts = vec![it.doing == Doing::Answered];
    let is_established = !matches!(it.doing, Doing::Pending);
    if let Some(live) = it.live {
        // Only the old session waits for this. There is none later, unless this one leaves.
        let is_waited_for = it.old.is_some_and(|it| !it.is_closing);
        facts.extend([
            live.facts.is_closed,
            live.facts.is_told && it.doing != Doing::Handoff,
            live.is_silent && !is_established,
            live.is_accepted && !is_established,
            live.is_synced && (is_waited_for || !is_established),
            live.probe.is_some_and(|it| it.doing == Doing::Answered),
        ]);
    }
    if let Some(old) = it.old {
        // Whether it is idle is told again before each step that reads it.
        facts.extend([
            old.facts.is_closed,
            old.facts.is_told && old.watch.is_some(),
        ]);
    }
    facts
}

/// What moq's policy knows, or nothing once it only has to say so.
fn theirs_or_nothing<A, E, S, P, D, C>(core: &Core<A, E, S, P, D, C>) -> Known
where
    E: std::fmt::Display,
    C: Signer<A, E, P, D>,
{
    if matches!(core.phase, Phase::Done) {
        Known::default()
    } else {
        theirs(core)
    }
}

/// What moq's policy knows.
fn theirs<A, E, S, P, D, C>(core: &Core<A, E, S, P, D, C>) -> Known
where
    E: std::fmt::Display,
    C: Signer<A, E, P, D>,
{
    let by = |it: &Option<(Instant, Failure)>| {
        it.as_ref()
            .map(|it| (nanos(it.0), matches!(it.1, Failure::Attempt(_))))
    };
    let (doing, index, by) = match &core.phase {
        Phase::Start => (Doing::Start, None, None),
        Phase::Next { index } => (Doing::Next, Some(*index), None),
        Phase::Signing {
            index, deadline, ..
        } => (Doing::Asking, Some(*index), by(deadline)),
        Phase::Dialing(it) => (Doing::Dialing, Some(it.index), by(&it.deadline)),
        Phase::Live(live) => match &live.stage {
            Stage::Pending(deadline) => (Doing::Pending, Some(live.index), by(deadline)),
            Stage::Serving => (Doing::Serving, Some(live.index), None),
            Stage::Observed(at) => (Doing::Observed(nanos(*at)), Some(live.index), None),
            Stage::Handoff => (Doing::Handoff, Some(live.index), None),
        },
        Phase::Backoff { until, restart } => {
            let doing = if *restart {
                Doing::Restarting
            } else {
                Doing::Waiting
            };
            (doing, None, Some((nanos(*until), false)))
        }
        Phase::Done => (Doing::Over, None, None),
    };
    let live = match &core.phase {
        Phase::Live(live) => Some(live),
        _ => None,
    };
    let text = |it: &Option<E>| it.as_ref().map(E::to_string);
    Known {
        doing: (format!("{doing:?}"), index),
        by,
        since: live.map(|it| nanos(it.since)),
        probe: live.and_then(|it| it.probe.as_ref()).map(|it| {
            let (doing, by) = match &it.state {
                Probing::Due(at) => (Doing::Waiting, Some(*at)),
                Probing::Signing { deadline, .. } => (Doing::Asking, *deadline),
                Probing::Dialing { deadline, .. } => (Doing::Dialing, *deadline),
            };
            (format!("{doing:?}"), span(it.delay), by.map(nanos))
        }),
        old: core.predecessor.as_ref().map(|it| {
            let watch = it.redirect.as_ref().map(|it| endpoint(it).to_string());
            let is_fixed = matches!(it.cap, Cap::Peer(_));
            (
                nanos(it.cap.at()),
                is_fixed,
                it.cap.due().is_some(),
                it.closing,
                watch,
            )
        }),
        moved: core
            .configured
            .as_ref()
            .and_then(|_| core.io.url(&core.targets[0]).map(Url::to_string)),
        is_fast: !core.retry_from_startup && !core.established,
        is_wanted: core.requested,
        delay: span(core.retry.delay),
        start: nanos(core.retry.start),
        last: text(&core.retry.last),
        failure: text(&core.failure),
        walk: text(&core.walk),
        trail: core.redirects.seen(),
    }
}

/// Each call of moq's policy, by its old name. `patch.sh` gives what moq's own does the names with `alone`.
impl<A, E, S, P, D, C> Core<A, E, S, P, D, C>
where
    A: Clone,
    E: Clone + std::fmt::Display + From<Error> + From<Failure>,
    C: Sessions<S> + Signer<A, E, P, D>,
{
    /// Has moq's policy do this, and then the port.
    fn beside<R>(
        &mut self,
        looks: Looks,
        moq: impl FnOnce(&mut Self) -> R,
        port: impl FnOnce(&mut Twin, &mut Self, &R),
    ) -> R {
        let mut twin = std::mem::take(&mut self.twin);
        DIE.set(None);
        if twin.begin.is_none() && !twin.is_off {
            twin.begin(self);
        }
        if twin.is_off || twin.is_over {
            let result = moq(self);
            DIE.set(None);
            self.twin = twin;
            return result;
        }
        twin.hear(self, looks);
        let result = moq(self);
        port(&mut twin, self, &result);
        twin.same(self);
        self.twin = twin;
        result
    }

    pub(super) fn poll(&mut self, now: Instant, waiter: &kio::Waiter) -> Step<A, E, C::Handle> {
        // It first says what it has yet to tell.
        let looks = if self.queue.is_empty() {
            Looks::All
        } else {
            Looks::Nowhere
        };
        self.beside(
            looks,
            |it| it.poll_alone(now, waiter),
            |twin, core, step| twin.next(core, nanos(now), step),
        )
    }

    pub(super) fn connected(&mut self, now: Instant, session: S) {
        let is_silent = self.io.is_silent(&session);
        self.beside(
            Looks::Nowhere,
            |it| it.connected_alone(now, session),
            |twin, _, ()| {
                if let Some(id) = twin.dial.take() {
                    let took = twin.call(Call::Connected(nanos(now), id, is_silent));
                    assert!(matches!(took, Reply::Took(true)), "the port refuses {id}");
                    twin.sessions.push(id);
                }
            },
        );
    }

    pub(super) fn failed(&mut self, now: Instant, err: E, verdict: Verdict) {
        let text = err.to_string();
        self.beside(
            Looks::Nowhere,
            |it| it.failed_alone(now, err, verdict),
            |twin, _, ()| {
                let die = DIE.take().unwrap_or(0);
                if let Some(id) = twin.dial.take() {
                    let why = twin.names.number(text);
                    let verdict = match verdict {
                        Verdict::Retry => ::port::Verdict::Retry,
                        Verdict::Unusable => ::port::Verdict::Unusable,
                        Verdict::Settled => ::port::Verdict::Settled,
                    };
                    twin.call(Call::Failed(nanos(now), id, why, verdict, die));
                }
            },
        );
    }

    pub(super) fn probed(&mut self, now: Instant, result: Result<(), E>) -> bool {
        let is_reached = result.is_ok();
        self.beside(
            Looks::Goaway,
            |it| it.probed_alone(now, result),
            |twin, _, is_dial| {
                let die = DIE.take().unwrap_or(0);
                let Some(id) = twin.probe.take() else {
                    assert!(!is_dial, "no probe of ours");
                    return;
                };
                let Reply::Took(took) = twin.call(Call::Probed(nanos(now), id, is_reached, die))
                else {
                    unreachable!()
                };
                assert_eq!(
                    took, *is_dial,
                    "whether the probe of ours is the dial, and moq's"
                );
                if took {
                    twin.dial = Some(id);
                }
            },
        )
    }

    pub(super) fn fallback(&mut self, now: Instant) {
        self.beside(
            Looks::Nowhere,
            |it| it.fallback_alone(now),
            |twin, core, ()| {
                let die = DIE.take().unwrap_or(0);
                if let Phase::Live(_) = &core.phase {
                    let id = twin.live();
                    twin.call(Call::Fallback(nanos(now), id, die));
                }
            },
        );
    }

    pub(super) fn handover(&mut self) {
        self.beside(
            Looks::Nowhere,
            |it| it.handover_alone(),
            |twin, _, ()| {
                twin.call(Call::Handover);
            },
        );
    }
}
