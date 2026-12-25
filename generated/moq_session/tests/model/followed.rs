//! Scenes with both of our sides, in which the subscriber follows the track for readers that come, change and leave at any time.
//! What it asks for and what the publisher serves are both the translated code, so each has to understand the other.

use super::*;
use moq_session::{Since, Wish};

/// Which groups a reader wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wants {
    All,
    First,
    /// The newest group and all later ones.
    Newest,
}

impl Wants {
    fn wish(self) -> Wish {
        Wish {
            start: match self {
                Wants::All | Wants::First => Since::Oldest,
                Wants::Newest => Since::Live {
                    min: Some(0),
                    max: None,
                },
            },
            end: (self == Wants::First).then_some(0),
            priority: 0,
            is_ascending: false,
        }
    }
}

/// A reader of a followed track, and what it got.
pub struct Reading {
    reader: Reader,
    wants: Option<Wants>,
    /// The groups that it got since it wants this, and where it was then. If it `was_inside` that group, the rest may not come any
    /// more, as nobody wanted it.
    since: Vec<u64>,
    from: u64,
    was_inside: bool,
    /// Where it goes on, and what it has of the group that it is in.
    next: u64,
    is_inside: bool,
    bytes: Vec<u8>,
    is_over: bool,
}

pub fn come(end: &mut Endpoint, track: Track, wants: Wants) -> Reading {
    let reader = end.open_reader(track, Some(0)).expect("room");
    end.ask(reader, Some(wants.wish()));
    Reading {
        reader,
        wants: Some(wants),
        since: Vec::new(),
        from: 0,
        was_inside: false,
        next: 0,
        is_inside: false,
        bytes: Vec::new(),
        is_over: false,
    }
}

impl Reading {
    pub fn change(&mut self, end: &mut Endpoint, wants: Option<Wants>) {
        end.ask(self.reader, wants.map(Wants::wish));
        self.wants = wants;
        self.since.clear();
        self.from = self.next;
        self.was_inside = self.is_inside;
        self.is_over = false;
    }

    pub fn leave(self, end: &mut Endpoint) {
        end.close_reader(self.reader);
    }

    /// Reads all that is there. Gives what was wrong with it. A reader that wants nothing doesn't read, as it would go on past the
    /// groups that nobody wants.
    pub fn read(&mut self, end: &mut Endpoint, size: u64) -> Result<(), &'static str> {
        while self.wants.is_some() {
            match end.poll(self.reader, 0) {
                Step::Wait => return Ok(()),
                Step::End => {
                    self.is_over = true;
                    return Ok(());
                }
                Step::Group(key) => {
                    if key < self.next {
                        return Err("a reader got a group again");
                    }
                    self.next = key;
                    self.is_inside = true;
                    self.bytes.clear();
                }
                Step::Chunk { .. } => {
                    let chunk = end.chunk(self.reader).expect("it is there");
                    self.bytes.extend(chunk);
                }
                Step::Finished(key) => {
                    if self.bytes != frame(key, size) {
                        return Err("a group has other bytes");
                    }
                    self.next = key + 1;
                    self.is_inside = false;
                    self.since.push(key);
                }
                Step::Cut(key) if self.was_inside && key == self.from => {
                    self.next = key + 1;
                    self.is_inside = false;
                }
                Step::Cut(_) => return Err("a whole group ended as if it was cut"),
                Step::Lost => {}
            }
        }
        Ok(())
    }

    /// Whether it knows that no more comes.
    fn is_through(&self) -> bool {
        self.wants.is_none() || self.is_over
    }

    /// Once the track is over, with so many groups: whether it has all that it wants from where it was on.
    fn has_all(&self, groups: u64) -> bool {
        let first = self.since.first().copied();
        let is_left = self.was_inside && first != Some(self.from);
        let from = self.from + u64::from(is_left);
        let owed = match self.wants {
            None => return true,
            Some(Wants::All) => from..groups,
            Some(Wants::First) => from..groups.min(1),
            // Which one was the newest is up to the publisher, but there is one. Until it says so, the reader has those that are here,
            // and goes on at the newest then.
            Some(Wants::Newest) => {
                let jumps = self.since.windows(2).filter(|it| it[1] != it[0] + 1);
                return jumps.count() <= 1 && self.since.last().copied() == groups.checked_sub(1);
            }
        };
        self.since.iter().copied().eq(owed)
    }
}

impl World {
    /// The track ended, all was said, and every reader knows that no more comes.
    pub fn is_followed(&self) -> bool {
        self.is_ended
            && self.said[SUBSCRIBER] == self.scene.says[SUBSCRIBER].len()
            && (self.end(SUBSCRIBER).readers.iter().flatten()).all(Reading::is_through)
    }

    /// Nothing happens any more, so each reader has what it wants, and no stream is left once nobody follows the track.
    pub fn rests_followed(&self) -> Result<(), &'static str> {
        if !self.is_followed() {
            return Err(WAITS);
        }
        let end = self.end(SUBSCRIBER);
        end.broken.map_or(Ok(()), Err)?;
        if !(end.readers.iter().flatten()).all(|it| it.has_all(self.groups)) {
            return Err(LACKS);
        }
        let mut world = self.clone();
        world.act(SUBSCRIBER, Input::Unfollow);
        loop {
            let mut acts = Vec::new();
            world.events(&mut acts);
            let Some(act) = acts.first() else { break };
            world.step(*act, &mut Vec::new()).map_err(|_| STAYS)?;
        }
        world.is_at_rest().then_some(()).ok_or(STAYS)
    }
}

const WAITS: &str = "a reader waits for a track that ended";
const LACKS: &str = "a reader lacks a group";
const STAYS: &str = "a stream stays once nobody follows the track";

/// One reader of all.
const FOLLOWED: Scene = Scene {
    is_followed: true,
    says: [&[], &[Say::Come(Wants::All)]],
    ..SCENE
};

/// All groups are there from the start, and the track is over.
const STILL: Scene = Scene {
    before: 2,
    later: 0,
    is_over: true,
    ..FOLLOWED
};

fn says(says: &'static [Say], scene: Scene) -> Scene {
    Scene {
        says: [&[], says],
        ..scene
    }
}

fn all_get_theirs(scene: Scene) {
    holds(scene, &[]);
}

fn is_found(scene: Scene, rule: &str) {
    let error = live(scene).expect_err("it has a bug").to_string();
    assert!(error.contains(rule), "{error}");
}

#[test]
fn a_reader_gets_all() {
    all_get_theirs(FOLLOWED);
}

#[test]
fn a_second_reader_gets_all() {
    let these = &[Say::Come(Wants::Newest), Say::Come(Wants::All)];
    all_get_theirs(says(these, STILL));
}

#[test]
fn a_reader_can_want_more() {
    let these = &[Say::Come(Wants::First), Say::Change(0, Some(Wants::All))];
    all_get_theirs(says(these, STILL));
    all_get_theirs(says(these, FOLLOWED));
}

/// While it changes its mind, what it wants may be on its way already.
#[test]
fn a_reader_can_come_and_go() {
    let these = &[
        Say::Come(Wants::All),
        Say::Change(0, None),
        Say::Change(0, Some(Wants::All)),
    ];
    let scene = Scene { before: 1, ..STILL };
    all_get_theirs(says(these, scene));
}

#[test]
fn a_reader_can_leave_another() {
    let these = &[
        Say::Come(Wants::First),
        Say::Come(Wants::Newest),
        Say::Rid(0),
    ];
    all_get_theirs(says(these, STILL));
}

#[test]
fn few_streams_stop_no_reader() {
    let scene = Scene {
        streams: FEW.streams,
        at_once: FEW.at_once,
        before: 3,
        ..STILL
    };
    let these = &[Say::Come(Wants::First), Say::Come(Wants::All)];
    all_get_theirs(says(these, scene));
}

#[test]
fn a_lost_answer_is_found() {
    is_found(
        Scene {
            bug: Bug::LostAnswer,
            ..FOLLOWED
        },
        WAITS,
    );
}
