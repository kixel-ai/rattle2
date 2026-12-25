use crate::{Env, Input, Node, Refused, Sent};
use std::collections::VecDeque;
use std::fmt;
use std::hash::{Hash, Hasher};

/// How to make a node.
pub trait Recipe: Clone + Eq + Hash {
    /// What it makes.
    type Node: Node;

    /// By which two nodes of this recipe are the same.
    type Key: Clone + Eq + Hash;

    /// Always makes the same.
    fn make(&self) -> Self::Node;

    /// All that a later step of a node can depend on, which was told this. `told.to_vec()` is never wrong, but keeps nodes apart
    /// that were told the same in another order. One that asks a node, made [again](Self::again), has to ask enough, which
    /// [`check_keys`](crate::check_keys) tests.
    fn key(&self, told: &[Told<Self>]) -> Self::Key;

    /// A node that was told this.
    fn again(&self, told: &[Told<Self>]) -> Self::Node {
        let mut node = self.make();
        while node.poll_out().is_some() {}
        for (input, env) in told {
            let result = node.step(input.clone(), env);
            assert_eq!(result, Ok(()), "a node isn't a function of its inputs");
            while node.poll_out().is_some() {}
        }
        node
    }
}

/// What a node was told, and what held then.
pub type Told<R> = (Input<ActionOf<R>, PacketOf<R>>, Env);

/// A node that can be cloned, compared and hashed, though what it runs can't. It has all that the node was told, and makes it again
/// for each step, so a step costs as much as all before it.
#[derive(Clone)]
pub struct Replayed<R: Recipe> {
    recipe: R,
    told: Vec<Told<R>>,
    key: R::Key,
    now: Now<ActionOf<R>, PacketOf<R>, SeenOf<R>>,
}

type ActionOf<R> = <<R as Recipe>::Node as Node>::Action;
type PacketOf<R> = <<R as Recipe>::Node as Node>::Packet;
type SeenOf<R> = <<R as Recipe>::Node as Node>::Seen;

/// What it is asked between two steps, which follows from what it was told.
#[derive(Clone, Debug)]
struct Now<A, P, S> {
    /// With whether it owes each.
    actions: Vec<(A, bool)>,
    out: VecDeque<Sent<P>>,
    deadline: Option<u64>,
    is_timer_owed: bool,
    seen: S,
    invariant: Result<(), &'static str>,
    quiet: Result<(), &'static str>,
}

impl<A, P, S> Now<A, P, S> {
    fn of<N: Node<Action = A, Packet = P, Seen = S>>(node: &mut N) -> Now<A, P, S> {
        let mut actions = Vec::new();
        node.actions(&mut actions);
        let with_owed = |it: A| {
            let is_owed = node.is_owed(&it);
            (it, is_owed)
        };
        Now {
            actions: actions.into_iter().map(with_owed).collect(),
            deadline: node.next_deadline(),
            is_timer_owed: node.is_timer_owed(),
            seen: node.seen(),
            invariant: node.invariant(),
            quiet: node.quiet(),
            out: std::iter::from_fn(|| node.poll_out()).collect(),
        }
    }
}

impl<R: Recipe> Replayed<R> {
    /// One that was told nothing yet.
    pub fn new(recipe: R) -> Replayed<R> {
        assert!(!R::Node::REBASES, "what it was told has its times");
        Replayed {
            now: Now::of(&mut recipe.make()),
            key: recipe.key(&[]),
            recipe,
            told: Vec::new(),
        }
    }

    /// The node itself, made again.
    pub fn node(&self) -> R::Node {
        self.recipe.again(&self.told)
    }

    /// What it was told.
    pub fn told(&self) -> &[Told<R>] {
        &self.told
    }
}

/// Only what a reader of a trace can't see there.
impl<R: Recipe> fmt::Debug for Replayed<R> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.debug_struct("Replayed")
            .field("told", &self.told.len())
            .field("actions", &self.now.actions)
            .field("deadline", &self.now.deadline)
            .field("seen", &self.now.seen)
            .finish()
    }
}

impl<R: Recipe> PartialEq for Replayed<R> {
    fn eq(&self, other: &Self) -> bool {
        self.recipe == other.recipe && self.key == other.key
    }
}

impl<R: Recipe> Eq for Replayed<R> {}

impl<R: Recipe> Hash for Replayed<R> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.recipe.hash(state);
        self.key.hash(state);
    }
}

impl<R: Recipe> Node for Replayed<R> {
    type Action = ActionOf<R>;
    type Packet = PacketOf<R>;
    type Seen = SeenOf<R>;

    fn actions(&self, out: &mut Vec<Self::Action>) {
        out.extend(self.now.actions.iter().map(|(it, _)| it.clone()));
    }

    fn is_owed(&self, action: &Self::Action) -> bool {
        let mut all = self.now.actions.iter();
        all.any(|(it, is_owed)| it == action && *is_owed)
    }

    fn step(&mut self, input: Input<Self::Action, Self::Packet>, env: &Env) -> Result<(), Refused> {
        let mut node = self.node();
        node.step(input.clone(), env)?;
        self.told.push((input, *env));
        // The world takes all that it sends after each step, so no key has to have it.
        assert!(self.now.out.is_empty(), "nobody took what it sent");
        self.now = Now::of(&mut node);
        self.key = self.recipe.key(&self.told);
        Ok(())
    }

    fn poll_out(&mut self) -> Option<Sent<Self::Packet>> {
        self.now.out.pop_front()
    }

    fn next_deadline(&self) -> Option<u64> {
        self.now.deadline
    }

    fn is_timer_owed(&self) -> bool {
        self.now.is_timer_owed
    }

    fn successor(&self) -> Option<Self> {
        // It would have to be a recipe too.
        assert!(
            self.node().successor().is_none(),
            "a replayed node has no successor"
        );
        None
    }

    fn seen(&self) -> Self::Seen {
        self.now.seen.clone()
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.now.invariant
    }

    fn together(all: &[Self::Seen]) -> Result<(), &'static str> {
        R::Node::together(all)
    }

    fn quiet(&self) -> Result<(), &'static str> {
        self.now.quiet
    }
}
