//! Runs scripts on moq-net's own front, and makes them up. `patch.sh` adds this to moq-net's module `front`, as `Front` is private to it.
//! What a script means is in `rattle/moq_origin/src/scripts.rt`, and this does the same with the real `Front`.

use super::lockstep::{Before, IS_ON};
use super::*;

const QUARTER: u64 = 250_000_000;

/// The caller of a front, by a script's numbers.
pub struct Runner {
    front: Front,
    text: String,
    now: Instant,
    /// The number of the next source, as the port counts them.
    next_source: u64,
    tracks: Vec<track::Key>,
    /// The front's news and excluded routes, as last written.
    seen: (u64, u64),
}

pub fn error(number: u8) -> Error {
    match number % 3 {
        0 => Error::Transport(number.to_string()),
        1 => Error::Stream(crate::StreamError::Unroutable),
        _ => Error::Remote(number.into()),
    }
}

fn info(number: u8) -> track::Info {
    track::Info {
        priority: i8::try_from(number).expect("a small one"),
        ..track::Info::default()
    }
}

struct Bytes<'a>(std::slice::Iter<'a, u8>);

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        self.0.next().copied().unwrap_or(0)
    }

    fn bit(&mut self) -> bool {
        self.byte() % 2 == 1
    }

    fn candidate(&mut self) -> Candidate {
        let route = self.byte().into();
        let is = self.byte();
        Candidate {
            route,
            local: is & 1 != 0,
            carried: is & 2 != 0,
            claim: is & 4 != 0,
            draining: is & 8 != 0,
        }
    }
}

impl Runner {
    /// `options` are the first four bytes. moq has no limits, so a script for it has none.
    fn new(options: [u8; 4]) -> Self {
        assert_eq!(options[2..], [0, 0], "limits");
        let linger = Duration::from_nanos(u64::from(options[1]) * QUARTER);
        Self {
            front: Front::new(linger).with_standby(options[0] % 2 == 1),
            text: "reselect \n".into(),
            now: Instant::ZERO,
            next_source: 0,
            tracks: Vec::new(),
            seen: (0, 0),
        }
    }

    fn step(&mut self, bytes: &mut Bytes<'_>) {
        if let Some((event, answered)) = self.event(bytes) {
            self.tell(event, answered);
        }
        self.text.push('\n');
        if self.front.ended {
            self.text.push_str("over ");
            return;
        }
        let excluded = (0..16)
            .filter(|it| self.front.excluded.contains(it))
            .map(|it| 1 << it)
            .sum();
        let sees = (self.front.news, excluded);
        if sees != self.seen {
            self.text
                .push_str(&format!("news {} excluded {} ", sees.0, sees.1));
            self.seen = sees;
        }
    }

    fn track(&self, index: u8) -> Option<track::Key> {
        self.tracks.get(usize::from(index)).cloned()
    }

    /// A source for this route, with the number that the port gives it.
    fn source(&mut self) -> u64 {
        let source = self.next_source;
        self.next_source += 1;
        source
    }

    /// The next event of the script, and the route that it answers.
    fn event(&mut self, bytes: &mut Bytes<'_>) -> Option<(Event, Option<u64>)> {
        let is_over = self.front.ended;
        let event = match bytes.byte() % 16 {
            0 => {
                let best = bytes.candidate();
                let is = bytes.byte();
                let gone: Vec<u64> = (0..bytes.byte() % 8).map(|_| bytes.byte().into()).collect();
                if !is_over {
                    self.front.retain_routes(|route| !gone.contains(&route));
                }
                Event::Selected {
                    best: (best.route != 0).then_some(best),
                    serving_closing: is & 1 != 0,
                    superseded: is & 2 != 0,
                }
            }
            1 => Event::Alternates {
                routes: (0..bytes.byte() % 8).map(|_| bytes.candidate()).collect(),
            },
            2 => {
                let route = bytes.byte().into();
                if is_over || self.front.asking() != Some(route) {
                    return None;
                }
                let source = self.source();
                return Some((
                    Event::Resolved {
                        route,
                        result: Ok(source),
                    },
                    Some(route),
                ));
            }
            3 => {
                let route = bytes.byte().into();
                let refusal = Refusal {
                    err: error(bytes.byte()),
                    standing: bytes.bit(),
                };
                return Some((
                    Event::Resolved {
                        route,
                        result: Err(refusal),
                    },
                    Some(route),
                ));
            }
            4 => {
                let route = bytes.byte().into();
                if is_over || !self.front.asking_alternate(route) {
                    return None;
                }
                Event::AlternateResolved {
                    route,
                    result: Ok(self.source()),
                }
            }
            5 => Event::AlternateResolved {
                route: bytes.byte().into(),
                result: Err(Error::Closed),
            },
            6 => Event::SourceClosed {
                source: bytes.byte().into(),
            },
            7 => {
                let meta = bytes.bit();
                let old = bytes.byte().checked_sub(1);
                if is_over {
                    return None;
                }
                // moq goes by the name, so this has another track by the old one's number.
                let old = old
                    .and_then(|it| self.track(it))
                    .filter(|it| self.front.tracks.contains_key(it));
                let track = match old {
                    Some(old) => {
                        if old.meta != meta || self.is_read(&old) {
                            panic!("moq never replaces such a track");
                        }
                        let index = self
                            .tracks
                            .iter()
                            .position(|it| *it == old)
                            .expect("a track");
                        self.tracks[index] = track::Key {
                            name: format!("replaced {index}").into(),
                            meta,
                        };
                        old
                    }
                    None => track::Key {
                        name: format!("{:03}", self.tracks.len()).into(),
                        meta,
                    },
                };
                self.tracks.push(track.clone());
                Event::TrackAssigned {
                    track,
                    now: self.now,
                }
            }
            8 => {
                let (track, source) = (bytes.byte(), bytes.byte().into());
                let closing = bytes.bit();
                let said = bytes.byte();
                let result = if said < 4 {
                    Ok(info(said))
                } else {
                    Err(error(said).into())
                };
                Event::TrackInfo {
                    track: self.track(track)?,
                    source,
                    closing,
                    result,
                }
            }
            9 => {
                let (track, source) = (bytes.byte(), bytes.byte().into());
                let is = bytes.byte();
                let said = bytes.byte();
                let result = if said < 4 { Ok(()) } else { Err(error(said)) };
                Event::TrackEnded {
                    track: self.track(track)?,
                    source,
                    closing: is & 1 != 0,
                    result,
                    delivered: is & 2 != 0,
                }
            }
            10 => Event::Wanted {
                track: self.track(bytes.byte())?,
            },
            11 => Event::Unwanted {
                track: self.track(bytes.byte())?,
                now: self.now,
            },
            12 => {
                let track = self.track(bytes.byte())?;
                // moq's driver never says so of a track that somebody reads, and the port ignores it.
                if self.is_read(&track) {
                    return None;
                }
                Event::Forgotten { track }
            }
            13 => {
                let track = self.track(bytes.byte());
                let what = bytes.byte() % 3;
                let track = track?;
                match what {
                    0 => Event::Lagged { track },
                    1 => Event::Quiet { track },
                    _ => Event::Sweep { track },
                }
            }
            14 => {
                self.now = self
                    .now
                    .saturating_add(Duration::from_nanos(u64::from(bytes.byte()) * QUARTER));
                if self.front.armed.is_none_or(|at| at > self.now) {
                    return None;
                }
                Event::Deadline { now: self.now }
            }
            _ => match bytes.byte() % 4 {
                0 => Event::Held,
                3 => Event::Retired,
                _ => Event::Unheld,
            },
        };
        Some((event, None))
    }

    fn is_read(&self, track: &track::Key) -> bool {
        (self.front.tracks.get(track)).is_some_and(|it| it.wanted && it.ended.is_none())
    }

    fn tell(&mut self, event: Event, answered: Option<u64>) {
        let before = Before::of(&self.front);
        let actions = self.front.step(event);
        let answered = answered.filter(|_| !before.is_ended);
        self.write(super::lockstep::did(
            &self.front,
            &before,
            answered,
            &actions,
        ));
    }

    /// The same text as `scripts.rt` writes, which has what concerns no track first, then the tracks, and their standbys last.
    fn write(&mut self, lines: Vec<(String, String)>) {
        let mut sorted: Vec<(u64, u64, String)> = Vec::new();
        for (group, line) in lines {
            let (what, of) = group.split_once(' ').unwrap_or((&group, ""));
            let number = |it: &str| it.parse::<u64>().expect("a number");
            let place = match what {
                "end" => (0, 0, format!("end {}", said(&line))),
                "reject" => (0, 1, "reject ".into()),
                "reselect" => (0, 2, "reselect ".into()),
                "request" => (0, 3, format!("request {line} ")),
                "resolve" => (0, 4, "resolve ".into()),
                "arm" if line == "None" => (0, 5, "disarm ".into()),
                "arm" => (0, 5, format!("arm {} ", &line[5..line.len() - 1])),
                "retire" => (0, 6, "retire ".into()),
                "detach" => (
                    1,
                    number(of),
                    format!("{} {of} ", if line == "true" { "drain" } else { "detach" }),
                ),
                "abandon" => (2, number(of), format!("abandon {of} ")),
                "abandon-alternate" => (3, number(of), format!("abandon-alternate {of} ")),
                "alternate" => (4, number(of), format!("alternate {of} ")),
                "track" | "standby" => {
                    let found = self.tracks.iter().position(|it| format!("{it:?}") == of);
                    let index = found.expect("a track") as u64;
                    (
                        if what == "track" { 5 } else { 6 },
                        index,
                        told(index, &line),
                    )
                }
                _ => panic!("{what}"),
            };
            sorted.push(place);
        }
        sorted.sort_by_key(|it| (it.0, it.1));
        self.text.extend(sorted.into_iter().map(|it| it.2));
    }

    /// The end of a script, at which the port gives back what it has.
    fn close(mut self) -> String {
        if !self.front.ended {
            self.tell(Event::Closed, None);
        }
        self.text.push('\n');
        self.text
    }
}

pub fn said(debug: &str) -> String {
    let inner = |name: &str| {
        debug
            .strip_prefix(name)?
            .strip_suffix(')')
            .map(|it| it.trim_matches('"').to_string())
    };
    if let Some(number) = inner("Transport(").or(inner("Remote(")) {
        return format!("said {number} ");
    }
    match debug {
        "Stream(Unroutable)" => "unroutable ".into(),
        "Stream(NotSupported)" => "differs ".into(),
        "Stream(Cancel)" => "retired ".into(),
        "Closed" => "closed ".into(),
        _ => panic!("no script gives {debug}"),
    }
}

/// What concerns a track, from the words of `lockstep.rs`.
fn told(index: u64, line: &str) -> String {
    let (what, of) = line.split_once(' ').unwrap_or((line, ""));
    match what {
        "abort" => format!("abort {index} {}", said(of)),
        "release" if of == "None" => format!("release {index} nothing "),
        "release" => {
            let text = of
                .strip_prefix("Some(")
                .and_then(|it| it.strip_suffix(')'))
                .expect("some");
            let text = text.trim_matches('"').replace("\\\"", "\"");
            format!("release {index} {}", said(&text))
        }
        "watch" => {
            let words: Vec<_> = of.split(' ').collect();
            let [route, source, patience] = words[..] else {
                panic!("{of}")
            };
            let from = match source.strip_prefix("Some(") {
                Some(source) => format!("from {}", source.trim_end_matches(')')),
                None => "waiting".into(),
            };
            format!("watch {index} {route} {from} patience {patience} ")
        }
        _ if of.is_empty() => format!("{what} {index} "),
        _ => format!("{what} {index} {of} "),
    }
}

/// Whether the port runs beside moq's fronts on this thread.
pub fn set_beside(is_beside: bool) {
    IS_ON.set(is_beside);
}

/// What moq-net's front does on a script, with the port beside it unless this is to be recorded.
pub fn real(script: &[u8], is_beside: bool) -> String {
    IS_ON.set(is_beside);
    let mut bytes = Bytes(script.iter());
    let options = [(); 4].map(|()| bytes.byte());
    let mut runner = Runner::new(options);
    while bytes.0.len() > 0 {
        runner.step(&mut bytes);
    }
    runner.close()
}

/// A route of the table that a script reads.
#[derive(Clone, Copy)]
struct Route {
    number: u8,
    is: u8,
}

/// Makes up a script from what moq's front asks for, mostly as its driver would answer. `below` gives a random number.
pub fn script(below: &mut dyn FnMut(u64) -> u64) -> Vec<u8> {
    IS_ON.set(false);
    let options = [below(4).min(1) as u8, below(12) as u8, 0, 0];
    let mut script = options.to_vec();
    let mut runner = Runner::new(options);
    let mut table: Vec<Route> = (1..=1 + below(3) as u8)
        .map(|number| Route {
            number,
            is: [2, 6, 4][below(3) as usize],
        })
        .collect();
    let mut next_route = table.len() as u8 + 1;
    let mut is_due = true;
    // What was asked and spliced, by track and source, also once that no longer counts.
    let mut asked: Vec<(u8, u8)> = Vec::new();
    let mut copies: Vec<(u8, u8)> = Vec::new();
    let mut forgets: Vec<u8> = Vec::new();
    let noise = [0, 1, 4][below(3) as usize];
    for _ in 0..10 + below(90) {
        let read = runner.text.len();
        let mut step = Vec::new();
        let any = |below: &mut dyn FnMut(u64) -> u64| below(256) as u8;
        let failure = |below: &mut dyn FnMut(u64) -> u64| 4 + below(6) as u8;
        let pick = |below: &mut dyn FnMut(u64) -> u64, count: usize| below(count as u64) as usize;
        if below(100) < noise {
            // Anything at all but another track, with numbers that may mean something.
            let (what, bytes) = [
                (0, 4),
                (1, 3),
                (2, 1),
                (3, 3),
                (4, 1),
                (5, 1),
                (6, 1),
                (8, 4),
                (9, 4),
                (10, 1),
                (11, 1),
                (12, 1),
                (13, 2),
                (14, 1),
            ][pick(below, 14)];
            step.push(what);
            step.extend((0..bytes).map(|_| below(6) as u8));
            match what {
                0 => step[4] = 0,
                1 => step[1] = 1,
                _ => {}
            }
        } else if is_due
            && below(8) > 0
            && (table
                .iter()
                .any(|it| !runner.front.excluded.contains(&it.number.into()))
                || below(6) == 0)
        {
            let front = &runner.front;
            let gone: Vec<u8> = (front.excluded.iter())
                .filter(|it| !table.iter().any(|route| u64::from(route.number) == **it))
                .map(|it| *it as u8)
                .take(7)
                .collect();
            let open: Vec<_> = (table.iter())
                .filter(|it| !front.excluded.contains(&it.number.into()))
                .collect();
            let is = u8::from(below(12) == 0) + 2 * u8::from(below(6) == 0);
            step.extend([
                0,
                open.first().map_or(0, |it| it.number),
                open.first().map_or(0, |it| it.is),
                is,
            ]);
            step.push(gone.len() as u8);
            step.extend(gone);
            if options[0] == 1 && open.len() > 1 {
                step.push(1);
                let others = &open[1..open.len().min(8)];
                step.push(others.len() as u8);
                step.extend(others.iter().flat_map(|it| [it.number, it.is]));
            }
            is_due = false;
        } else {
            match below(24) {
                0 | 1 if next_route < 250 => {
                    // Mostly the kinds that move: carried, or a claim.
                    let is = [2, 2, 6, 6, 4, 0, 3, 1][pick(below, 8)];
                    let at = pick(below, table.len() + 1);
                    table.insert(
                        at,
                        Route {
                            number: next_route,
                            is,
                        },
                    );
                    table.truncate(7);
                    next_route += 1;
                    is_due = true;
                    continue;
                }
                2 if !table.is_empty() => {
                    let at = pick(below, table.len());
                    match below(4) {
                        0 => table[at].is |= 8,
                        1 => table.rotate_left(1),
                        _ => _ = table.remove(at),
                    }
                    is_due = true;
                    continue;
                }
                3..=6 => {
                    if let Some(route) = runner.front.asking() {
                        let route = route as u8;
                        match below(6) {
                            0 => step.extend([3, route, failure(below), 0]),
                            1 if below(4) == 0 => step.extend([3, route, failure(below), 1]),
                            _ => step.extend([2, route]),
                        }
                    }
                }
                7 | 8 => {
                    let asking = |it: (&u64, &Alternate)| {
                        (*it.1 == Alternate::Asking).then_some(*it.0 as u8)
                    };
                    let routes: Vec<u8> = runner
                        .front
                        .held_alternates
                        .iter()
                        .filter_map(asking)
                        .collect();
                    if !routes.is_empty() {
                        let route = routes[pick(below, routes.len())];
                        step.extend([if below(6) == 0 { 5 } else { 4 }, route]);
                    }
                }
                9 => {
                    let front = &runner.front;
                    let sources: Vec<u64> = front
                        .serving()
                        .into_iter()
                        .chain(front.alternate_sources())
                        .collect();
                    if !sources.is_empty() {
                        step.extend([6, sources[pick(below, sources.len())] as u8]);
                        is_due = true;
                    }
                }
                10 | 11 if runner.tracks.len() < 6 => {
                    // The first one that nobody reads, sometimes.
                    let old = runner
                        .tracks
                        .iter()
                        .position(|it| runner.front.tracks.contains_key(it) && !runner.is_read(it));
                    match old.filter(|_| below(4) == 0) {
                        Some(old) => {
                            step.extend([7, runner.tracks[old].meta.into(), old as u8 + 1])
                        }
                        None => step.extend([7, u8::from(below(6) == 0), 0]),
                    }
                }
                12..=15 if !asked.is_empty() => {
                    let (track, source) = asked.swap_remove(pick(below, asked.len()));
                    let said = match below(8) {
                        0 | 1 => failure(below),
                        2 => below(4) as u8,
                        _ => 1,
                    };
                    step.extend([8, track, source, u8::from(below(8) == 0), said]);
                }
                16 | 17 if !copies.is_empty() => {
                    let (track, source) = copies.swap_remove(pick(below, copies.len()));
                    let said = if below(6) == 0 { 0 } else { failure(below) };
                    step.extend([9, track, source, below(8).saturating_sub(4) as u8, said]);
                }
                18 | 19 if !runner.tracks.is_empty() => {
                    step.extend([10, pick(below, runner.tracks.len()) as u8]);
                }
                20 if !runner.tracks.is_empty() => {
                    step.extend([11, pick(below, runner.tracks.len()) as u8]);
                }
                21 | 22 if !runner.tracks.is_empty() => {
                    step.extend([
                        13,
                        pick(below, runner.tracks.len()) as u8,
                        below(5).saturating_sub(2) as u8,
                    ]);
                }
                23 => match below(6) {
                    0 => step.extend([15, any(below) % 3]),
                    1 if !forgets.is_empty() => step.extend([12, forgets.remove(0)]),
                    _ => step.extend([14, below(8) as u8]),
                },
                _ => {}
            }
        }
        if step.is_empty() {
            continue;
        }
        script.extend(&step);
        let mut bytes = Bytes(step.iter());
        while bytes.0.len() > 0 {
            runner.step(&mut bytes);
        }
        let words: Vec<_> = runner.text[read..].split_whitespace().collect();
        for (at, word) in words.iter().enumerate() {
            let number = |by: usize| words[at + by].parse::<u8>().expect("a small number");
            match *word {
                "reselect" => is_due = true,
                "query" | "reroute" => asked.push((number(1), number(2))),
                "splice" => copies.push((number(1), number(2))),
                "forget" => forgets.push(number(1)),
                _ => {}
            }
        }
        if runner.front.ended && below(3) == 0 {
            break;
        }
    }
    script
}
