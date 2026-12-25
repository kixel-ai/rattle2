use crate::{Event, Node, Recipe, Replayed, World};
use klaw::{Disabled, Explore, Fair, Machine};
use std::collections::HashMap;
use std::collections::VecDeque;
use std::collections::hash_map::Entry;
use std::hash::Hash;

/// What `klaw` has go on at some time.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Class<A, P> {
    /// This packet arrives if it is on its way again and again, also if some of them are lost.
    Deliver { from: usize, to: usize, packet: P },
    /// This happens if it always can.
    Go(Event<A>),
}

impl<N: Node + Clone + Eq + Hash> Machine for World<N> {
    type Event = Event<N::Action>;
    type Output = ();

    fn step(&mut self, event: Self::Event, _: &mut Vec<()>) -> Result<(), Disabled> {
        World::step(self, event).map_err(|_| Disabled)
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.rules()
    }
}

impl<N: Node + Clone + Eq + Hash> Explore for World<N> {
    fn events(&self, out: &mut Vec<Self::Event>) {
        World::events(self, out);
    }

    fn quiet(&self) -> Result<(), &'static str> {
        World::quiet(self)
    }
}

impl<N: Node + Clone + Eq + Hash> Fair for World<N> {
    type Class = Class<N::Action, N::Packet>;

    fn fairness(&self, event: &Self::Event) -> Option<Self::Class> {
        if !self.is_owed(event) {
            return None;
        }
        Some(match event {
            Event::Deliver { from, to, nth } => Class::Deliver {
                from: *from,
                to: *to,
                packet: self.fabric.get(*from, *to, *nth)?.clone(),
            },
            other => Class::Go(other.clone()),
        })
    }

    fn strong(class: &Self::Class) -> bool {
        matches!(class, Class::Deliver { .. })
    }
}

/// Tests that nodes with the same [`Recipe::key`] go on alike. Goes through the first `most` states of a world, and wherever it
/// comes to one by a second way, has both take each step, which has to lead to equal states or be refused by both. Says how many
/// such pairs differed in what they were told, which a test should want some of.
pub fn check_keys<R: Recipe>(world: World<Replayed<R>>, most: usize) -> Result<usize, String> {
    let mut found = HashMap::from([(world.clone(), world.clone())]);
    let mut next = VecDeque::from([world]);
    let mut pairs = 0;
    let after = |world: &World<Replayed<R>>, event: &Event<_>| {
        let mut world = world.clone();
        World::step(&mut world, event.clone()).ok().map(|()| world)
    };
    while let Some(world) = next.pop_front() {
        let mut events = Vec::new();
        World::events(&world, &mut events);
        for reached in events.iter().filter_map(|it| after(&world, it)) {
            let is_room = found.len() < most;
            let first = match found.entry(reached.clone()) {
                Entry::Vacant(entry) => {
                    if is_room {
                        entry.insert(reached.clone());
                        next.push_back(reached);
                    }
                    continue;
                }
                Entry::Occupied(entry) => entry.into_mut(),
            };
            let told = |world: &World<Replayed<R>>| -> Vec<_> {
                world.nodes().iter().map(|it| it.told().to_vec()).collect()
            };
            let (one, other) = (told(first), told(&reached));
            if one == other {
                continue;
            }
            pairs += 1;
            let mut events = Vec::new();
            World::events(&reached, &mut events);
            for event in events {
                if after(first, &event) != after(&reached, &event) {
                    return Err(format!(
                        "{event:?} tells apart two states with the same keys, which were told\n{one:?}\nand\n{other:?}"
                    ));
                }
            }
        }
    }
    Ok(pairs)
}
