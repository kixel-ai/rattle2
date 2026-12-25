//! Checks with `klaw` that readers get what they want in whatever order things happen: each scene has what the readers do, and
//! what the publisher has and loses, and any of it may come between any two messages.
//!
//! As in `tests/model.rs`, an endpoint is a function of what it was told, so this runs the translated code itself. Orders in which
//! only different ends did something merge. Readers read all that is there at once, and what is under way on a stream arrives at
//! once with its end: the random tests cut it anywhere.

use super::publisher::Group;
use super::world::{At, Follower, From, Input, Want, World};
use super::{DROP, LARGE};
use klaw::{Disabled, Explore, Fair, Machine, Property};
use moq_session::Limits;

const LIMITS: Limits = Limits {
    streams: 256,
    groups: 32,
};

const LIVE: Want = Want {
    from: From::Live(None, None),
    ..Want::ALL
};

const NEWEST: Want = Want {
    from: From::Live(Some(0), None),
    ..Want::ALL
};

/// Only the first group.
const FIRST: Want = Want {
    end: Some(0),
    ..Want::ALL
};

/// All from the second one on, whose time that is.
const SECOND: Want = Want {
    from: From::Time(1),
    ..Want::ALL
};

/// More than any scene needs: one for each time that a reader changes, and as many that ask again.
const SUBS_MAX: usize = 6;

const LACKS: &str = "a reader lacks a group";
const WAITS: &str = "a reader waits for a track that ended";

/// What a reader does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Say {
    Come(Want),
    Change(usize, Option<Want>),
    Leave(usize),
}

/// What breaks, as if the publisher had this bug.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// It gives a group up and doesn't say so.
    Silent,
    /// It doesn't say where the track ended.
    Endless,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Scene {
    /// What the readers do, in this order. The peer heard of the `first` before anything else happens.
    first: &'static [Say],
    says: &'static [Say],
    /// How many groups there are from the start, and how many come later.
    before: u64,
    later: u64,
    /// The track ended before anybody asked.
    is_over: bool,
    /// The publisher says where a range starts, and where the track ended, as soon as it hears of the range, and not at any later
    /// time.
    is_prompt: bool,
    /// How many groups it may give up. It has them still if it is asked again.
    losses: u8,
    /// The track's properties come at any time, and not at once.
    is_info_late: bool,
    bug: Bug,
}

const SCENE: Scene = Scene {
    first: &[],
    says: &[Say::Come(Want::ALL)],
    before: 1,
    later: 1,
    is_over: false,
    is_prompt: false,
    losses: 0,
    is_info_late: false,
    bug: Bug::None,
};

/// All groups are there from the start.
const STILL: Scene = Scene {
    before: 2,
    later: 0,
    ..SCENE
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Act {
    Say,
    /// A group comes, which is whole.
    Publish,
    /// The track ends once all groups are there.
    End,
    /// The publisher reads the next message of a stream.
    Hear(u64),
    /// It says where a range of a subscription starts.
    Start(usize, usize),
    Serve(usize, u64),
    Lose(usize, u64),
    SayEnd(usize),
    Finish(usize),
    Deliver(At),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Model {
    scene: Scene,
    world: World,
    said: usize,
    lost: u8,
    broken: Option<&'static str>,
}

impl Model {
    fn new(scene: Scene) -> Model {
        let mut world = World::default();
        world.told = Some(Vec::new());
        world.drive(&mut Follower::new(LARGE, LIMITS));
        let mut model = Model {
            scene,
            world,
            said: 0,
            lost: 0,
            broken: None,
        };
        for _ in 0..scene.before {
            model.publish();
        }
        if scene.is_over {
            model.end();
        }
        for say in scene.first {
            model.say(*say);
            for stream in model.world.publisher.unread() {
                model.hear(stream);
            }
        }
        model
    }

    fn follower(&self) -> Follower {
        Follower::replay(LARGE, LIMITS, self.world.told.as_ref().expect("it is kept"))
    }

    fn publish(&mut self) {
        let key = self.world.publisher.groups.len() as u64;
        let group = Group {
            size: 1,
            is_whole: true,
            end: key + 1,
        };
        self.world.publisher.groups.insert(key, group);
    }

    /// Tells the endpoint something, and then its readers read.
    fn act(&mut self, act: impl FnOnce(&mut World, &mut Follower)) {
        let mut follower = self.follower();
        act(&mut self.world, &mut follower);
        if !self.scene.is_info_late {
            let publisher = &self.world.publisher;
            let unread = publisher.unread().into_iter();
            for stream in unread
                .filter(|it| publisher.is_info(*it))
                .collect::<Vec<_>>()
            {
                // It asks and ends its side, and hears the answer.
                while self.world.publisher.unread().contains(&stream) {
                    let read = self.world.publisher.read(stream);
                    read.expect("it is right");
                }
                self.world.deliver_all(&mut follower, At::Answer(stream));
            }
        }
        for at in 0..follower.readers.len() {
            self.world.tell(&mut follower, Input::Read(at));
        }
    }

    fn end(&mut self) {
        self.world.publisher.end = Some(self.world.publisher.groups.len() as u64);
    }

    fn say(&mut self, say: Say) {
        let input = match say {
            Say::Come(want) => Input::Come(Some(0), Some(want)),
            Say::Change(at, want) => Input::Change(at, want),
            Say::Leave(at) => Input::Leave(at),
        };
        self.act(|world, follower| {
            world.tell(follower, input);
        });
    }

    fn hear(&mut self, stream: u64) {
        if self.world.publisher.read(stream).is_err() {
            self.broken = Some("the publisher can't read what it is asked");
        }
        if self.scene.is_prompt {
            for (at, index) in self.starts() {
                self.start(at, index);
            }
            for at in self.ends() {
                self.world.publisher.say_end(at);
            }
        }
    }

    /// The ranges, by their subscription, of which it can say where they start.
    fn starts(&self) -> Vec<(usize, usize)> {
        let publisher = &self.world.publisher;
        let mut starts = Vec::new();
        for (at, sub) in publisher.subs.iter().enumerate().filter(|it| !it.1.is_over) {
            let ranges = sub.ranges.iter().enumerate();
            let can = ranges
                .filter(|it| it.1.from.is_none() && publisher.place(&it.1.range, 0).is_some());
            starts.extend(can.map(|it| (at, it.0)));
        }
        starts
    }

    /// The subscriptions of which it can say where the track ended.
    fn ends(&self) -> Vec<usize> {
        let publisher = &self.world.publisher;
        if publisher.end.is_none() || self.scene.bug == Bug::Endless {
            return Vec::new();
        }
        let subs = publisher.subs.iter().enumerate();
        let can = subs.filter(|(_, it)| {
            !it.is_over && !it.has_end && it.ranges.iter().any(|it| it.from.is_some())
        });
        can.map(|it| it.0).collect()
    }

    fn start(&mut self, at: usize, index: usize) {
        let publisher = &mut self.world.publisher;
        let from = publisher.place(&publisher.subs[at].ranges[index].range, 0);
        publisher.start(at, index, from.expect("it can say so"));
    }

    fn acts(&self) -> Vec<Act> {
        let mut acts = Vec::new();
        let (scene, publisher) = (&self.scene, &self.world.publisher);
        if self.broken.is_some() {
            return acts;
        }
        if self.said < scene.says.len() {
            acts.push(Act::Say);
        }
        if (publisher.groups.len() as u64) < scene.before + scene.later {
            acts.push(Act::Publish);
        } else if publisher.end.is_none() {
            acts.push(Act::End);
        }
        acts.extend(publisher.unread().into_iter().map(Act::Hear));
        acts.extend(self.ends().into_iter().map(Act::SayEnd));
        acts.extend(self.starts().into_iter().map(|it| Act::Start(it.0, it.1)));
        for (at, sub) in publisher.subs.iter().enumerate().filter(|it| !it.1.is_over) {
            for key in publisher.groups.keys().filter(|key| sub.is_owed(**key)) {
                acts.push(Act::Serve(at, *key));
                if self.lost < scene.losses && !sub.is_final && !publisher.has_ended(sub.stream) {
                    acts.push(Act::Lose(at, *key));
                }
            }
            if publisher.is_through(at) {
                acts.push(Act::Finish(at));
            }
        }
        acts.extend(self.world.full().into_iter().map(Act::Deliver));
        acts
    }

    /// Nothing happens any more, so each reader has all that it wants, and once nobody follows the track, nothing is left.
    fn rests(&self) -> Result<(), &'static str> {
        let mut follower = self.follower();
        if self.world.closed.is_some() || self.world.over.is_some() {
            return Err("it ended by itself");
        }
        for it in follower.readers.iter().filter(|it| !it.has_left) {
            if it.want.is_some() && !it.is_over {
                return Err(WAITS);
            }
            if self.world.lacks(it, None, |_, _| false).is_some() {
                return Err(LACKS);
            }
        }
        let mut world = self.world.clone();
        world.tell(&mut follower, Input::Unfollow);
        world.settle(&mut follower);
        follower
            .end
            .is_quiet()
            .then_some(())
            .ok_or("a stream stays")
    }
}

impl Machine for Model {
    type Event = Act;
    type Output = ();

    fn step(&mut self, event: Act, _: &mut Vec<()>) -> Result<(), Disabled> {
        if !self.acts().contains(&event) {
            return Err(Disabled);
        }
        match event {
            Act::Say => {
                self.said += 1;
                self.say(self.scene.says[self.said - 1]);
            }
            Act::Publish => self.publish(),
            Act::End => self.end(),
            Act::Hear(stream) => self.hear(stream),
            Act::Start(at, index) => self.start(at, index),
            Act::Serve(at, key) => {
                self.world.publisher.send(at, key);
            }
            Act::Lose(at, key) => {
                self.lost += 1;
                if self.scene.bug == Bug::Silent {
                    self.world.publisher.subs[at].settled.insert(key);
                } else {
                    self.world.publisher.lose(at, DROP, key, key + 1, 0);
                }
            }
            Act::SayEnd(at) => self.world.publisher.say_end(at),
            Act::Finish(at) => self.world.publisher.finish(at),
            Act::Deliver(at) => self.act(|world, follower| world.deliver_all(follower, at)),
        }
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        if self.world.publisher.subs.len() > SUBS_MAX {
            return Err("it asks again and again");
        }
        self.broken.map_or(Ok(()), Err)
    }
}

impl Explore for Model {
    fn events(&self, out: &mut Vec<Act>) {
        out.extend(self.acts());
    }

    fn quiet(&self) -> Result<(), &'static str> {
        self.rests()
    }
}

/// What is under way comes at some time, and so does all else.
impl Fair for Model {
    type Class = Act;

    fn fairness(&self, event: &Act) -> Option<Act> {
        Some(*event)
    }

    fn strong(_: &Act) -> bool {
        false
    }
}

fn check(scene: Scene) -> Result<klaw::Stats, klaw::Error<Model>> {
    klaw::checker(Model::new(scene)).live(&[Property::eventually(
        "nothing more is to come",
        |it: &Model| it.acts().is_empty(),
    )])
}

fn holds(scene: Scene) {
    let stats = check(scene).unwrap_or_else(|error| panic!("{scene:?}: {error}"));
    println!("{scene:?}: {stats:?}");
}

fn breaks(scene: Scene, rule: &str) {
    let error = check(scene).expect_err("it has a bug").to_string();
    assert!(error.contains(rule), "{error}");
}

#[test]
fn a_reader_gets_all() {
    holds(SCENE);
}

#[test]
fn groups_wait_for_the_properties() {
    holds(Scene {
        is_info_late: true,
        ..SCENE
    });
}

/// What the second one lacks comes by another range, and what the first one got doesn't come again.
#[test]
fn a_second_reader_gets_all() {
    holds(Scene {
        says: &[Say::Come(NEWEST), Say::Come(Want::ALL)],
        ..STILL
    });
}

#[test]
fn a_group_that_was_given_up_comes_again() {
    holds(Scene { losses: 1, ..STILL });
}

#[test]
fn a_reader_can_change() {
    holds(Scene {
        says: &[Say::Come(FIRST), Say::Change(0, Some(LIVE))],
        ..SCENE
    });
}

/// While it changes its mind, what it wants may be on its way already.
#[test]
fn a_reader_can_come_and_go() {
    holds(Scene {
        says: &[
            Say::Come(Want::ALL),
            Say::Change(0, None),
            Say::Change(0, Some(Want::ALL)),
        ],
        before: 1,
        ..STILL
    });
}

/// The other one still wants what only it asked for.
#[test]
fn a_reader_can_leave_another() {
    holds(Scene {
        says: &[Say::Come(FIRST), Say::Come(NEWEST), Say::Leave(0)],
        ..STILL
    });
}

/// It is given up while the update that asks for more is on its way.
#[test]
fn a_reader_can_change_after_a_loss() {
    holds(Scene {
        first: &[Say::Come(FIRST)],
        says: &[Say::Change(0, Some(Want::ALL))],
        before: 1,
        is_over: true,
        is_prompt: true,
        losses: 1,
        ..STILL
    });
}

/// Nobody wants what the first range has left, and it is wanted again.
#[test]
fn a_range_can_leave_and_come_back() {
    holds(Scene {
        first: &[Say::Come(NEWEST), Say::Come(FIRST)],
        says: &[Say::Change(1, None), Say::Change(1, Some(FIRST))],
        is_over: true,
        is_prompt: true,
        ..STILL
    });
}

#[test]
fn a_reader_can_start_at_a_time() {
    holds(Scene {
        says: &[Say::Come(SECOND), Say::Come(FIRST)],
        ..STILL
    });
}

#[test]
fn a_loss_that_nobody_names_is_found() {
    breaks(
        Scene {
            losses: 1,
            bug: Bug::Silent,
            ..SCENE
        },
        WAITS,
    );
}

#[test]
fn a_track_without_its_end_is_found() {
    breaks(
        Scene {
            bug: Bug::Endless,
            ..SCENE
        },
        WAITS,
    );
}

#[test]
fn an_empty_track_ends() {
    holds(Scene {
        says: &[Say::Come(FIRST), Say::Come(Want::ALL)],
        before: 0,
        ..STILL
    });
}

/// A subscription that is over for its readers may have been about to say where the track ends.
#[test]
fn who_comes_after_the_end_hears_so() {
    holds(Scene {
        says: &[
            Say::Come(FIRST),
            Say::Leave(0),
            Say::Come(SECOND),
            Say::Change(1, Some(Want::ALL)),
        ],
        before: 1,
        ..STILL
    });
}
