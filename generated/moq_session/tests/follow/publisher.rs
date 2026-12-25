//! A publisher of one track as the draft of moq-lite-07 has it, and nothing of our session's: it serves any ranges, says all
//! that a publisher may, in any order that it may, and checks what it is asked. Whoever has it picks what it does next.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// What the subscriber wants, or where an answer ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Anchor {
    None,
    Time(u64),
    Position(u64, u64),
    Live(Option<u64>, Option<u64>),
    Joined(u64, u64, Option<u64>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Range {
    pub start: Anchor,
    pub end: Anchor,
    pub priority: u8,
    pub is_ascending: bool,
}

impl Range {
    /// For how long its groups are of use. `None` if for good.
    pub fn max(&self) -> Option<u64> {
        match self.start {
            Anchor::Live(_, max) | Anchor::Joined(_, _, max) => max,
            _ => None,
        }
    }

    pub fn is_live(&self) -> bool {
        matches!(self.start, Anchor::Live(..) | Anchor::Joined(..))
    }

    /// No start from this one on is in the range.
    pub fn high(&self) -> u64 {
        match self.end {
            Anchor::Time(at) => at + 1,
            Anchor::Position(at, frame) => at + u64::from(frame > 0),
            _ => u64::MAX,
        }
    }
}

/// A range of a subscription, and where it starts once that was said.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Asked {
    pub id: u64,
    pub range: Range,
    pub from: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Sub {
    /// The subscriber's stream.
    pub stream: u64,
    pub id: u64,
    pub ranges: Vec<Asked>,
    next: u64,
    /// The starts that it was sent, or told not to wait for.
    pub settled: BTreeSet<u64>,
    is_started: bool,
    pub has_end: bool,
    /// It hears no more changes.
    pub is_final: bool,
    /// Nothing more is said on it.
    pub is_over: bool,
}

impl Sub {
    /// Whether some range that has its answer has this start.
    pub fn has(&self, key: u64) -> bool {
        let is_in = |it: &Asked| it.from.is_some_and(|from| from <= key) && key < it.range.high();
        self.ranges.iter().any(is_in)
    }

    pub fn is_owed(&self, key: u64) -> bool {
        !self.is_over && self.has(key) && !self.settled.contains(&key)
    }

    /// What an OLD could say of this start: the longest time that a live range gives it, unless another has it too.
    pub fn stale(&self, key: u64) -> Option<u64> {
        let mut longest = 0;
        for it in &self.ranges {
            if it.from.is_some_and(|from| from <= key) && key < it.range.high() {
                longest = longest.max(it.range.is_live().then(|| it.range.max()).flatten()?);
            }
        }
        Some(longest)
    }
}

/// What is on its way to the subscriber on one stream.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Lane {
    pub bytes: Vec<u8>,
    pub fin: bool,
    pub reset: Option<u32>,
    pub is_over: bool,
    /// The subscription and the group, if it is one's.
    pub group: Option<(u64, u64)>,
    /// How much of the group it has.
    sent: usize,
}

/// A group as it is: how many bytes it has, and whether it is whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Group {
    pub size: usize,
    pub is_whole: bool,
    /// No group starts before this one after it.
    pub end: u64,
}

/// What a stream said that wasn't read yet, and whether it ended, or by which code.
type Said = (VecDeque<u8>, Option<Result<(), u32>>);

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Publisher {
    pub groups: BTreeMap<u64, Group>,
    /// The starts without a group, for good.
    pub never: BTreeSet<u64>,
    /// Where the track ended.
    pub end: Option<u64>,
    pub subs: Vec<Sub>,
    /// Streams of the subscriber's by their names.
    said: BTreeMap<u64, Said>,
    kinds: BTreeMap<u64, u8>,
    /// Streams to the subscriber: its own by their names, and then those of groups.
    pub answers: BTreeMap<u64, Lane>,
    pub sent: Vec<Lane>,
    /// The Subscribe IDs so far.
    ids: BTreeSet<u64>,
    /// Its frames have times. All of a group's are at its start.
    pub is_timed: bool,
    /// How many bytes a frame has, if not one.
    pub width: usize,
    /// The subscriber's transport reads a group's stream before the subscriber stops that, so the publisher never hears of it, and
    /// whether there was such a group.
    pub is_deaf: bool,
    pub has_unheard: bool,
    /// Where it said that the track starts. A group from before that comes too late for whoever heard so.
    pub oldest: u64,
}

/// What a peer may not say.
type Wrong = String;

fn varint(value: u64) -> Vec<u8> {
    match value {
        0..0x80 => vec![value as u8],
        0x80..0x4000 => (value as u16 | 0x8000).to_be_bytes().to_vec(),
        _ => [&[0xff][..], &value.to_be_bytes()].concat(),
    }
}

/// Takes a number, whose leading ones say how many more bytes it has.
fn number(bytes: &mut VecDeque<u8>) -> Option<u64> {
    let first = *bytes.front()?;
    let more = first.leading_ones() as usize;
    if bytes.len() <= more {
        return None;
    }
    bytes.pop_front();
    let mut value = if more >= 7 {
        0
    } else {
        u64::from(first & (0x7f >> more))
    };
    for _ in 0..more {
        value = value << 8 | u64::from(bytes.pop_front()?);
    }
    Some(value)
}

fn optional(bytes: &mut VecDeque<u8>) -> Option<Option<u64>> {
    Some(number(bytes)?.checked_sub(1))
}

fn text(bytes: &mut VecDeque<u8>) -> Option<Vec<u8>> {
    let len = number(bytes)? as usize;
    (bytes.len() >= len).then(|| bytes.drain(..len).collect())
}

fn anchor(bytes: &mut VecDeque<u8>) -> Option<Anchor> {
    Some(match number(bytes)? {
        0 => Anchor::None,
        1 => Anchor::Time(number(bytes)?),
        2 => Anchor::Position(number(bytes)?, number(bytes)?),
        3 => Anchor::Live(optional(bytes)?, optional(bytes)?),
        4 => Anchor::Joined(number(bytes)?, number(bytes)?, optional(bytes)?),
        _ => return None,
    })
}

fn range(bytes: &mut VecDeque<u8>) -> Option<Range> {
    let priority = bytes.pop_front()?;
    let is_ascending = match bytes.pop_front()? {
        0 => false,
        1 => true,
        _ => return None,
    };
    let (start, end) = (anchor(bytes)?, anchor(bytes)?);
    if matches!(end, Anchor::Live(..) | Anchor::Joined(..)) {
        return None;
    }
    Some(Range {
        start,
        end,
        priority,
        is_ascending,
    })
}

/// The byte at a place of a group.
pub fn byte(key: u64, at: usize) -> u8 {
    (key * 37 + at as u64 * 5) as u8
}

impl Publisher {
    // ---- What the subscriber says

    /// The subscriber opened a stream with both directions.
    pub fn open(&mut self, stream: u64) {
        self.said.insert(stream, Default::default());
        self.answers.insert(stream, Lane::default());
    }

    pub fn write(&mut self, stream: u64, bytes: &[u8]) {
        if let Some(said) = self.said.get_mut(&stream) {
            said.0.extend(bytes);
        }
    }

    /// The subscriber ended a stream, or reset it.
    pub fn close(&mut self, stream: u64, how: Result<(), u32>) {
        if let Some(said) = self.said.get_mut(&stream) {
            assert!(said.1.is_none(), "a stream ended twice");
            said.1 = Some(how);
            if how.is_err() {
                said.0.clear();
            }
        }
    }

    /// The streams that said something which wasn't read yet.
    pub fn unread(&self) -> Vec<u64> {
        let is_unread = |(_, it): &(&u64, &Said)| !it.0.is_empty() || it.1.is_some();
        self.said
            .iter()
            .filter(is_unread)
            .map(|(stream, _)| *stream)
            .collect()
    }

    /// Whether this stream asks for the track's properties.
    #[cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]
    pub fn is_info(&self, stream: u64) -> bool {
        self.kinds.get(&stream) == Some(&6)
            || (self.said.get(&stream)).is_some_and(|it| it.0.front() == Some(&6))
    }

    /// Whether the subscriber ended this stream, which it may not have read yet.
    pub fn has_ended(&self, stream: u64) -> bool {
        self.said.get(&stream).is_none_or(|it| it.1.is_some())
    }

    /// Reads the next message of a stream, or its end.
    pub fn read(&mut self, stream: u64) -> Result<(), Wrong> {
        let Some((bytes, end)) = self.said.get_mut(&stream) else {
            return Ok(());
        };
        if bytes.is_empty() {
            let Some(end) = end.take() else { return Ok(()) };
            self.said.remove(&stream);
            return self.ended(stream, end);
        }
        let mut rest = bytes.clone();
        let kind = match self.kinds.get(&stream) {
            Some(kind) => *kind,
            None => number(&mut rest).ok_or("a stream without a type")? as u8,
        };
        let is_first = self.kinds.insert(stream, kind).is_none();
        let len = number(&mut rest).ok_or("a message without a length")? as usize;
        if rest.len() < len {
            return Err("a message in two pieces, which this test never has".into());
        }
        let mut body: VecDeque<u8> = rest.drain(..len).collect();
        *bytes = rest;
        let is_read = match (kind, is_first) {
            (2, true) => self.subscribe(stream, &mut body)?,
            (2, false) => self.update(stream, &mut body)?,
            (6, true) => {
                // TRACK_INFO: a priority, no max age, one unit a second or no times, and so on.
                let scale = self.is_timed.into();
                self.answer(stream).extend([6, 128, 0, scale, 0, 0, 0]);
                self.answers.get_mut(&stream).expect("it is open").fin = true;
                body.clear();
                Some(())
            }
            _ => None,
        };
        (is_read.is_some() && body.is_empty())
            .then_some(())
            .ok_or(format!("no message: {kind} {body:?}"))
    }

    fn subscribe(&mut self, stream: u64, body: &mut VecDeque<u8>) -> Result<Option<()>, Wrong> {
        let mut read = || {
            let id = number(body)?;
            let _path = text(body)?;
            let _identity = text(body)?;
            let (_minted, _node) = (body.pop_front()?, body.pop_front()?);
            let _track = text(body)?;
            let count = number(body)?;
            let ranges: Option<Vec<Range>> = (0..count).map(|_| range(body)).collect();
            let _meta = body.pop_front().filter(|it| *it == 0)?;
            Some((id, ranges?))
        };
        let Some((id, ranges)) = read() else {
            return Ok(None);
        };
        if ranges.is_empty() {
            return Err("no ranges".into());
        }
        if !self.ids.insert(id) {
            return Err(format!("{id} is taken"));
        }
        let mut sub = Sub {
            stream,
            id,
            ranges: Vec::new(),
            next: 0,
            settled: BTreeSet::new(),
            is_started: false,
            has_end: false,
            is_final: false,
            is_over: false,
        };
        sub.add(ranges);
        self.subs.push(sub);
        Ok(Some(()))
    }

    fn update(&mut self, stream: u64, body: &mut VecDeque<u8>) -> Result<Option<()>, Wrong> {
        let sub = self
            .subs
            .iter_mut()
            .find(|it| it.stream == stream)
            .expect("it subscribed");
        let mut read = || {
            let removed: Option<Vec<u64>> = (0..number(body)?).map(|_| number(body)).collect();
            let added: Option<Vec<Range>> = (0..number(body)?).map(|_| range(body)).collect();
            let retune = |body: &mut VecDeque<u8>| {
                Some((
                    number(body)?,
                    body.pop_front()?,
                    body.pop_front()? == 1,
                    optional(body)?,
                ))
            };
            let retuned: Option<Vec<_>> = (0..number(body)?).map(|_| retune(body)).collect();
            optional(body)?;
            Some((removed?, added?, retuned?))
        };
        let Some((removed, added, retuned)) = read() else {
            return Ok(None);
        };
        for id in removed {
            let at = sub.ranges.iter().position(|it| it.id == id);
            sub.ranges
                .remove(at.ok_or(format!("no range {id} to remove"))?);
        }
        for (id, priority, is_ascending, max) in retuned {
            let it = sub
                .ranges
                .iter_mut()
                .find(|it| it.id == id)
                .ok_or(format!("no range {id} to retune"))?;
            (it.range.priority, it.range.is_ascending) = (priority, is_ascending);
            match &mut it.range.start {
                Anchor::Live(_, it) | Anchor::Joined(_, _, it) => *it = max,
                _ if max.is_some() => return Err("a history range has no age".into()),
                _ => {}
            }
        }
        for it in &added {
            // What it knows by now can't come again on this subscription.
            if let Anchor::Position(at, 0) | Anchor::Joined(at, 0, _) = it.start
                && it.high() <= at
            {
                return Err("an empty range".into());
            }
        }
        sub.add(added);
        if sub.ranges.is_empty() {
            return Err("no ranges are left".into());
        }
        Ok(Some(()))
    }

    fn ended(&mut self, stream: u64, how: Result<(), u32>) -> Result<(), Wrong> {
        let Some(at) = self.subs.iter().position(|it| it.stream == stream) else {
            return Ok(());
        };
        match how {
            Ok(()) => self.subs[at].is_final = true,
            Err(_) => {
                self.subs[at].is_over = true;
                let id = self.subs[at].id;
                for lane in self
                    .sent
                    .iter_mut()
                    .filter(|it| it.group.is_some_and(|it| it.0 == id))
                {
                    if !lane.is_over && !lane.fin && lane.reset.is_none() {
                        lane.bytes.clear();
                        lane.reset = Some(1);
                    }
                }
                let answer = self.answers.get_mut(&stream).expect("it is open");
                if !answer.is_over && !answer.fin && answer.reset.is_none() {
                    answer.bytes.clear();
                    answer.reset = Some(1);
                }
            }
        }
        Ok(())
    }

    // ---- What the publisher says

    fn answer(&mut self, stream: u64) -> &mut Vec<u8> {
        &mut self.answers.get_mut(&stream).expect("it is open").bytes
    }

    fn tell(&mut self, at: usize, kind: u8, fields: &[&[u8]]) {
        let body = fields.concat();
        let message = [&varint(kind.into())[..], &varint(body.len() as u64), &body].concat();
        let stream = self.subs[at].stream;
        let lane = self.answers.get_mut(&stream).expect("it is open");
        if !lane.is_over && lane.reset.is_none() {
            lane.bytes.extend(message);
        }
    }

    /// Where a range starts, if that can be told. `live` is where one does that says how far behind the newest group.
    pub fn place(&self, range: &Range, live: u64) -> Option<Option<u64>> {
        let newest = self.groups.keys().next_back().copied();
        let after = |at: u64| self.groups.range(at..).next().map(|it| *it.0);
        let from = match range.start {
            Anchor::None | Anchor::Live(None, _) => after(0).or(self.end.is_none().then_some(0)),
            Anchor::Live(Some(0), _) => newest,
            Anchor::Live(..) => after(live).or(newest),
            // One may still come before those that are here.
            Anchor::Position(at, _) | Anchor::Joined(at, _, _) => {
                after(at).map(|it| self.unsettled(at, it))
            }
            Anchor::Time(at) => match self.groups.range(..=at).next_back() {
                Some((key, group)) if !group.is_whole || at < group.end => Some(*key),
                Some((_, group)) => after(at).map(|it| self.unsettled(group.end, it)),
                None => after(at).map(|it| self.unsettled(0, it)),
            },
        };
        match from {
            Some(from) if from < range.high() => Some(Some(from)),
            // It has none, and never will.
            _ => {
                let high = range.high().min(self.end.unwrap_or(u64::MAX));
                (high < 1000 && (0..high).all(|it| self.is_settled(it))).then_some(None)
            }
        }
    }

    /// The first start before `to` that may still get a group, or that.
    fn unsettled(&self, from: u64, to: u64) -> u64 {
        (from..to).find(|it| !self.is_settled(*it)).unwrap_or(to)
    }

    /// Whether it is known if a group starts here.
    pub fn is_settled(&self, key: u64) -> bool {
        self.groups.contains_key(&key)
            || self.never.contains(&key)
            || self
                .groups
                .range(..key)
                .next_back()
                .is_some_and(|it| it.1.is_whole && key < it.1.end)
    }

    /// Answers a range.
    pub fn start(&mut self, at: usize, range: usize, from: Option<u64>) {
        let largest = match self.groups.iter().next_back() {
            None => vec![1],
            Some((key, group)) => [
                &[2][..],
                &varint(*key),
                &varint(group.size.saturating_sub(1) as u64),
                &[group.is_whole.into()],
            ]
            .concat(),
        };
        let sub = &mut self.subs[at];
        let it = &mut sub.ranges[range];
        assert!(it.from.is_none(), "it has its answer");
        it.from = Some(from.unwrap_or(it.range.high()));
        if let (Anchor::None | Anchor::Live(None, _), Some(from)) = (it.range.start, from) {
            self.oldest = self.oldest.max(from);
        }
        let id = it.id;
        sub.is_started = true;
        self.tell(
            at,
            4,
            &[&varint(id), &varint(from.map_or(0, |it| it + 1)), &largest],
        );
    }

    /// Names groups that don't come: 2 for DROP, 3 for SKIP, and 5 for OLD.
    pub fn lose(&mut self, at: usize, kind: u8, from: u64, to: u64, max: u64) {
        assert!(self.subs[at].is_started);
        self.subs[at].settled.extend(from..to);
        let age = varint(max);
        let age = if kind == 5 { &age[..] } else { &[] };
        self.tell(at, kind, &[&varint(from), &varint(to), age]);
    }

    pub fn say_end(&mut self, at: usize) {
        let end = self.end.expect("the track ended");
        self.subs[at].has_end = true;
        self.tell(at, 1, &[&varint(end)]);
    }

    /// Opens a group's stream with what is there of it.
    pub fn send(&mut self, at: usize, key: u64) -> usize {
        let sub = &mut self.subs[at];
        assert!(sub.is_owed(key));
        sub.settled.insert(key);
        let head = [varint(sub.id), varint(key), vec![0]].concat();
        let lane = Lane {
            bytes: [&[0, head.len() as u8][..], &head].concat(),
            group: Some((sub.id, key)),
            ..Lane::default()
        };
        self.sent.push(lane);
        self.grow(self.sent.len() - 1);
        self.sent.len() - 1
    }

    /// Sends what is new of a group, a frame for each byte, and its end.
    pub fn grow(&mut self, at: usize) {
        let lane = &mut self.sent[at];
        let (id, key) = lane.group.expect("it is a group's");
        if lane.is_over || lane.fin || lane.reset.is_some() {
            return;
        }
        let group = self.groups[&key];
        for index in lane.sent..group.size {
            let width = self.width.max(1);
            lane.bytes.push(width as u8 + 1);
            // The first one is where the group starts, and says nothing of it.
            if self.is_timed && index > 0 {
                lane.bytes.push(0);
            }
            lane.bytes
                .extend((index * width..(index + 1) * width).map(|at| byte(key, at)));
        }
        lane.sent = group.size;
        if group.is_whole {
            lane.bytes.push(0);
            lane.bytes.extend(varint(group.end - key));
            lane.fin = true;
            let sub = self
                .subs
                .iter_mut()
                .find(|it| it.id == id)
                .expect("it is one's");
            sub.settled.extend(key..group.end);
        }
    }

    /// Resets a group's stream, whose head may be lost by that. So it names the group too, if that `is_named`.
    pub fn cut(&mut self, at: usize, code: u32, is_named: bool) {
        let lane = &mut self.sent[at];
        let (id, key) = lane.group.expect("it is a group's");
        lane.reset = Some(code);
        lane.fin = false;
        lane.bytes.clear();
        if is_named {
            let at = self
                .subs
                .iter()
                .position(|it| it.id == id)
                .expect("it is one's");
            // Its last bytes may have been the ones that said how far it goes.
            let kind = if code == 0x3a { 3 } else { 2 };
            self.lose(at, kind, key, key + 1, 0);
            let end = self
                .groups
                .get(&key)
                .map_or(key + 1, |it| if it.is_whole { it.end } else { key + 1 });
            if key + 1 < end {
                self.lose(at, 3, key + 1, end, 0);
            }
        }
    }

    /// The subscriber reads no more of a group. If the end of that went already, the reset may cut it, so what it said of the
    /// starts within the group is said again.
    pub fn stopped(&mut self, at: usize) {
        let lane = &self.sent[at];
        let (id, key) = lane.group.expect("it is a group's");
        if !lane.fin || lane.is_over {
            return;
        }
        let end = self.groups.get(&key).map_or(key + 1, |it| it.end);
        if self.is_deaf {
            self.has_unheard |= key + 1 < end;
            return;
        }
        let sub = self.subs.iter().position(|it| it.id == id);
        let sub = sub.expect("it is one's");
        if key + 1 < end && !self.subs[sub].is_over {
            self.lose(sub, 3, key + 1, end, 0);
        }
    }

    /// Whether it owes nothing more on a subscription that hears no more changes.
    pub fn is_through(&self, at: usize) -> bool {
        let sub = &self.subs[at];
        let end = self.end.unwrap_or(1000);
        let is_open = |it: &Lane| {
            it.group.is_some_and(|it| it.0 == sub.id)
                && !it.fin
                && it.reset.is_none()
                && !it.is_over
        };
        sub.is_final
            && sub
                .ranges
                .iter()
                .all(|it| it.from.is_some() && (it.range.high() < 1000 || sub.has_end))
            && (0..end).all(|it| !sub.is_owed(it))
            && !self.sent.iter().any(is_open)
    }

    pub fn finish(&mut self, at: usize) {
        self.subs[at].is_over = true;
        let stream = self.subs[at].stream;
        self.answers.get_mut(&stream).expect("it is open").fin = true;
    }

    /// Refuses a subscription, or ends it early.
    pub fn refuse(&mut self, at: usize, code: u32) {
        self.subs[at].is_over = true;
        let stream = self.subs[at].stream;
        let lane = self.answers.get_mut(&stream).expect("it is open");
        lane.bytes.clear();
        lane.reset = Some(code);
    }
}

impl Sub {
    fn add(&mut self, ranges: Vec<Range>) {
        for range in ranges {
            self.ranges.push(Asked {
                id: self.next,
                range,
                from: None,
            });
            self.next += 1;
        }
    }
}
