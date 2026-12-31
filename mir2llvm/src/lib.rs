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
pub mod hosted;
mod intrinsic;
mod libcall;
pub mod library;
pub mod node;
mod once;
mod options;
mod processor;
pub mod python;
mod shim;
pub mod system;
mod target;
#[allow(clippy::disallowed_methods, reason = "it is what the others call")]
pub mod tools;
pub mod units;
mod validity;
mod value;
mod vector;
pub mod web;
mod whole;
mod witness;

use rattle_ir::interface::Interface;
use rattle_ir::types::Types;
use rattle_lower::lines::Lines;
use std::collections::BTreeSet;
use std::fmt;
use std::num::NonZeroUsize;
use tools::Image;

pub use emit::{translate_text, typed_vertical_slice};
#[doc(hidden)]
pub use libcall::wide;
pub use options::{Facts, NativeOptions, Options, Wasm32Options};
pub use processor::{
    Arm64Cpu, Arm64Feature, Feature, Features, Processor, Wasm32Feature, X64Cpu, X64Feature,
};
pub use rattle_lower::binding::{AXIOMS, Binding, CheckedBinding};
pub use target::{Machine, NativeTarget, Target};
pub use witness::{Input, JoinedProof, ProvenProgram, UnprovedProgram};

/// How optimized code-generation units are combined.
///
/// ThinLTO is only used for optimized multi-unit builds. `None` keeps the
/// independent object path, which is useful for `-O0` and for diagnostics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lto {
    #[default]
    None,
    Thin,
}

impl Lto {
    /// ThinLTO for a build that can have it, and else none.
    pub(crate) fn fitting(level: u32, units: usize, options: &NativeOptions) -> Self {
        match level >= 2 && units > 1 && !options.is_sanitized {
            true => Lto::Thin,
            false => Lto::None,
        }
    }
}

/// The C that a translation is linked with: allocation, `abort`, the futex and standard output. It includes only headers that come
/// with the compiler, so `clang` compiles it for each target.
pub const RUNTIME: &str = include_str!("runtime.c");

/// What a shared library or a program for Windows has in place of Visual Studio's own library.
pub const WINDOWS: &str = include_str!("windows.c");

/// What [`translate`] writes. Only this crate makes one, as what compiles it goes by how it was translated.
#[derive(Clone, Debug)]
pub struct Module {
    /// LLVM's IR.
    pub text: String,
    /// Whether LLVM may call a function of the proven wide helper crate for it.
    pub needs_wide: bool,
    /// For `has_simd_report`, what goes lane by lane, by function and statement.
    pub scalarized: Vec<Scalarized>,
    meta: ModuleMeta,
}

impl Module {
    /// Refuses a module that was translated in another way than it is now compiled, or for another image. AddressSanitizer's pass
    /// skips each function that doesn't ask for it, so without this a build could look sanitized where none of ours is.
    pub(crate) fn check(&self, options: &NativeOptions, image: Image) -> Result<(), String> {
        let expected = ModuleMeta::new(options.into(), image);
        match self.meta.difference(&expected) {
            None => Ok(()),
            Some(it) => Err(format!(
                "a module that was translated for other options can't be compiled: {it}"
            )),
        }
    }
}

/// How a module was translated, which whoever compiles it has to agree with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ModuleMeta {
    options: Options,
    image: Image,
}

impl ModuleMeta {
    pub fn new(options: Options, image: Image) -> Self {
        Self { options, image }
    }

    /// The first thing that differs, but for `has_simd_report`, which changes no code.
    fn difference(&self, expected: &Self) -> Option<String> {
        let parts = |it: &Self| {
            let own = &it.options;
            [
                ("its target", own.target().name().to_string()),
                ("its processor", format!("`{}`", own.cpu())),
                ("its features", format!("`{}`", own.features())),
                ("`is_sanitized`", own.is_sanitized().to_string()),
                ("`is_checked`", own.is_checked().to_string()),
                ("`has_debug`", own.has_debug().to_string()),
                ("its facts", format!("{:?}", own.facts())),
                ("its image", format!("{:?}", it.image)),
            ]
        };
        let mut all = parts(self).into_iter().zip(parts(expected));
        all.find(|(own, other)| own != other)
            .map(|((what, own), (_, other))| format!("{what} is {own}, and not {other}"))
    }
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
    /// The functions that cross to C and from it, checked against this program and the axioms of its imports.
    pub binding: Option<&'t CheckedBinding>,
    /// More functions that become C's, by path, with the names that [`symbol`] gives. None may have a generic parameter.
    pub exports: &'t [String],
    /// The public items of the exports' crate, if it is at hand. MIR doesn't say that a parameter is a callback, or that C knows how
    /// a type is laid out.
    pub interface: Option<&'t Interface>,
    /// The crates that Rust's modules stand in for. There is no Rust here, so what reaches one is refused.
    pub stand_ins: &'t [String],
    /// The crates whose bodies are only for proofs, as [`model_only`](rattle_lower::library::config::model_only) finds them. What
    /// reaches one is refused.
    pub model_only: &'t [String],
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
pub fn translate<'p>(
    program: impl Into<Input<'p>>,
    request: &Request,
    options: impl Into<Options>,
) -> Result<Module, String> {
    let (program, options) = (program.into(), options.into());
    check(program, request, &options, None)?;
    emit::emit(Types::new(program.program()), request, &options, None)
}

/// The same as this many modules, which [`units::objects`] compiles at once. All of them have to be linked together, along with
/// [`RUNTIME`], and the helpers if one of them [needs](Module::needs_wide) those.
///
/// It is for a whole program that is too large for one. In a small one, LLVM makes better code of what [`translate`] gives. Nothing
/// links several modules of ours for wasm32, so it takes none of its options.
pub fn translate_units<'p>(
    program: impl Into<Input<'p>>,
    request: &Request,
    options: &NativeOptions,
    count: NonZeroUsize,
) -> Result<Vec<Module>, String> {
    let (program, options) = (program.into(), options.into());
    check(program, request, &options, None)?;
    units::emit(Types::new(program.program()), request, &options, count)
}

/// Whether the runtime, an addon or an extension has something of this name. What `runtime.c` and `hosted.h` say is the list.
fn is_of_runtime(name: &str) -> bool {
    let is_own = |it: char| it.is_ascii_alphanumeric() || it == '_';
    let mut words = [RUNTIME, hosted::HEADER]
        .into_iter()
        .flat_map(|it| it.split(|it| !is_own(it)));
    let is_generated = ["mir2llvm_node_", "mir2llvm_py_"].map(|it| name.starts_with(it));
    is_generated.contains(&true) || name.starts_with("mir2llvm_") && words.any(|it| it == name)
}

/// Refuses facts that no proof stands behind, and two things that would have one name in the object.
fn check(
    program: Input,
    request: &Request,
    options: &Options,
    main: Option<&str>,
) -> Result<(), String> {
    if options.facts() != Facts::NONE && matches!(program, Input::Unproved(_)) {
        return Err("LLVM is told a fact only of a program whose proof is at hand".into());
    }
    if options.target().is_wasm() && request.binding.is_some() {
        return Err("wasm32 cannot take a binding of C's".into());
    }
    if let Some(it) = request.binding {
        it.check(request.interface)?;
    }
    let mut symbols = BTreeSet::new();
    let mut add = |name: String| match symbols.insert(name.clone()) {
        true => Ok(()),
        false => Err(format!("two functions of C's are called {name}")),
    };
    let declared = emit::declared(main.is_some());
    for name in declared.iter().chain(main.is_some().then_some(&"main")) {
        add((*name).to_string())?;
    }
    let bound = request.binding.iter().flat_map(|it| it.exports.values());
    let exports = request.exports.iter().map(|it| symbol(it));
    for name in exports.chain(bound.cloned()) {
        if is_of_runtime(&name) || libcall::is_reserved(&name) {
            return Err(format!("the name {name} of an export is for the runtime"));
        }
        add(name)?;
    }
    let imports = request.binding.iter().flat_map(|it| it.imports.values());
    for name in imports.filter(|it| *it != rattle_lower::binding::CALLED) {
        add(name.clone())?;
    }
    let shims = program.program().shims.values();
    // Several functions may go to one of Rust's.
    let shims: BTreeSet<&String> = shims.map(|it| &it.symbol).collect();
    shims.into_iter().try_for_each(|it| add(it.clone()))
}

#[cfg(test)]
mod test;
