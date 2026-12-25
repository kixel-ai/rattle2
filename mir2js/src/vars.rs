//! What each pointer leads to. MIR's pointers have no type, but each load and store says what it finds there.
//!
//! Each pointer has a variable, and two that meet become one. A variable that has to lead to two types is refused.

use crate::form::Unit;
use rattle_ir::types::Result;
use std::collections::HashMap;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Var(usize);

/// What is where a pointer leads, and what the pointers in there lead to, in the order of its slots.
#[derive(Clone, Debug)]
pub struct Target {
    pub unit: Unit,
    pub vars: Vec<Var>,
}

#[derive(Clone, Debug)]
struct Node {
    target: Option<Target>,
    /// Something counts memory in units of the target, so that can't turn out to be the start of a larger one.
    is_counted: bool,
    /// The program has one, whoever calls the function that uses it.
    is_static: bool,
}

#[derive(Clone, Debug)]
enum Entry {
    Same(Var),
    Root(Node),
}

#[derive(Default)]
pub struct Vars(Vec<Entry>);

impl Vars {
    pub fn fresh(&mut self) -> Var {
        self.add(false)
    }

    pub fn fresh_static(&mut self) -> Var {
        self.add(true)
    }

    fn add(&mut self, is_static: bool) -> Var {
        self.0.push(Entry::Root(Node {
            target: None,
            is_counted: false,
            is_static,
        }));
        Var(self.0.len() - 1)
    }

    fn find(&self, mut var: Var) -> Var {
        while let Entry::Same(next) = self.0[var.0] {
            var = next;
        }
        var
    }

    fn node(&self, var: Var) -> &Node {
        match &self.0[self.find(var).0] {
            Entry::Root(node) => node,
            Entry::Same(_) => unreachable!("`find` gives a root"),
        }
    }

    pub fn target(&self, var: Var) -> Option<&Target> {
        self.node(var).target.as_ref()
    }

    pub fn unify(&mut self, a: Var, b: Var) -> Result<()> {
        let (a, b) = (self.find(a), self.find(b));
        if a == b {
            return Ok(());
        }
        let (first, second) = (self.node(a).clone(), self.node(b).clone());
        self.0[b.0] = Entry::Same(a);
        let is_counted = first.is_counted || second.is_counted;
        let (target, pairs) = match (first.target, second.target) {
            (Some(x), Some(y)) => {
                // The longer one has all that the other has. What counts by the shorter one would then be wrong.
                let (long, short, short_counts) = if x.unit.slots >= y.unit.slots {
                    (x, y, second.is_counted)
                } else {
                    (y, x, first.is_counted)
                };
                let is_equal = long.unit == short.unit;
                if !is_equal && (short_counts || !short.unit.starts(&long.unit)) {
                    return Err(format!(
                        "a pointer leads to two types, {} and {}",
                        shown(&long.unit),
                        shown(&short.unit)
                    ));
                }
                let pairs: Vec<_> = long.vars.iter().copied().zip(short.vars).collect();
                (Some(long), pairs)
            }
            (x, y) => (x.or(y), Vec::new()),
        };
        self.0[a.0] = Entry::Root(Node {
            target,
            is_counted,
            is_static: first.is_static || second.is_static,
        });
        for (a, b) in pairs {
            self.unify(a, b)?;
        }
        Ok(())
    }

    /// Says that a pointer leads to this.
    pub fn leads_to(&mut self, var: Var, target: Target) -> Result<()> {
        let other = self.fresh();
        self.0[other.0] = Entry::Root(Node {
            target: Some(target),
            is_counted: false,
            is_static: false,
        });
        self.unify(var, other)
    }

    /// Says that something counts memory in units of what this leads to.
    pub fn count(&mut self, var: Var) {
        let root = self.find(var);
        if let Entry::Root(node) = &mut self.0[root.0] {
            node.is_counted = true;
        }
    }

    /// Says that something goes on from there by values of this, so what this leads to has to be just that, over and over.
    pub fn count_by(&mut self, var: Var, unit: &Unit) -> Result<()> {
        if let Some(it) = self.target(var).filter(|it| it.unit != *unit) {
            return Err(format!(
                "a pointer to {} goes on by {}",
                shown(&it.unit),
                shown(unit)
            ));
        }
        self.count(var);
        Ok(())
    }

    /// The same variables for another call, which may lead to other types where these are still open.
    pub fn copy(&mut self, vars: &[Var]) -> Vec<Var> {
        let mut known = HashMap::new();
        vars.iter().map(|&it| self.copied(it, &mut known)).collect()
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
        self.0[new.0] = Entry::Root(Node { target, ..node });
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

    fn write(&self, var: Var, seen: &mut HashMap<Var, usize>, text: &mut String) {
        let root = self.find(var);
        let next = seen.len();
        if let Some(number) = seen.get(&root) {
            let _ = write!(text, "#{number};");
            return;
        }
        // Whether two open ones are the same says nothing of the types.
        match self.target(root) {
            None => *text += "?;",
            Some(target) => {
                seen.insert(root, next);
                let _ = write!(text, "{:?}(", target.unit);
                for &it in &target.vars {
                    self.write(it, seen, text);
                }
                *text += ")";
            }
        }
    }
}

fn shown(unit: &Unit) -> String {
    use crate::form::{Item, Leaf};
    fn item(it: &Item) -> String {
        match it {
            Item::Leaf(Leaf::Bool) => "bool".into(),
            Item::Leaf(Leaf::Small(int) | Leaf::Wide(int)) => int.rust().into(),
            Item::Leaf(Leaf::Float(format)) => format!("{format:?}").to_lowercase(),
            Item::Leaf(Leaf::Tag(_)) => "an enum's tag".into(),
            Item::Leaf(Leaf::Object) => crate::form::OBJECT.into(),
            Item::Pointer => "pointer".into(),
            Item::Repeat(count, inner) => format!("[{}; {count}]", items(inner)),
        }
    }
    fn items(it: &[Item]) -> String {
        let mut names: Vec<String> = it.iter().take(9).map(item).collect();
        if it.len() > 8 {
            names[8] = "..".into();
        }
        match &names[..] {
            [one] => one.clone(),
            _ => format!("({})", names.join(", ")),
        }
    }
    items(&unit.items)
}
