//! What is known of variables until something sets them again. Rattle's library does some arithmetic on addresses, and takes
//! the sizes of memory in bytes. Here a pointer is a block and an index, so this has to know which sums those numbers are.

use super::vars::Var;
use rattle_ir::syntax::{Binary, Mode};
use rattle_ir::types::Id;
use std::collections::HashMap;

/// Some variables times a number each, and a number more.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sum {
    /// The parts of a pointer whose address is in the sum.
    pub base: Option<Vec<String>>,
    /// What that pointer leads to.
    pub var: Option<Var>,
    pub terms: Vec<(String, i64)>,
    pub more: i64,
    /// The type whose size is in it. A number of bytes that comes of that is one of such values.
    pub of: Option<Id>,
}

/// What stands for an address until nothing reads it. A block has none, so a program that needs the number is refused.
pub const ADDRESS: &str = "rs.ADDRESS";

/// A sum of more than this many variables is just a variable of its own.
const MAX_TERMS: usize = 4;

impl Sum {
    pub fn address(pointer: Vec<String>, var: Var) -> Sum {
        Sum {
            base: Some(pointer),
            var: Some(var),
            ..Sum::default()
        }
    }

    fn plus(mut self, other: Sum, sign: i64) -> Option<Sum> {
        if other.base.is_some() {
            // One address less another is a distance, for which there is an intrinsic.
            if self.base.is_some() || sign < 0 {
                return None;
            }
            (self.base, self.var) = (other.base, other.var);
        }
        self.of = self.of.or(other.of);
        self.more = self.more.checked_add(other.more.checked_mul(sign)?)?;
        for (name, times) in other.terms {
            let times = times.checked_mul(sign)?;
            match self.terms.iter_mut().find(|it| it.0 == name) {
                Some(it) => it.1 = it.1.checked_add(times)?,
                None => self.terms.push((name, times)),
            }
        }
        self.terms.retain(|it| it.1 != 0);
        (self.terms.len() <= MAX_TERMS).then_some(self)
    }

    fn times(mut self, factor: i64) -> Option<Sum> {
        if self.base.is_some() {
            return None;
        }
        self.more = self.more.checked_mul(factor)?;
        for it in &mut self.terms {
            it.1 = it.1.checked_mul(factor)?;
        }
        self.terms.retain(|it| it.1 != 0);
        Some(self)
    }

    fn is_number(&self) -> bool {
        self.base.is_none() && self.terms.is_empty()
    }

    /// The pointer whose address this is, and no other number.
    pub fn pointer(&self) -> Option<(&[String], Var)> {
        match self.terms.is_empty() && self.more == 0 {
            true => Some((self.base.as_ref()?, self.var?)),
            false => None,
        }
    }

    fn mentions(&self, name: &str) -> bool {
        let base = self.base.iter().flatten();
        base.chain(self.terms.iter().map(|it| &it.0))
            .any(|it| it == name)
    }
}

#[derive(Default)]
pub struct Facts {
    /// Variables that are copies of others, or constants.
    copies: HashMap<String, String>,
    sums: HashMap<String, Sum>,
    /// Those of variables that are only ever set to one constant.
    fixed: HashMap<String, Sum>,
}

impl Facts {
    /// Notes that a variable never has another value than this number.
    pub fn fix(&mut self, name: &str, sum: Option<Sum>, value: &str) {
        let more = value.parse().ok();
        let sum = sum.or(more.map(|more| Sum {
            more,
            ..Sum::default()
        }));
        if let Some(sum) = sum.filter(Sum::is_number) {
            self.fixed.insert(name.to_string(), sum);
        }
    }

    pub fn clear(&mut self) {
        self.copies.clear();
        self.sums.clear();
    }

    /// The variables or constants that these have been copied from.
    pub fn same(&self, parts: &[String]) -> Vec<String> {
        parts.iter().map(|it| self.first(it)).collect()
    }

    fn first(&self, name: &str) -> String {
        self.copies.get(name).cloned().unwrap_or(name.to_string())
    }

    pub fn sum(&self, text: &str) -> Sum {
        if let Some(it) = self.sums.get(text) {
            return it.clone();
        }
        let text = self.first(text);
        if let Ok(more) = text.parse() {
            return Sum {
                more,
                ..Sum::default()
            };
        }
        match self.sums.get(&text).or(self.fixed.get(&text)) {
            Some(it) => it.clone(),
            None => Sum {
                terms: vec![(text, 1)],
                ..Sum::default()
            },
        }
    }

    /// The result of an operator whose result Rattle proved to be exact.
    pub fn apply(&self, op: Binary, a: &str, b: &str) -> Option<Sum> {
        let (a, b) = (self.sum(a), self.sum(b));
        match op {
            Binary::Add(Mode::Strict) => a.plus(b, 1),
            Binary::Sub(Mode::Strict) => a.plus(b, -1),
            Binary::Mul(Mode::Strict) => {
                let of = a.of.or(b.of);
                let product = if b.is_number() {
                    a.times(b.more)
                } else if a.is_number() {
                    b.times(a.more)
                } else {
                    None
                };
                product.map(|it| Sum { of, ..it })
            }
            _ => None,
        }
    }

    /// Notes that variables now have these values.
    pub fn sets(&mut self, names: &[String], values: &[String], sum: Option<Sum>) {
        let copies: Vec<String> = values.iter().map(|it| self.first(it)).collect();
        for name in names {
            self.copies.retain(|own, from| own != name && from != name);
            self.sums
                .retain(|own, sum| own != name && !sum.mentions(name));
        }
        for (name, from) in names.iter().zip(copies) {
            let is_plain = !from.is_empty()
                && from
                    .chars()
                    .all(|it| it.is_ascii_alphanumeric() || matches!(it, '_' | '$' | '.'));
            if is_plain && from != ADDRESS && !names.contains(&from) {
                self.copies.insert(name.clone(), from);
            }
        }
        if let ([name], Some(sum)) = (names, sum)
            && !sum.mentions(name)
        {
            self.sums.insert(name.clone(), sum);
        }
    }
}
