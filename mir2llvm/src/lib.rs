//! Translates the MIR that `rattle/mirtext` prints to LLVM's IR, as text. The pinned `opt` and `llc` make an object of it, which
//! `src/runtime.c` completes. It ships nothing: `README.md` says what it was tried for, and what came of it.
//!
//! Only tests check this. Rattle's proof ends at the MIR. It refuses what it has no rule for, and names it.
//!
//! A [`Binding`] names the functions that cross to C and from it, which take and give what C's own do on each target. What C calls
//! has to keep the function's `requires`, and what holds for each value of a type: a `bool` is 0 or 1, an enum has one of its
//! numbers, a float isn't a NaN, and a reference or a slice leads to what it says. A struct of ours without a `repr` or bytes is a
//! promise too, such as that this thread holds a lock: C passes nothing for it, and only its type says what has to be so.
//!
//! Each of the other exports, which only tests use, takes and gives a number, a `bool` or a pointer by value, and any other type by
//! the address of memory with the size and alignment that `rattle-ir` says. The address for the result comes first, and nothing else
//! may use that memory during the call.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

mod abi;
mod binding;
mod body;
mod code;
mod crossing;
mod debug;
mod emit;
mod form;
mod intrinsic;
pub mod library;
mod once;
pub mod system;
mod target;
pub mod tools;
mod value;
mod vector;

use rattle_ir::interface::Interface;
use rattle_ir::lines::Lines;
use rattle_ir::syntax::Program;
use rattle_ir::types::Types;
use std::collections::BTreeSet;

pub use binding::{AXIOMS, Binding};
pub use target::Target;

/// The C that a translation is linked with: allocation, `abort`, the futex and standard output. It includes only headers that come
/// with the compiler, so `clang` compiles it for each target.
pub const RUNTIME: &str = include_str!("runtime.c");

/// What LLVM calls for numbers of 128 bits, which a library has beside [`RUNTIME`] if it has such numbers.
pub const WIDE: &str = include_str!("wide.c");

/// What a shared library or a program for Windows has in place of Visual Studio's own library.
pub const WINDOWS: &str = include_str!("windows.c");

/// What Rattle proved that LLVM can't see, by kind. All are off by default, and each rule says beside itself why it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// `nuw` on a strict unsigned `add`, `sub` and `mul`, and `nsw` on a signed one.
    pub wraps: bool,
    /// `nuw`, `nsw` and `nneg` on a cast that never changes the number.
    pub casts: bool,
    /// `!range` and `!nonnull` on what is loaded, `llvm.assume` on divisors, and `unreachable`.
    pub values: bool,
}

impl Facts {
    pub const ALL: Facts = Facts {
        wraps: true,
        casts: true,
        values: true,
    };
}

/// A mistake that a test plants. A build without `planted` has none to make.
#[cfg(feature = "planted")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mistake {
    /// `<=` for `<`.
    LessOrEqual,
    /// Each field after the first is a byte further on.
    FieldOffset,
    /// A shuffle takes the neighbor of each lane.
    LaneOrder,
    /// `nsw` on an operator that wraps.
    SignedWrap,
    /// `exact` on a division that may have a remainder.
    ExactDivision,
    /// A tag's `!range` leaves out the last.
    ShortRange,
    /// `noalias` on each parameter that was a `&mut`, and on what the test names, whether or not they are the only way there.
    NoAlias,
    /// An element is the next one.
    Bounds,
    /// Nothing is freed.
    Leak,
    /// C passes a slice's length before its address.
    SwappedSlice,
    /// Values cross to C and back as another platform passes them.
    OtherRules,
    /// C's name of an export has a letter too many.
    WrongSymbol,
    /// A library shows all that it has.
    NotHidden,
    /// A library for Android is only for pages of 4 KiB.
    SmallPage,
    /// Debug information has the line after each.
    NextLine,
    /// Debug information has another file for each function.
    OtherFile,
    /// Debuggers call each parameter like the one after it.
    NextName,
}

/// How to translate.
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub target: Target,
    /// What LLVM calls the processor, such as `x86-64-v3`. It is the least of the target if this is empty.
    pub cpu: String,
    pub facts: Facts,
    /// Has the program test each fact that is on, and stop at one that doesn't hold, in place of telling LLVM.
    pub is_checked: bool,
    /// Has AddressSanitizer look at each access. `opt` needs its pass for that.
    pub is_sanitized: bool,
    /// Writes what debuggers and crash reports ask for, and the tables that go up the stack where a system needs them. The code is the
    /// same.
    pub has_debug: bool,
    #[cfg(feature = "planted")]
    pub mistake: Option<Mistake>,
}

/// The second, or the first in a build with `planted` where the options have that mistake.
macro_rules! planted {
    ($options:expr, $Mistake:ident $(if $condition:expr)? => $wrong:expr, $right:expr) => {{
        #[cfg(feature = "planted")]
        let is_planted = $options.mistake == Some($crate::Mistake::$Mistake) $(&& $condition)?;
        #[cfg(not(feature = "planted"))]
        let is_planted = {
            let _ = &$options;
            false
        };
        if is_planted { $wrong } else { $right }
    }};
}
use planted;

/// What to translate.
#[derive(Clone, Copy, Debug, Default)]
pub struct Request<'t> {
    /// The functions that cross to C and from it.
    pub binding: Option<&'t Binding>,
    /// More functions that become C's, by path, with the names that [`symbol`] gives. None may have a generic parameter.
    pub exports: &'t [String],
    /// The public items of the exports' crate, if it is at hand. MIR doesn't say that a parameter is a callback, or that C knows how
    /// a type is laid out.
    pub interface: Option<&'t Interface>,
    /// The crates that Rust's modules stand in for. There is no Rust here, so what reaches one is refused.
    pub stand_ins: &'t [String],
    /// Where the functions are written, for `has_debug`. Without it, a debugger sees only their names.
    pub lines: Option<&'t Lines>,
}

/// The name that C has for an export: `wire_simd::impl-Read::count` is `wire_simd_Read_count`.
pub fn symbol(path: &str) -> String {
    let own = |it: char| if it.is_ascii_alphanumeric() { it } else { '_' };
    path.replace("impl-", "")
        .replace("::", "_")
        .chars()
        .map(own)
        .collect()
}

/// Translates the exports, and all that they call, to one module.
pub fn translate(
    program: &Program,
    request: &Request,
    options: &Options,
) -> Result<String, String> {
    let mut symbols = BTreeSet::new();
    for path in request.exports {
        if !symbols.insert(symbol(path)) {
            return Err(format!("two exports are called {}", symbol(path)));
        }
    }
    if let Some(it) = request.binding {
        it.check(request.interface)?;
    }
    emit::emit(&mut Types::new(program), request, options)
}
