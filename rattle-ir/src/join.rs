//! One program of two that share crates, so that what one has can be used with the types of the other.

use crate::interface::Interface;
use crate::syntax::Program;
use std::collections::BTreeMap;

#[cfg(test)]
mod test;

/// The allocator of a program calls that of its own crate, so these name it.
const OWN: &str = "global::extern-";

fn add<T>(
    all: &mut BTreeMap<String, T>,
    more: BTreeMap<String, T>,
    is_same: impl Fn(&str, &T, &T) -> bool,
) -> Result<(), String> {
    for (name, item) in more {
        match all.get(&name) {
            None => {
                all.insert(name, item);
            }
            Some(it) if is_same(&name, it, &item) => {}
            Some(_) => {
                plant!(
                    return Err(format!("{name} isn't the same in both programs")),
                    "js-join" => {}
                );
            }
        }
    }
    Ok(())
}

impl Program {
    /// All items of both. One that both have has to be the same, or nothing would say which of them a value or a call means.
    ///
    /// Only the functions that take Rust's allocator to [the heap](crate::types::HEAP) can differ, of which this keeps its own. The caller has to
    /// know that those of both only pass on what they get, as `Types::has_own_heap` finds.
    pub fn join(&mut self, more: Program) -> Result<(), String> {
        add(&mut self.functions, more.functions, |name, a, b| {
            // One without a translation only says where in the text that is, and whatever reaches it is refused.
            a == b || name.starts_with(OWN) || a.body.is_err() && b.body.is_err()
        })?;
        add(&mut self.definitions, more.definitions, |_, a, b| a == b)?;
        add(&mut self.impls, more.impls, |_, a, b| a == b)?;
        add(&mut self.statics, more.statics, |_, a, b| a == b)?;
        add(&mut self.thread_locals, more.thread_locals, |_, a, b| {
            a == b
        })
    }
}

impl Interface {
    /// The public items of both, for the [program that has both](Program::join). One that both have has to be the same.
    pub fn join(&mut self, more: Interface) -> Result<(), String> {
        add(&mut self.targets, more.targets, |_, a, b| a == b)?;
        add(&mut self.functions, more.functions, |_, a, b| a == b)?;
        add(&mut self.imports, more.imports, |_, a, b| a == b)?;
        add(&mut self.types, more.types, |_, a, b| a == b)?;
        for it in more.impls {
            if !self.impls.contains(&it) {
                self.impls.push(it);
            }
        }
        Ok(())
    }
}
