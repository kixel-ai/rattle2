//! Finds the destructors that do nothing but free memory, which the garbage collector does by itself.
//!
//! No other optimizer can leave these out: they do write to what they drop, such as the length of a `Vec`. MIR never reads that
//! again. It is a rule for this target, so a passed proof of the MIR says nothing of it.

use crate::emit::{Emitter, Instance};
use rattle_ir::syntax::{Callee, Intrinsic, Rvalue, Statement};
use std::collections::HashSet;

/// The library's own `Drop`s of what owns its memory alone. An `Arc` isn't one, whose count others can read, and neither is
/// anything that lends, such as an entry of a map.
const OWNERS: [&str; 17] = [
    "alloc::boxed::slice::impl-Drop-for-BoxSlice-T::drop",
    "alloc::vec::block::impl-Drop-for-Slots-T::drop",
    "alloc::vec::impl-Drop-for-Vec-T-A::drop",
    "alloc::vec::into_iter::impl-Drop-for-IntoIter-T-A::drop",
    "core::array::iter::impl-Drop-for-IntoIter-T-N::drop",
    "core::ops::impl-Drop-for-A-B::drop",
    "core::ops::impl-Drop-for-A-B-C::drop",
    "core::ops::impl-Drop-for-T::drop",
    "core::ops::impl-Drop-for-T-N::drop",
    "core::slot::impl-Drop-for-Slot-T::drop",
    "std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop",
    "std::collections::btree_map::impl-Drop-for-BTreeMap-K-V::drop",
    "std::collections::btree_map::node::impl-Drop-for-Node-K-V::drop",
    "std::collections::btree_map::raw::impl-Drop-for-RawMap-K-V::drop",
    "std::collections::btree_map::row::impl-Drop-for-Row-K-V::drop",
    "std::collections::btree_map::sorted::impl-Drop-for-Sorted-K-V::drop",
    "std::collections::btree_set::impl-Drop-for-BTreeSet-K::drop",
];

/// What those call besides.
const LIBRARY: [&str; 5] = [
    "alloc::",
    "core::",
    "global::extern-deallocate",
    "heap::",
    "std::collections::btree_map::",
];

fn is_drop(path: &str) -> bool {
    path.ends_with("::drop") && path.contains("impl-Drop")
}

/// Whether this is a drop of what the compiler wrote it for, or of one of the owners.
fn is_known(path: &str) -> bool {
    match is_drop(path) {
        true => path.ends_with("::impl-Drop::drop") || OWNERS.contains(&path),
        false => LIBRARY.iter().any(|it| path.starts_with(it)),
    }
}

/// The calls in these statements, unless one of them does more than to change memory.
fn calls<'s>(statements: &'s [Statement], found: &mut Vec<&'s Callee>) -> bool {
    statements.iter().all(|it| match it {
        Statement::Call(_, callee, _) => {
            found.push(callee);
            true
        }
        Statement::Assign(_, Rvalue::Intrinsic(it, ..)) => matches!(
            it,
            Intrinsic::OverflowingAdd
                | Intrinsic::OverflowingSub
                | Intrinsic::OverflowingMul
                | Intrinsic::Select
                | Intrinsic::Repeat
                | Intrinsic::Transmute
                | Intrinsic::Addr
                | Intrinsic::WithAddr
                | Intrinsic::Offset
                | Intrinsic::Distance
        ),
        Statement::Assign(..)
        | Statement::Store(..)
        | Statement::Bulk(..)
        | Statement::ReadConstant(..)
        | Statement::Exit(_)
        | Statement::Return(_)
        // The program is proved to reach none.
        | Statement::Abort
        | Statement::Unreachable => true,
        Statement::Storage(_, _, body) | Statement::Block(body) | Statement::Loop(body) => {
            calls(body, found)
        }
        Statement::Cond(_, a, b) => calls(a, found) && calls(b, found),
        Statement::Switch(_, arms, rest) => {
            arms.iter().all(|it| calls(&it.1, found)) && calls(rest, found)
        }
        Statement::Vector(..) | Statement::WithWitness(_) => false,
    })
}

impl Emitter<'_, '_> {
    /// Whether all that a function does is to free what it drops.
    pub fn only_frees(&mut self, instance: &Instance) -> bool {
        if !self.is_optimized || !is_drop(&instance.0) {
            return false;
        }
        if let Some(&it) = self.frees.get(instance) {
            return it;
        }
        let mut seen = HashSet::from([instance.clone()]);
        let mut open = vec![instance.clone()];
        let mut is_so = true;
        while let Some(it) = open.pop() {
            match self.calls_of(&it) {
                Some(all) => open.extend(all.into_iter().filter(|it| seen.insert(it.clone()))),
                None => {
                    is_so = false;
                    break;
                }
            }
        }
        self.frees.insert(instance.clone(), is_so);
        is_so
    }

    fn calls_of(&mut self, (path, arguments): &Instance) -> Option<Vec<Instance>> {
        if !is_known(path) {
            return None;
        }
        if path.starts_with(rattle_ir::types::HEAP) {
            return Some(Vec::new());
        }
        let function = self.function_of(path).ok()?;
        let environment = self
            .types
            .instantiate(&function.generics, arguments, 0)
            .ok()?;
        let mut found = Vec::new();
        if !calls(function.body.as_ref().ok()?, &mut found) {
            return None;
        }
        let all = found
            .into_iter()
            .map(|it| self.callee(it, &environment).ok());
        all.collect()
    }
}
