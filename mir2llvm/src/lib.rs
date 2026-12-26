//! Translates the MIR of a crate's package to LLVM's IR, as text. The pinned `opt` and `llc` make an object of it, which
//! `src/runtime.c` completes. It ships nothing: `docs/mir2llvm.md` says what it was tried for, and what came of it.
//!
//! Only tests check this. Rattle's proof ends at the MIR. It refuses what it has no rule for, and names it.
//!
//! A [`Binding`] names the functions that cross to C and from it, which take and give what C's own do on each target. What C calls
//! has to keep the function's `requires`, and what holds for each value of a type: a `bool` is 0 or 1, an enum has one of its
//! numbers, and a reference or a slice leads to what it says. A float may be any NaN: only what a `strict` operator gives never is
//! one, and that is a goal of the proof, which a `requires` may lean on. A struct of ours without a `repr` or bytes is a promise too,
//! such as that this thread holds a lock: C passes nothing for it, and only its type says what has to be so.
//!
//! Each thread that calls in has to have the floating-point environment that C starts with: it rounds to the nearest, a half to even,
//! and neither flushes a subnormal result to zero (FTZ) nor takes a subnormal operand as zero (DAZ). LLVM assumes that of all
//! arithmetic, and Rattle proves its floats for it. Nothing here looks, so in another one a result may differ from the proven one.
//! Only rounding to a whole number, a half to even, never depends on how the thread rounds.
//!
//! Each of the other exports, which only tests use, takes and gives a number, a `bool` or a pointer by value, and any other type by
//! the address of memory with the size and alignment that `rattle-ir` says. The address for the result comes first, and nothing else
//! may use that memory during the call.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

mod abi;
mod body;
mod code;
mod crossing;
mod debug;
mod emit;
mod entering;
mod form;
mod intrinsic;
pub mod library;
mod once;
pub mod python;
pub mod system;
mod target;
pub mod tools;
mod value;
mod vector;

use rattle_ir::interface::Interface;
use rattle_ir::syntax::Program;
use rattle_ir::types::Types;
use rattle_lower::lines::Lines;
use std::collections::BTreeSet;
use std::fmt;

pub use rattle_lower::binding::{AXIOMS, Binding};
pub use target::Target;

/// The C that a translation is linked with: allocation, `abort`, the futex and standard output. It includes only headers that come
/// with the compiler, so `clang` compiles it for each target.
pub const RUNTIME: &str = include_str!("runtime.c");

/// What LLVM calls for numbers of 128 bits, and for a half that goes to the even number where a processor has no instruction. A
/// library has it beside [`RUNTIME`] if [`Module::needs_wide`].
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

/// How to translate.
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub target: Target,
    /// What LLVM calls the processor, such as `x86-64-v3`. It is the least of the target if this is empty.
    pub cpu: String,
    /// What the processor has besides, or lacks, as LLVM writes it: `+ssse3,-avx`.
    pub features: String,
    pub facts: Facts,
    /// Has the program test each fact that is on, and stop at one that doesn't hold, in place of telling LLVM.
    pub is_checked: bool,
    /// Has AddressSanitizer look at each access. `opt` needs its pass for that.
    pub is_sanitized: bool,
    /// Writes what debuggers and crash reports ask for, and the tables that go up the stack where a system needs them. The code is the
    /// same.
    pub has_debug: bool,
    /// Lists in [`Module::scalarized`] each vector operation that goes lane by lane. The code is the same.
    pub has_simd_report: bool,
}

/// What [`translate`] writes.
#[derive(Clone, Debug)]
pub struct Module {
    /// LLVM's IR.
    pub text: String,
    /// Whether LLVM may call a function of [`WIDE`] for it.
    pub needs_wide: bool,
    /// For `has_simd_report`, what goes lane by lane, by function and statement.
    pub scalarized: Vec<Scalarized>,
}

/// A vector operation of MIR that became an instruction for each lane. What LLVM itself splits later isn't known here.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Scalarized {
    /// The function's path in MIR, with its generic arguments.
    pub function: String,
    /// The statement's number there, as [`rattle_ir::marks::numbers`] counts them.
    pub statement: Option<usize>,
    /// The file and the line of the source, if [`Request::lines`] has them.
    pub line: Option<(String, usize)>,
    /// What MIR calls it, with its operator and mode.
    pub operation: String,
    /// The type of a lane, and how many there are.
    pub lane: String,
    pub count: u64,
    pub why: String,
}

impl fmt::Display for Scalarized {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.function)?;
        if let Some(it) = self.statement {
            write!(f, " statement {it}")?;
        }
        if let Some((file, line)) = &self.line {
            write!(f, " ({file}:{line})")?;
        }
        write!(
            f,
            ": {} of {} x {}: {}",
            self.operation, self.count, self.lane, self.why
        )
    }
}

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
    /// Where the functions are written, for `has_debug` and `has_simd_report`. Without it, a debugger sees only their names.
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
) -> Result<Module, String> {
    options.check()?;
    let mut symbols = BTreeSet::new();
    for path in request.exports {
        if !symbols.insert(symbol(path)) {
            return Err(format!("two exports are called {}", symbol(path)));
        }
    }
    if let Some(it) = request.binding {
        it.check(request.interface)?;
    }
    emit::emit(Types::new(program), request, options)
}
