//! Whether a type can change through a `&`, by the MIR of all that it owns. One that can't is `RefUnwindSafe` in Rust: whoever
//! catches a panic between two calls that borrow it finds it as it was.
//!
//! Only tests check this. MIR has no more than an address for a reference, a `NonNull` or a function, so whatever has one is
//! taken to change, but for the [library's containers](CONTAINERS), whose arguments say what is there.

use crate::interface::Interface;
use crate::types::{Id, Type, Types};
use std::collections::HashMap;

/// The library's types that own or borrow what their pointer leads to, and have no cell of their own. Those made of these, such as
/// `String`, `VecDeque`, `BTreeSet` and `HashSet`, need no rule, as their fields say it.
const CONTAINERS: [&str; 8] = [
    "alloc::boxed::Box",
    "alloc::vec::Vec",
    "alloc::vec::block::Slots",
    "core::marker::PhantomData",
    "core::slice::MutSlice",
    "core::slice::RefSlice",
    "std::collections::btree_map::BTreeMap",
    "std::collections::hash_map::map::HashMap",
];

/// The library's types that change through a `&`, or share what may. `Cell`, `Mutex`, the atomics and the like have the first in
/// them. The others are only addresses, which are refused too, but this doesn't rely on how the library makes them.
const CHANGING: [&str; 8] = [
    "core::cell::UnsafeCell",
    "std::rc::Rc",
    "std::sync::arc::Arc",
    "core::object::RefDyn",
    "core::object::MutDyn",
    "alloc::object::BoxDyn",
    "core::object::PinDyn",
    "alloc::pin::object::PinBoxDyn",
];

/// The types of one program, and what was found of each.
pub struct RefUnwindSafety<'p> {
    interface: &'p Interface,
    found: HashMap<Id, bool>,
}

impl<'p> RefUnwindSafety<'p> {
    pub fn new(interface: &'p Interface) -> Self {
        Self {
            interface,
            found: HashMap::new(),
        }
    }

    /// Whether nothing that the type owns can change through a `&`. It is `false` for whatever can't be known: a type that holds
    /// itself, isn't in the program or nests without end.
    pub fn holds(&mut self, types: &mut Types<'_>, id: Id) -> bool {
        if let Some(&it) = self.found.get(&id) {
            return it;
        }
        // One that holds itself finds this.
        self.found.insert(id, false);
        let holds = !types.nests_too_deeply(id) && self.find(types, id);
        self.found.insert(id, holds);
        holds
    }

    fn find(&mut self, types: &mut Types<'_>, id: Id) -> bool {
        let parts = match types.get(id).clone() {
            Type::Unit
            | Type::Bool
            | Type::Usize
            | Type::Isize
            | Type::Int(_)
            | Type::Float(_)
            | Type::MaybeNan(_)
            | Type::Simd(..) => return true,
            // As arguments, these are only for the compiler, and no value has them.
            Type::Const(_) | Type::Witness(..) => return true,
            Type::RawPointer | Type::NonNull => return false,
            Type::Array(inner, _) | Type::MaybeUninit(inner) => vec![inner],
            Type::Named(path, arguments) if CONTAINERS.contains(&&*path) => arguments,
            Type::Named(path, arguments) => {
                let shape = self.interface.types.get(&path);
                // What its own `Owns` says of a number could be that it leads somewhere.
                if CHANGING.contains(&&*path)
                    || shape.is_some_and(|it| it.has_owns)
                    || self.interface.private_owns.contains(&path)
                {
                    return false;
                }
                match types.variants(&path, &arguments) {
                    Ok(variants) => variants.concat(),
                    Err(_) => return false,
                }
            }
        };
        parts.into_iter().all(|it| self.holds(types, it))
    }
}
