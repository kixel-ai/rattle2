//! What each pointer leads to. MIR's pointers have no type, but each load and store says what it finds there.
//!
//! Each pointer has a variable, and two that meet become one. A variable that has to lead to two types is refused.

use rattle_ir::types::Result;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fmt::{self, Debug, Display, Formatter, Write};
use std::hash::Hash;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Var(usize);

/// What a block has over and over from where a pointer leads.
pub trait Unit: Clone + Debug + Eq + Hash {
    /// Whether two pointers of which only one counts by its target are of two kinds, and so in need of two functions.
    const COUNTS_TELL: bool;
    /// How much of it there is, to find the larger of two.
    fn slots(&self) -> u64;
    /// Whether this is what the other one starts with.
    fn starts(&self, other: &Self) -> bool;
    /// For people.
    fn shown(&self) -> String;
}

/// Where a program says something of a pointer, for errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    /// The path of the function.
    pub function: Rc<str>,
    pub part: Part,
}

/// A part of a function that says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The type of a parameter.
    Parameter(usize),
    /// The type of the result.
    Result,
    /// The type of a local that isn't a parameter.
    Local(usize),
    /// A statement, by its number from [`rattle_ir::marks::numbers`], and the local that it sets, if it sets one.
    Statement(usize, Option<usize>),
}

impl Display for Origin {
    fn fmt(&self, to: &mut Formatter<'_>) -> fmt::Result {
        match self.part {
            Part::Parameter(local) => write!(to, "the parameter _{local}")?,
            Part::Result => to.write_str("the result")?,
            Part::Local(local) => write!(to, "the local _{local}")?,
            Part::Statement(number, None) => write!(to, "statement {number}")?,
            Part::Statement(number, Some(local)) => {
                write!(to, "statement {number}, which sets _{local},")?;
            }
        }
        write!(to, " of {}", self.function)
    }
}

/// What said first where a pointer leads.
#[derive(Clone, Debug)]
struct Said {
    /// It goes up with each one, so the largest is the latest.
    order: usize,
    origin: Rc<Origin>,
}

/// What is where a pointer leads, and what the pointers in there lead to, in the order of its slots.
#[derive(Clone, Debug)]
pub struct Target<U> {
    pub unit: U,
    pub vars: Vec<Var>,
}

#[derive(Clone, Debug)]
struct Node<U> {
    target: Option<Target<U>>,
    /// Something counts memory in units of the target, so that can't turn out to be the start of a larger one.
    is_counted: bool,
    /// The pointers that this one was made from. Whoever counts from here needs those to be what can be counted, too.
    from: Vec<Var>,
    /// The program has one, whoever calls the function that uses it.
    is_static: bool,
    /// What gave it the target.
    said: Option<Said>,
}

#[derive(Clone, Debug)]
enum Entry<U> {
    /// Another one stands for it, or yet another for that.
    Same(Cell<Var>),
    Root(Node<U>),
}

pub struct Vars<U> {
    entries: Vec<Entry<U>>,
    /// A number for each unit, and for what a pointer to it leads to on from there.
    units: HashMap<U, usize>,
    shapes: HashMap<(usize, Vec<usize>), usize>,
    /// The number of all that each variable that the program has one of leads to, once that is settled.
    settled: HashMap<Var, usize>,
    /// What says all that comes next.
    here: Option<Rc<Origin>>,
}

/// The number of a unit, and the pointers in there.
type Shape = (usize, Vec<Var>);

/// How many pointers one after another tell two types apart. No type nests as deeply as this.
const DEPTH: usize = 2 * 128;

impl<U> Default for Vars<U> {
    fn default() -> Self {
        Vars {
            entries: Vec::new(),
            units: HashMap::new(),
            shapes: HashMap::new(),
            settled: HashMap::new(),
            here: None,
        }
    }
}

impl<U: Unit> Vars<U> {
    /// Has this be what says all that comes next, and gives what did before.
    pub fn say(&mut self, origin: Option<Rc<Origin>>) -> Option<Rc<Origin>> {
        std::mem::replace(&mut self.here, origin)
    }

    /// What says something now.
    pub fn here(&self) -> Option<&Rc<Origin>> {
        self.here.as_ref()
    }

    /// What said last where this, or something that it leads to, leads.
    pub fn latest(&self, var: Var) -> Option<&Origin> {
        let (mut seen, mut open) = (HashSet::new(), vec![var]);
        let mut latest: Option<&Said> = None;
        while let Some(it) = open.pop() {
            let root = self.find(it);
            if !seen.insert(root) {
                continue;
            }
            let node = self.node(root);
            open.extend(node.target.iter().flat_map(|it| &it.vars));
            if let Some(said) = &node.said
                && latest.is_none_or(|it| it.order < said.order)
            {
                latest = Some(said);
            }
        }
        latest.map(|it| &*it.origin)
    }

    /// Whether two pointers have one variable.
    pub fn are_same(&self, a: Var, b: Var) -> bool {
        self.find(a) == self.find(b)
    }

    pub fn fresh(&mut self) -> Var {
        self.add(false)
    }

    pub fn fresh_static(&mut self) -> Var {
        self.add(true)
    }

    fn add(&mut self, is_static: bool) -> Var {
        self.entries.push(Entry::Root(Node {
            target: None,
            is_counted: false,
            from: Vec::new(),
            is_static,
            said: None,
        }));
        Var(self.entries.len() - 1)
    }

    fn find(&self, mut var: Var) -> Var {
        while let Entry::Same(next) = &self.entries[var.0] {
            // The next search skips every other step of this one, so none stays long.
            if let Entry::Same(after) = &self.entries[next.get().0] {
                next.set(after.get());
            }
            var = next.get();
        }
        var
    }

    fn node(&self, var: Var) -> &Node<U> {
        match &self.entries[self.find(var).0] {
            Entry::Root(node) => node,
            Entry::Same(_) => unreachable!("`find` gives a root"),
        }
    }

    pub fn target(&self, var: Var) -> Option<&Target<U>> {
        self.node(var).target.as_ref()
    }

    pub fn unify(&mut self, a: Var, b: Var) -> Result<()> {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return Ok(());
        }
        // One that is settled goes on to stand for both.
        if self.settled.contains_key(&b) {
            (a, b) = (b, a);
        }
        let (first, second) = (self.node(a).clone(), self.node(b).clone());
        self.entries[b.0] = Entry::Same(Cell::new(a));
        let is_counted = first.is_counted || second.is_counted;
        let from = [first.from, second.from].concat();
        let bases = match is_counted && !(first.is_counted && second.is_counted) {
            true => from.clone(),
            false => Vec::new(),
        };
        let (target, said, pairs) = match (first.target, second.target) {
            (Some(x), Some(y)) => {
                // The longer one has all that the other has. What counts by the shorter one would then be wrong.
                let (x, y) = ((x, first.said), (y, second.said));
                let ((long, said), (short, short_said), short_counts) =
                    if x.0.unit.slots() >= y.0.unit.slots() {
                        (x, y, second.is_counted)
                    } else {
                        (y, x, first.is_counted)
                    };
                let is_equal = long.unit == short.unit;
                if !is_equal && (short_counts || !short.unit.starts(&long.unit)) {
                    let (long, short) = (long.unit.shown(), short.unit.shown());
                    let mut error = format!("a pointer leads to two types, {long} and {short}");
                    let all = [(long, said), (short, short_said)];
                    let from = all.into_iter().filter_map(|(it, said)| {
                        said.map(|said| format!("{it} comes from {}", said.origin))
                    });
                    let from: Vec<String> = from.collect();
                    if !from.is_empty() {
                        error += &format!(": {}", from.join(", and "));
                    }
                    return Err(error);
                }
                let pairs: Vec<_> = long.vars.iter().copied().zip(short.vars).collect();
                (Some(long), said, pairs)
            }
            (Some(x), None) => (Some(x), first.said, Vec::new()),
            (None, y) => (y, second.said, Vec::new()),
        };
        self.entries[a.0] = Entry::Root(Node {
            target,
            is_counted,
            from,
            is_static: first.is_static || second.is_static,
            said,
        });
        bases.into_iter().for_each(|it| self.count(it));
        for (a, b) in pairs {
            self.unify(a, b)?;
        }
        Ok(())
    }

    /// Says that a pointer leads to this.
    pub fn leads_to(&mut self, var: Var, target: Target<U>) -> Result<()> {
        let other = self.fresh();
        let said = self.here.clone().map(|origin| Said {
            order: other.0,
            origin,
        });
        self.entries[other.0] = Entry::Root(Node {
            target: Some(target),
            is_counted: false,
            from: Vec::new(),
            is_static: false,
            said,
        });
        self.unify(var, other)
    }

    /// Says that something counts memory in units of what this leads to.
    pub fn count(&mut self, var: Var) {
        let mut open = vec![var];
        while let Some(var) = open.pop() {
            let root = self.find(var);
            if let Entry::Root(node) = &mut self.entries[root.0]
                && !node.is_counted
            {
                node.is_counted = true;
                open.extend(&node.from);
            }
        }
    }

    pub fn is_counted(&self, var: Var) -> bool {
        self.node(var).is_counted
    }

    /// Says that a pointer was made from another one, which has to be one that counts if this does.
    pub fn derive(&mut self, var: Var, from: Var) {
        let root = self.find(var);
        if self.is_counted(root) {
            self.count(from);
        }
        if let Entry::Root(node) = &mut self.entries[root.0] {
            node.from.push(from);
        }
    }

    /// Numbers all that the program has one of, which may change no more from here on. Two that lead to the same types all the way
    /// have the same number, also if one of them is a part of the other.
    pub fn settle(&mut self) {
        let mut roots: Vec<(Var, Option<Shape>)> = Vec::new();
        let mut places = HashMap::new();
        let all: Vec<Var> = (0..self.entries.len()).map(Var).collect();
        let mut open: Vec<Var> = all
            .into_iter()
            .filter(|&it| self.find(it) == it && self.node(it).is_static)
            .collect();
        while let Some(var) = open.pop() {
            let root = self.find(var);
            if places.contains_key(&root) {
                continue;
            }
            places.insert(root, roots.len());
            let target = self.target(root).cloned();
            roots.push((
                root,
                target.map(|it| {
                    open.extend(&it.vars);
                    let next = self.units.len() + 1;
                    let unit = *self.units.entry(it.unit).or_insert(next);
                    let is_told = U::COUNTS_TELL && self.is_counted(root);
                    (2 * unit + usize::from(is_told), it.vars)
                }),
            ));
        }
        let shapes = roots.iter().map(|(_, target)| match target {
            None => (0, Vec::new()),
            Some((unit, vars)) => {
                let vars = vars.iter().map(|&it| places[&self.find(it)]);
                (*unit, vars.collect::<Vec<usize>>())
            }
        });
        let shapes: Vec<_> = shapes.collect();
        // First which of them are the same, until a round tells no more of them apart.
        let mut classes = vec![0; roots.len()];
        let mut count = 1;
        let firsts = loop {
            let mut known = HashMap::new();
            let mut firsts = Vec::new();
            let next = shapes.iter().enumerate().map(|(at, (unit, vars))| {
                let vars: Vec<usize> = vars.iter().map(|&it| classes[it]).collect();
                *known.entry((classes[at], *unit, vars)).or_insert_with(|| {
                    firsts.push(at);
                    firsts.len() - 1
                })
            });
            let next: Vec<usize> = next.collect();
            classes = next;
            if firsts.len() == count {
                break firsts;
            }
            count = firsts.len();
        };
        // Then a number for each class that says what it leads to, whichever others there are.
        let mut numbers = vec![0; firsts.len()];
        for _ in 0..DEPTH {
            let before = numbers.clone();
            for (number, &first) in numbers.iter_mut().zip(&firsts) {
                let (unit, vars) = &shapes[first];
                let vars = vars.iter().map(|&it| before[classes[it]]).collect();
                let next = self.shapes.len();
                *number = *self.shapes.entry((*unit, vars)).or_insert(next);
            }
        }
        let numbers = classes.iter().map(|&it| numbers[it]);
        self.settled = roots.iter().map(|it| it.0).zip(numbers).collect();
    }

    /// The first variable that has changed since then, if one has.
    pub fn unsettled(&mut self) -> Option<Var> {
        let before = std::mem::take(&mut self.settled);
        self.settle();
        let now = |it: Var| self.settled.get(&self.find(it));
        let changed = before
            .iter()
            .filter(|&(&var, number)| now(var) != Some(number));
        changed.map(|it| *it.0).min_by_key(|it| it.0)
    }

    /// The same variables for another call, which may lead to other types where these are still open.
    pub fn copy(&mut self, vars: &[Var]) -> Vec<Var> {
        let mut known = HashMap::new();
        let copies = vars.iter().map(|&it| self.copied(it, &mut known)).collect();
        for (&own, &copy) in &known {
            if self.node(own).is_counted {
                continue;
            }
            // Those in between are of no matter to the other call.
            let mut seen = HashSet::from([own]);
            let mut open = self.node(own).from.clone();
            let mut from = Vec::new();
            while let Some(it) = open.pop() {
                let root = self.find(it);
                if !seen.insert(root) || self.node(root).is_counted {
                    continue;
                }
                match known.get(&root) {
                    Some(&it) => from.push(it),
                    None if self.node(root).is_static => from.push(root),
                    None => open.extend(&self.node(root).from),
                }
            }
            if let Entry::Root(node) = &mut self.entries[copy.0] {
                node.from = from;
            }
        }
        copies
    }

    fn copied(&mut self, var: Var, known: &mut HashMap<Var, Var>) -> Var {
        let root = self.find(var);
        if let Some(&it) = known.get(&root) {
            return it;
        }
        let node = self.node(root).clone();
        if node.is_static {
            return root;
        }
        let new = self.fresh();
        known.insert(root, new);
        let target = node.target.map(|it| Target {
            vars: it.vars.iter().map(|&it| self.copied(it, known)).collect(),
            unit: it.unit,
        });
        self.entries[new.0] = Entry::Root(Node {
            target,
            from: Vec::new(),
            ..node
        });
        new
    }

    /// A text that is the same for variables that lead to the same types.
    pub fn key(&self, vars: &[Var]) -> String {
        let mut seen = HashMap::new();
        let mut text = String::new();
        for &var in vars {
            self.write(var, &mut seen, &mut text);
        }
        text
    }

    /// The part of that text for each of them.
    pub fn keys(&self, vars: &[Var]) -> Vec<String> {
        let mut seen = HashMap::new();
        let one = |&var: &Var| {
            let mut text = String::new();
            self.write(var, &mut seen, &mut text);
            text
        };
        vars.iter().map(one).collect()
    }

    fn write(&self, var: Var, seen: &mut HashMap<Var, usize>, text: &mut String) {
        let root = self.find(var);
        let next = seen.len();
        if let Some(number) = self.settled.get(&root)
            && self.target(root).is_some()
        {
            let _ = write!(text, "={number};");
            return;
        }
        if let Some(number) = seen.get(&root) {
            let _ = write!(text, "#{number};");
            return;
        }
        // Whether two open ones are the same says nothing of the types.
        match self.target(root) {
            None => *text += "?;",
            Some(target) => {
                seen.insert(root, next);
                let is_told = U::COUNTS_TELL && self.node(root).is_counted;
                let count = if is_told { "+" } else { "" };
                let _ = write!(text, "{count}{:?}(", target.unit);
                for &it in &target.vars {
                    self.write(it, seen, text);
                }
                *text += ")";
            }
        }
    }
}

#[cfg(test)]
mod test;
