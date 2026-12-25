//! A subscriber's half of moq-lite-07, for the tests of what a publisher says: what asks for ranges, and what the answers and the
//! groups' streams said. It shares no code with what it tests.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    None,
    Time(u64),
    /// A group and a frame of it.
    At(u64, u64),
    /// How long to wait for the group at the live edge, and the max age, both in milliseconds.
    Live(Option<u64>, Option<u64>),
    Joined(u64, u64, Option<u64>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    pub priority: i8,
    pub is_ascending: bool,
    pub start: Anchor,
    pub end: Anchor,
}

impl Asked {
    /// All groups, the oldest first.
    pub const ALL: Asked = Asked {
        priority: 0,
        is_ascending: true,
        start: Anchor::None,
        end: Anchor::None,
    };

    pub fn groups(from: u64, end: u64) -> Asked {
        Asked {
            start: Anchor::At(from, 0),
            end: Anchor::At(end, 0),
            ..Asked::ALL
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Edit {
    pub remove: Vec<u64>,
    pub add: Vec<Asked>,
    /// The Range ID, the priority, the order, and the max age.
    pub retune: Vec<(u64, i8, bool, Option<u64>)>,
    pub wanted: Option<u64>,
}

/// As many bytes follow the first as it has leading ones.
fn number(out: &mut Vec<u8>, value: u64) {
    let more = (1..8).find(|it| value < 1 << (7 * it)).unwrap_or(9) - 1;
    assert!(more < 7, "no test needs {value}");
    let ones = !(0xffu8 >> more);
    let bytes = value.to_be_bytes();
    let first = 7 - more;
    out.push(bytes[first] | ones);
    out.extend(&bytes[first + 1..]);
}

/// 0 for none, and one more otherwise.
fn number_if(out: &mut Vec<u8>, value: Option<u64>) {
    number(out, value.map_or(0, |it| it + 1));
}

fn text(out: &mut Vec<u8>, it: &str) {
    number(out, it.len() as u64);
    out.extend(it.as_bytes());
}

fn policy(out: &mut Vec<u8>, priority: i8, is_ascending: bool) {
    out.push(priority as u8 ^ 0x80);
    out.push(u8::from(is_ascending));
}

fn anchor(out: &mut Vec<u8>, it: Anchor) {
    match it {
        Anchor::None => out.push(0),
        Anchor::Time(at) => {
            out.push(1);
            number(out, at);
        }
        Anchor::At(group, frame) => {
            out.push(2);
            number(out, group);
            number(out, frame);
        }
        Anchor::Live(min, max) => {
            out.push(3);
            number_if(out, min);
            number_if(out, max);
        }
        Anchor::Joined(group, frame, max) => {
            out.push(4);
            number(out, group);
            number(out, frame);
            number_if(out, max);
        }
    }
}

fn list(out: &mut Vec<u8>, ranges: &[Asked]) {
    number(out, ranges.len() as u64);
    for it in ranges {
        policy(out, it.priority, it.is_ascending);
        anchor(out, it.start);
        anchor(out, it.end);
    }
}

fn sized(out: &mut Vec<u8>, body: &[u8]) {
    number(out, body.len() as u64);
    out.extend(body);
}

/// A stream's first bytes, which ask for a track.
pub fn subscribe(id: u64, broadcast: &str, track: &str, ranges: &[Asked]) -> Vec<u8> {
    let mut body = Vec::new();
    number(&mut body, id);
    text(&mut body, broadcast);
    // Of any identity, which has a name and a flag, and from any node.
    body.extend([0, 0, 0]);
    text(&mut body, track);
    list(&mut body, ranges);
    // The track itself.
    body.push(0);
    let mut out = vec![2];
    sized(&mut out, &body);
    out
}

pub fn update(edit: &Edit) -> Vec<u8> {
    let mut body = Vec::new();
    number(&mut body, edit.remove.len() as u64);
    for id in &edit.remove {
        number(&mut body, *id);
    }
    list(&mut body, &edit.add);
    number(&mut body, edit.retune.len() as u64);
    for (id, priority, is_ascending, max) in &edit.retune {
        number(&mut body, *id);
        policy(&mut body, *priority, *is_ascending);
        number_if(&mut body, *max);
    }
    number_if(&mut body, edit.wanted);
    let mut out = Vec::new();
    sized(&mut out, &body);
    out
}

/// What has come of one stream.
struct Unread<'a>(&'a [u8]);

impl<'a> Unread<'a> {
    fn byte(&mut self) -> Option<u8> {
        let (first, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(*first)
    }

    fn number(&mut self) -> Option<u64> {
        let first = self.byte()?;
        let more = first.leading_ones() as usize;
        let mut value = if more >= 7 {
            0
        } else {
            u64::from(first & (0x7f >> more))
        };
        for it in self.take(more)? {
            value = value << 8 | u64::from(*it);
        }
        Some(value)
    }

    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }
}

/// Why groups won't come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    Drop,
    Skip,
    /// The max age that made it so, in milliseconds.
    Old(u64),
}

/// The newest group that a publisher had, its newest frame, and whether it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Unknown,
    Empty,
    Largest(u64, u64, bool),
}

impl Edge {
    pub fn group(self) -> Option<u64> {
        match self {
            Edge::Largest(group, _, _) => Some(group),
            Edge::Unknown | Edge::Empty => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// A Range ID, and the first group if there is one.
    Start(u64, Option<u64>, Edge),
    End(u64),
    /// These groups, before the second key.
    Lost(Why, u64, u64),
}

/// The whole answers that a subscription's stream has so far. It panics on what is none.
pub fn answers(bytes: &[u8]) -> Vec<Answer> {
    let mut all = Vec::new();
    let mut unread = Unread(bytes);
    while let Some(it) = answer(&mut unread) {
        all.push(it);
    }
    all
}

fn answer(unread: &mut Unread) -> Option<Answer> {
    let (kind, size) = (unread.number()?, unread.number()?);
    let mut body = Unread(unread.take(size as usize)?);
    let read = read_answer(kind, &mut body).filter(|_| body.0.is_empty());
    Some(read.unwrap_or_else(|| panic!("no answer: {kind} {:?}", body.0)))
}

fn read_answer(kind: u64, body: &mut Unread) -> Option<Answer> {
    Some(match kind {
        1 => Answer::End(body.number()?),
        2 => Answer::Lost(Why::Drop, body.number()?, body.number()?),
        3 => Answer::Lost(Why::Skip, body.number()?, body.number()?),
        4 => {
            let (id, start) = (body.number()?, body.number()?.checked_sub(1));
            let largest = match body.byte()? {
                0 => Edge::Unknown,
                1 => Edge::Empty,
                2 => Edge::Largest(body.number()?, body.number()?, body.byte()? == 1),
                _ => return None,
            };
            Answer::Start(id, start, largest)
        }
        5 => {
            let (from, end) = (body.number()?, body.number()?);
            Answer::Lost(Why::Old(body.number()?), from, end)
        }
        _ => return None,
    })
}

/// What a group's stream said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slice {
    pub subscription: u64,
    pub key: u64,
    /// The first of its frames here.
    pub first: u64,
    pub frames: Vec<Vec<u8>>,
    /// Before which key no other group is, if the group is whole.
    pub end: Option<u64>,
}

/// The whole frames that a group's stream has so far, once it says which group it is.
pub fn slice(bytes: &[u8]) -> Option<Slice> {
    let mut unread = Unread(bytes);
    assert_eq!(unread.number()?, 0, "no stream of a group: {bytes:?}");
    let size = unread.number()?;
    let mut head = Unread(unread.take(size as usize)?);
    let mut slice = Slice {
        subscription: head.number()?,
        key: head.number()?,
        first: head.number()?,
        frames: Vec::new(),
        end: None,
    };
    while let Some(size) = unread.number() {
        let Some(size) = size.checked_sub(1) else {
            slice.end = Some(slice.key + unread.number()?);
            break;
        };
        slice.frames.push(unread.take(size as usize)?.to_vec());
    }
    Some(slice)
}

/// What became of each group that a subscriber was told of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Stream,
    /// The stream of another one said that this one isn't there.
    Covered,
    Lost(Why),
}

/// By key. It panics if one is told twice, but for a stream that was cut short, which may be named as lost, and a gap that another
/// stream covers as well.
pub fn fates<'a>(
    answers: &[Answer],
    slices: impl Iterator<Item = &'a Slice>,
) -> BTreeMap<u64, Fate> {
    let mut all = BTreeMap::new();
    let slices: Vec<_> = slices.collect();
    for it in &slices {
        let before = all.insert(it.key, Fate::Stream);
        assert_eq!(before, None, "two streams for {}", it.key);
    }
    let mut named = BTreeMap::new();
    for it in answers {
        let Answer::Lost(why, from, end) = *it else {
            continue;
        };
        assert!(from < end && end - from < 1 << 20, "{it:?}");
        for key in from..end {
            assert_eq!(
                named.insert(key, why),
                None,
                "{key} is named twice: {answers:?}"
            );
            all.entry(key).or_insert(Fate::Lost(why));
        }
    }
    for it in &slices {
        for key in it.key + 1..it.end.unwrap_or(0) {
            all.entry(key).or_insert(Fate::Covered);
        }
    }
    all
}
