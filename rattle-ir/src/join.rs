//! One program of two that share crates, so that what one has can be used with the types of the other.

use crate::interface::Interface;
use crate::syntax::Program;
use crate::types::Types;
use std::collections::BTreeMap;

/// The allocator of a program calls that of its own crate, so these name it.
const HEAP_FORWARDERS: [&str; 4] = [
    "global::extern-allocate",
    "global::extern-allocate_zeroed",
    "global::extern-reallocate",
    "global::extern-deallocate",
];

fn is_conversion(name: &str) -> bool {
    name == "From" || name == "TryFrom" || name.ends_with("::From") || name.ends_with("::TryFrom")
}

fn same_signature(a: &crate::syntax::Function, b: &crate::syntax::Function) -> bool {
    a.generics == b.generics
        && a.locals == b.locals
        && a.parameters == b.parameters
        && a.result == b.result
}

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
                return Err(format!("{name} isn't the same in both programs"));
            }
        }
    }
    Ok(())
}

impl Program {
    /// All items of both. One that both have has to be the same, or nothing would say which of them a value or a call means.
    ///
    /// Only forwarders to [the heap](crate::types::HEAP) may differ. Each may name a different static.
    pub fn join(&mut self, more: Program) -> Result<(), String> {
        if !Types::new(self).has_own_heap() || !Types::new(&more).has_own_heap() {
            return Err("can't join programs with a custom `#[global_allocator]`".into());
        }
        // The resulting program is no longer the output of a single verdict.
        self.provenance = Default::default();
        add(&mut self.functions, more.functions, |name, a, b| {
            // One without a translation only says where in the text that is, and whatever reaches it is refused.
            a == b
                || HEAP_FORWARDERS.contains(&name)
                || a.body.is_err() && b.body.is_err() && same_signature(a, b)
        })?;
        add(&mut self.definitions, more.definitions, |_, a, b| a == b)?;
        add(&mut self.impls, more.impls, |_, a, b| a == b)?;
        add(&mut self.statics, more.statics, |_, a, b| a == b)?;
        add(&mut self.thread_locals, more.thread_locals, |_, a, b| {
            a == b
        })?;
        add(&mut self.shims, more.shims, |_, a, b| a == b)
    }
}

impl Interface {
    /// The public items of both, for the [program that has both](Program::join). One that both have has to be the same.
    pub fn join(&mut self, more: Interface) -> Result<(), String> {
        if self.drop_trait != more.drop_trait
            || self.fn_trait != more.fn_trait
            || self.fn_mut_trait != more.fn_mut_trait
        {
            return Err("the programs have other names for Drop, Fn or FnMut".into());
        }
        self.needs_64bit.extend(more.needs_64bit);
        self.private_owns.extend(more.private_owns);
        self.needs_64bit.sort();
        self.needs_64bit.dedup();
        add(&mut self.declared, more.declared, |_, a, b| a == b)?;
        add(&mut self.targets, more.targets, |_, a, b| a == b)?;
        add(&mut self.functions, more.functions, |_, a, b| a == b)?;
        add(&mut self.imports, more.imports, |_, a, b| a == b)?;
        add(&mut self.types, more.types, |_, a, b| a == b)?;
        for it in more.impls {
            if let Some(existing) = self.impls.iter().find(|existing| {
                (existing.trait_name == it.trait_name
                    || is_conversion(&existing.trait_name) && is_conversion(&it.trait_name))
                    && existing.arguments == it.arguments
                    && existing.ty == it.ty
            }) {
                if existing != &it {
                    return Err(format!(
                        "the programs have conflicting {} implementations for {:?}",
                        it.trait_name, it.ty
                    ));
                }
            } else {
                self.impls.push(it);
            }
        }
        Ok(())
    }
}
