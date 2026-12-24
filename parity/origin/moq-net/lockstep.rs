//! Our port beside moq-net's own front, whatever drives that one: moq's tests, its model or our scripts. `patch.sh` adds this to moq-net's
//! module `front`, and gives `Front` a `Twin`.
//!
//! Each event of moq's front goes to the port too. What both ask for has to be the same, and so has what they know of each track.

use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};

use ::port::{Config, Id, Kind, Machine, Order, Why};

use super::*;

/// Whether the port runs at all. Not while we record what moq's front does by itself.
pub static IS_ON: AtomicBool = AtomicBool::new(true);

#[derive(Default)]
pub struct Twin(Option<Box<Port>>);

impl std::fmt::Debug for Twin {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

impl Clone for Twin {
    /// The same again, as the port has no clone.
    fn clone(&self) -> Self {
        Self(self.0.as_ref().map(|port| {
            let mut copy = Port::new(port.config);
            for (event, gone) in &port.story {
                copy.step(event.clone(), gone);
                copy.did();
            }
            copy.story = port.story.clone();
            copy.excluded = port.excluded.clone();
            Box::new(copy)
        }))
    }
}

/// What moq's front was before an event.
pub struct Before {
    pub is_ended: bool,
    is_resolved: bool,
    asking: Option<u64>,
    alternates: Vec<(u64, Alternate)>,
    serving: Option<u64>,
}

impl Before {
    pub fn of(front: &Front) -> Self {
        Self {
            is_ended: front.ended,
            is_resolved: front.resolved,
            asking: front.asking(),
            alternates: front
                .held_alternates
                .iter()
                .map(|(route, it)| (*route, *it))
                .collect(),
            serving: front.serving(),
        }
    }
}

/// How something is written, whichever of the two did it. Those of one group keep their order.
type Line = (String, String);

pub fn text(err: &Error) -> String {
    format!("{err:?}")
}

fn moment(at: Instant) -> u64 {
    u64::try_from(at.saturating_duration_since(Instant::ZERO).as_nanos()).unwrap_or(u64::MAX)
}

/// What moq's front did, with what its driver would see it no longer needs.
pub fn did(front: &Front, before: &Before, answered: Option<u64>, actions: &[Action]) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut add = |group: &str, line: String| lines.push((group.to_string(), line));
    let mut detached = Vec::new();
    for action in actions {
        match action {
            Action::Reselect => add("reselect", String::new()),
            Action::Request { route } => add("request", route.to_string()),
            Action::RequestAlternate { route } => add(&format!("alternate {route}"), String::new()),
            Action::Detach { source, drain } => {
                detached.push(*source);
                add(&format!("detach {source}"), drain.to_string());
            }
            Action::Resolve => add("resolve", String::new()),
            Action::Arm { at } => add("arm", format!("{:?}", at.map(moment))),
            Action::Retire => add("retire", String::new()),
            Action::End { err } => add("end", text(err)),
            Action::Query { track, source } => add(&key(track), format!("query {source}")),
            Action::Splice { track, source } => add(&key(track), format!("splice {source}")),
            Action::Park { track } => add(&key(track), "park".into()),
            Action::Forget { track } => add(&key(track), "forget".into()),
            Action::Reroute { track, source } => add(&key(track), format!("reroute {source}")),
            Action::Conclude { track } => add(&key(track), "conclude".into()),
            Action::Finish { track } => add(&key(track), "finish".into()),
            Action::Abort { track, refusal } => {
                add(&key(track), format!("abort {}", text(refusal.error())));
            }
            Action::Watch {
                track,
                route,
                source,
                patience,
            } => {
                add(
                    &standby(track),
                    format!("watch {route} {source:?} {patience}"),
                );
            }
            Action::Unwatch { track } => add(&standby(track), "unwatch".into()),
        }
    }
    if before.is_ended {
        return lines;
    }
    // Nobody waits for these any more, which moq's driver finds by asking.
    let is_over = front.ended;
    if let Some(route) = before.asking
        && (is_over || front.asking() != Some(route))
        && answered != Some(route)
    {
        add(&format!("abandon {route}"), String::new());
    }
    for (route, held) in &before.alternates {
        if *held == Alternate::Asking && (is_over || front.held_alternates.get(route) == None) {
            add(&format!("abandon-alternate {route}"), String::new());
        }
    }
    if is_over {
        if !before.is_resolved {
            add("reject", String::new());
        }
        let attached = front.alternate_sources();
        for source in before.serving.into_iter().chain(attached) {
            if !detached.contains(&source) {
                add(&format!("detach {source}"), true.to_string());
            }
        }
        for (name, track) in &front.tracks {
            if track.wanted && track.ended.is_none() {
                let lost = front.lost(name).as_ref().map(text);
                add(&key(name), format!("release {lost:?}"));
            }
        }
    }
    lines
}

fn key(track: &track::Key) -> String {
    format!("track {track:?}")
}

/// The orders for a track's standby come in any order with those for its copy.
fn standby(track: &track::Key) -> String {
    format!("standby {track:?}")
}

fn grouped(lines: Vec<Line>) -> BTreeMap<String, Vec<String>> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for (group, line) in lines {
        groups.entry(group).or_default().push(line);
    }
    groups
}

/// The port, and the names behind its numbers.
struct Port {
    config: Config,
    machine: Machine,
    tracks: BTreeMap<track::Key, Id>,
    /// The tracks that moq has forgotten, or replaced by another of the same name.
    replaced: Vec<Id>,
    /// The port's number of each source of moq.
    sources: BTreeMap<u64, u64>,
    texts: Vec<String>,
    infos: Vec<track::Info>,
    excluded: BTreeSet<u64>,
    armed: Option<u64>,
    /// What was told, and the excluded routes that were gone by then.
    story: Vec<(Event, Vec<u64>)>,
}

/// The other half of `Front::step`.
impl Front {
    pub(in crate::model) fn step(&mut self, event: Event) -> Vec<Action> {
        if !IS_ON.load(Ordering::Relaxed) {
            return self.step_alone(event);
        }
        let mut port = self.twin.0.take().unwrap_or_else(|| {
            Box::new(Port::new(Config {
                linger: u64::try_from(self.linger.as_nanos()).expect("a linger"),
                has_standby: self.standby,
                tracks: u32::MAX,
                alternates: u32::MAX,
            }))
        });
        let gone: Vec<u64> = port
            .excluded
            .iter()
            .filter(|it| !self.excluded.contains(it))
            .copied()
            .collect();
        let before = Before::of(self);
        let actions = self.step_alone(event.clone());
        let (answered, dropped) = port.step(event.clone(), &gone);
        port.story.push((event, gone));
        port.excluded = self.excluded.iter().copied().collect();
        let mut theirs = did(self, &before, answered, &actions);
        // The port never takes a source that nobody waits for.
        if let Some(source) = dropped {
            let at = theirs
                .iter()
                .position(|it| it.0 == format!("detach {source}"));
            theirs.remove(at.expect("moq takes a source that the port doesn't"));
        }
        port.compare(self, theirs);
        self.twin.0 = Some(port);
        actions
    }
}

impl Port {
    fn new(config: Config) -> Self {
        let mut machine = Machine::new(config);
        assert_eq!(machine.next(), Some(Order::Reselect));
        assert_eq!(machine.next(), None);
        Self {
            config,
            machine,
            tracks: BTreeMap::new(),
            replaced: Vec::new(),
            sources: BTreeMap::new(),
            texts: Vec::new(),
            infos: Vec::new(),
            excluded: BTreeSet::new(),
            armed: None,
            story: Vec::new(),
        }
    }

    fn why(&mut self, err: &Error) -> Why {
        let text = text(err);
        let found = self.texts.iter().position(|it| *it == text);
        let number = found.unwrap_or_else(|| {
            self.texts.push(text);
            self.texts.len() - 1
        });
        let kind = match err.retry() {
            crate::Retry::Same => Kind::Passing,
            crate::Retry::Reroute => Kind::Unroutable,
            crate::Retry::Never => Kind::Final,
        };
        Why::Said {
            number: number as u64,
            kind,
        }
    }

    fn info(&mut self, info: &track::Info) -> u64 {
        let found = self.infos.iter().position(|it| it == info);
        let number = found.unwrap_or_else(|| {
            self.infos.push(info.clone());
            self.infos.len() - 1
        });
        number as u64
    }

    fn source(&self, source: u64) -> u64 {
        self.sources
            .get(&source)
            .copied()
            .unwrap_or(u64::MAX - source)
    }

    /// Tells the port of an event. Returns the route that has answered, and the source that the port doesn't take.
    fn step(&mut self, event: Event, gone: &[u64]) -> (Option<u64>, Option<u64>) {
        let candidate = |it: Candidate| ::port::Candidate {
            route: it.route,
            is_local: it.local,
            is_carried: it.carried,
            is_claim: it.claim,
            is_draining: it.draining,
        };
        let track = event.track().and_then(|it| self.tracks.get(it)).copied();
        match event {
            Event::Selected {
                best,
                serving_closing,
                superseded,
            } => {
                self.machine
                    .selected(gone, best.map(candidate), serving_closing, superseded);
            }
            Event::Resolved {
                route,
                result: Ok(source),
            } => match self.machine.attached(route) {
                Some(ours) => {
                    self.sources.insert(source, ours);
                    return (Some(route), None);
                }
                None => return (None, (!self.machine.is_over()).then_some(source)),
            },
            Event::Resolved {
                route,
                result: Err(refusal),
            } => {
                let why = self.why(&refusal.err);
                self.machine.refused(route, why, refusal.standing);
                return (Some(route), None);
            }
            Event::SourceClosed { source } => self.machine.source_closed(self.source(source)),
            Event::TrackAssigned { track: name, now } => {
                self.replaced.extend(track);
                if let Some(ours) = self.machine.open_track(name.meta, track, moment(now)) {
                    self.tracks.insert(name, ours);
                }
            }
            Event::TrackInfo {
                track: _,
                source,
                closing,
                result,
            } => {
                let answer = match result {
                    Ok(info) => Ok(self.info(&info)),
                    Err(refusal) => Err(self.why(refusal.error())),
                };
                if let Some(track) = track {
                    self.machine
                        .track_info(track, self.source(source), closing, answer);
                }
            }
            Event::TrackEnded {
                track: _,
                source,
                closing,
                result,
                delivered,
            } => {
                let failure = result.err().map(|err| self.why(&err));
                if let Some(track) = track {
                    self.machine.track_ended(
                        track,
                        self.source(source),
                        closing,
                        failure,
                        delivered,
                    );
                }
            }
            Event::Wanted { .. } => track.into_iter().for_each(|it| self.machine.wanted(it)),
            Event::Unwanted { track: _, now } => {
                track
                    .into_iter()
                    .for_each(|it| self.machine.unwanted(it, moment(now)));
            }
            Event::Deadline { now } => {
                self.armed = None;
                self.machine.deadline(moment(now));
            }
            Event::Forgotten { track: name } => {
                if let Some(track) = track {
                    // Only moq's tests forget one that is still read, which the port keeps.
                    if self.machine.view(track).is_some_and(|it| it.is_read) {
                        self.machine.unwanted(track, 0);
                    }
                    self.machine.forgotten(track);
                    self.tracks.remove(&name);
                    self.replaced.push(track);
                }
            }
            Event::Held => self.machine.held(),
            Event::Unheld => self.machine.unheld(),
            Event::Retired => self.machine.retired(),
            Event::Closed => self.machine.close(),
            Event::Alternates { routes } => {
                self.machine
                    .alternates(routes.into_iter().map(candidate).collect());
            }
            Event::AlternateResolved {
                route,
                result: Ok(source),
            } => match self.machine.alternate_attached(route) {
                Some(ours) => _ = self.sources.insert(source, ours),
                None => return (None, (!self.machine.is_over()).then_some(source)),
            },
            Event::AlternateResolved {
                route,
                result: Err(_),
            } => self.machine.alternate_refused(route),
            Event::Lagged { .. } => track.into_iter().for_each(|it| self.machine.lagged(it)),
            Event::Quiet { .. } => track.into_iter().for_each(|it| self.machine.quiet(it)),
            Event::Sweep { .. } => track.into_iter().for_each(|it| self.machine.sweep(it)),
        }
        (None, None)
    }

    fn said(&self, why: Why) -> String {
        match why {
            Why::Said { number, .. } => {
                self.texts[usize::try_from(number).expect("an index")].clone()
            }
            Why::Unroutable => text(&Error::Stream(crate::StreamError::Unroutable)),
            Why::Differs => text(&Error::Stream(crate::StreamError::NotSupported)),
            Why::Retired => text(&Error::Stream(crate::StreamError::Cancel)),
            Why::Closed => text(&Error::Closed),
        }
    }

    fn theirs(&self, source: u64) -> u64 {
        let found = self.sources.iter().find(|it| *it.1 == source);
        *found.expect("a source that moq has").0
    }

    /// What the port did, in moq's terms.
    fn did(&mut self) -> Vec<Line> {
        let mut lines = Vec::new();
        let mut armed = None;
        while let Some(order) = self.machine.next() {
            let name = |id: Id| self.tracks.iter().find(|it| *it.1 == id).map(|it| it.0);
            let on = |id: Id| name(id).map(key);
            let (group, line) = match order {
                Order::Reselect => (Some("reselect".into()), String::new()),
                Order::Request(route) => (Some("request".into()), route.to_string()),
                Order::RequestAlternate(route) => {
                    (Some(format!("alternate {route}")), String::new())
                }
                Order::Abandon(route) => (Some(format!("abandon {route}")), String::new()),
                Order::AbandonAlternate(route) => {
                    (Some(format!("abandon-alternate {route}")), String::new())
                }
                Order::Detach {
                    source,
                    is_draining,
                } => (
                    Some(format!("detach {}", self.theirs(source))),
                    is_draining.to_string(),
                ),
                Order::Resolve => (Some("resolve".into()), String::new()),
                Order::Reject => (Some("reject".into()), String::new()),
                Order::Arm(at) => {
                    armed = Some(at);
                    continue;
                }
                Order::Retire => (Some("retire".into()), String::new()),
                Order::End(why) => (Some("end".into()), self.said(why)),
                Order::Query { track, source } => {
                    (on(track), format!("query {}", self.theirs(source)))
                }
                Order::Splice { track, source } => {
                    (on(track), format!("splice {}", self.theirs(source)))
                }
                Order::Park(track) => (on(track), "park".into()),
                Order::Forget(track) => (on(track), "forget".into()),
                Order::Reroute { track, source } => {
                    (on(track), format!("reroute {}", self.theirs(source)))
                }
                Order::Conclude(track) => (on(track), "conclude".into()),
                Order::Finish(track) => (on(track), "finish".into()),
                Order::Abort { track, why } => (on(track), format!("abort {}", self.said(why))),
                Order::Release { track, why } => (
                    on(track),
                    format!("release {:?}", why.map(|it| self.said(it))),
                ),
                Order::Watch {
                    track,
                    route,
                    source,
                    patience,
                } => {
                    let source = source.map(|it| self.theirs(it));
                    (
                        name(track).map(standby),
                        format!("watch {route} {source:?} {patience}"),
                    )
                }
                Order::Unwatch(track) => (name(track).map(standby), "unwatch".into()),
            };
            match group {
                Some(group) => lines.push((group, line)),
                // Those who still read a track that moq forgets.
                None => assert!(
                    matches!(order, Order::Release { track, .. } | Order::Park(track) if self.replaced.contains(&track)),
                    "{order:?} after\n{}",
                    self.told(),
                ),
            }
        }
        // It arms twice where we made two events of one. `real.rs` compares each.
        if let Some(at) = armed.filter(|at| *at != self.armed) {
            self.armed = at;
            lines.push(("arm".into(), format!("{at:?}")));
        }
        lines
    }

    fn compare(&mut self, front: &Front, theirs: Vec<Line>) {
        let ours = grouped(self.did());
        let theirs = grouped(theirs);
        assert!(
            ours == theirs,
            "{}\nmoq:  {theirs:?}\nours: {ours:?}",
            self.told()
        );
        assert_eq!(self.machine.is_over(), front.ended, "{}", self.told());
        if front.ended {
            return;
        }
        assert_eq!(self.machine.news(), front.news, "{}", self.told());
        for route in &front.excluded {
            assert!(self.machine.is_excluded(*route), "{}", self.told());
        }
        assert!(
            front.tracks.keys().eq(self.tracks.keys()),
            "{}",
            self.told()
        );
        for (name, track) in &front.tracks {
            let view = self.machine.view(self.tracks[name]).expect("a track");
            let ours = self.view(view);
            let theirs = view_of(track);
            assert!(
                ours == theirs,
                "{}\n{name:?}\nmoq:  {theirs}\nours: {ours}",
                self.told()
            );
            let turns = self.machine.candidates(self.tracks[name]);
            assert_eq!(turns, front.standby_candidates(name), "{}", self.told());
        }
    }

    /// How it came to a difference.
    fn told(&self) -> String {
        self.story.iter().map(|it| format!("{it:?}\n")).collect()
    }

    fn view(&self, it: ::port::View) -> String {
        let source = |it: Option<u64>| it.map(|it| self.theirs(it));
        let mut text = format!("read {} turn {} {}", it.is_read, it.turn, it.explore);
        if it.is_read {
            let lost = it.lost.or(it.closed).map(|it| self.said(it));
            let _ = write!(
                text,
                " querying {:?} spliced {:?} draining {:?} stranded {:?} lost {lost:?}",
                source(it.querying),
                source(it.spliced),
                source(it.draining),
                source(it.stranded),
            );
            let _ = write!(
                text,
                " detour {:?} demoted {:?}",
                it.detour,
                sorted(it.demoted)
            );
            let _ = write!(
                text,
                " shunned {:?} needs {:?}",
                sorted(it.shunned),
                sorted(it.needs)
            );
        }
        text
    }
}

fn sorted(mut it: Vec<u64>) -> Vec<u64> {
    it.sort_unstable();
    it
}

fn view_of(it: &Track) -> String {
    let is_read = it.wanted && it.ended.is_none();
    let mut text = format!("read {is_read} turn {} {}", it.turn, it.explore);
    if is_read {
        let (querying, spliced) = match it.state {
            TrackState::Querying { source } => (Some(source), None),
            TrackState::Spliced { source } => (None, Some(source)),
            TrackState::Idle | TrackState::Parked { .. } => (None, None),
        };
        let lost = it.lost.as_ref().or(it.closed.as_ref()).map(self::text);
        let _ = write!(
            text,
            " querying {querying:?} spliced {spliced:?} draining {:?} stranded {:?} lost {lost:?}",
            it.draining, it.stranded,
        );
        let demoted: Vec<u64> = it.demoted.iter().copied().collect();
        let _ = write!(text, " detour {:?} demoted {demoted:?}", it.detour);
        let shunned: Vec<u64> = it.shunned.iter().copied().collect();
        let _ = write!(text, " shunned {shunned:?} needs {:?}", it.needs);
    }
    text
}
