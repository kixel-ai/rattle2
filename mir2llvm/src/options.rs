//! How to translate, by what each kind of target can have.

use crate::processor::{Arm64Feature, Features, Processor, Wasm32Feature, X64Feature};
use crate::target::{Machine, NativeTarget, Target};

/// What Rattle proved that LLVM can't see, by kind. All are off by default, and each rule says beside itself why it holds. Only a
/// [`ProvenProgram`](crate::ProvenProgram) is translated with one.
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
    pub const NONE: Facts = Facts {
        wraps: false,
        casts: false,
        values: false,
    };
    pub const ALL: Facts = Facts {
        wraps: true,
        casts: true,
        values: true,
    };
}

/// How to translate for a target of 64 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeOptions {
    /// The target, and the processor that code for it may count on.
    pub machine: Machine,
    pub facts: Facts,
    /// Has the program test each fact that is on, and stop at one that doesn't hold, in place of telling LLVM.
    pub is_checked: bool,
    /// Has AddressSanitizer look at each access. `opt` needs its pass for that.
    pub is_sanitized: bool,
    /// Writes what debuggers and crash reports ask for, and the tables that go up the stack where a system needs them. The code is the
    /// same.
    pub has_debug: bool,
    /// Lists in [`Module::scalarized`](crate::Module::scalarized) each vector operation that goes lane by lane. The code is the same.
    pub has_simd_report: bool,
}

impl NativeOptions {
    /// For the least processor of a target, with all else off.
    pub fn new(machine: impl Into<Machine>) -> Self {
        NativeOptions {
            machine: machine.into(),
            facts: Facts::NONE,
            is_checked: false,
            is_sanitized: false,
            has_debug: false,
            has_simd_report: false,
        }
    }

    pub fn target(&self) -> NativeTarget {
        self.machine.target()
    }
}

/// How to translate for WebAssembly. What a proof says holds for 64 bits, so there are no facts here, and the program tests each strict
/// operator itself. It has no debug information and no AddressSanitizer either.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wasm32Options {
    pub features: Features<Wasm32Feature>,
    /// Has LLVM make each function small before it makes it fast.
    pub is_small: bool,
    /// Has LLVM put a function that asks for it into its callers also where `is_small` would leave that to LLVM. The runtime's helpers
    /// are smaller so: the word loads of `compare` go into its loop, in place of a call for every eight bytes.
    pub keeps_inline_always: bool,
    /// Lists in [`Module::scalarized`](crate::Module::scalarized) each vector operation that goes lane by lane. The code is the same.
    pub has_simd_report: bool,
}

/// How to translate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Options {
    Native(NativeOptions),
    Wasm32(Wasm32Options),
}

impl From<NativeOptions> for Options {
    fn from(it: NativeOptions) -> Self {
        Options::Native(it)
    }
}

impl From<Wasm32Options> for Options {
    fn from(it: Wasm32Options) -> Self {
        Options::Wasm32(it)
    }
}

impl From<&NativeOptions> for Options {
    fn from(it: &NativeOptions) -> Self {
        Options::Native(*it)
    }
}

impl From<&Wasm32Options> for Options {
    fn from(it: &Wasm32Options) -> Self {
        Options::Wasm32(*it)
    }
}

impl From<&Options> for Options {
    fn from(it: &Options) -> Self {
        *it
    }
}

impl Options {
    /// For the least processor of a target, with all else off.
    pub fn new(target: impl Into<Target>) -> Self {
        match target.into() {
            Target::Native(it) => Options::Native(NativeOptions::new(it)),
            Target::Wasm32 => Options::Wasm32(Wasm32Options::default()),
        }
    }

    pub fn target(&self) -> Target {
        match self {
            Options::Native(it) => Target::Native(it.target()),
            Options::Wasm32(_) => Target::Wasm32,
        }
    }

    fn native(&self) -> Option<&NativeOptions> {
        match self {
            Options::Native(it) => Some(it),
            Options::Wasm32(_) => None,
        }
    }

    /// What `target-cpu` is in LLVM's text, or nothing.
    pub fn cpu(&self) -> &'static str {
        self.native().map_or("", |it| it.machine.processor().name())
    }

    /// What `target-features` is in LLVM's text, or nothing.
    pub fn features(&self) -> String {
        match self {
            Options::Native(it) => it.machine.processor().features(),
            Options::Wasm32(it) => it.features.names(),
        }
    }

    pub(crate) fn facts(&self) -> Facts {
        self.native().map_or(Facts::NONE, |it| it.facts)
    }

    pub(crate) fn is_checked(&self) -> bool {
        self.native().is_some_and(|it| it.is_checked)
    }

    pub(crate) fn is_sanitized(&self) -> bool {
        self.native().is_some_and(|it| it.is_sanitized)
    }

    pub(crate) fn has_debug(&self) -> bool {
        self.native().is_some_and(|it| it.has_debug)
    }

    pub(crate) fn has_simd_report(&self) -> bool {
        match self {
            Options::Native(it) => it.has_simd_report,
            Options::Wasm32(it) => it.has_simd_report,
        }
    }

    pub(crate) fn is_small(&self) -> bool {
        matches!(self, Options::Wasm32(it) if it.is_small)
    }

    /// Whether a function that asks to always go inline does.
    pub(crate) fn inlines_always(&self) -> bool {
        match self {
            Options::Native(_) => true,
            Options::Wasm32(it) => !it.is_small || it.keeps_inline_always,
        }
    }

    /// Whether the program itself tests what a proof says of an operator, and traps where that doesn't hold.
    pub(crate) fn is_guarded(&self) -> bool {
        matches!(self, Options::Wasm32(_))
    }

    fn has_x64(&self, feature: X64Feature) -> bool {
        self.native().is_some_and(
            |it| matches!(it.machine.processor(), Processor::X64(_, own) if own.has(feature)),
        )
    }

    fn has_arm64(&self, feature: Arm64Feature) -> bool {
        self.native().is_some_and(
            |it| matches!(it.machine.processor(), Processor::Arm64(_, own) if own.has(feature)),
        )
    }

    /// Whether code may have x86-64's `pshufb`.
    pub(crate) fn has_ssse3(&self) -> bool {
        self.has_x64(X64Feature::Ssse3)
    }

    /// Whether code may have x86-64's `pdep` and `pext`.
    pub(crate) fn has_bmi2(&self) -> bool {
        self.has_x64(X64Feature::Bmi2)
    }

    /// Whether there is an instruction for the product of two polynomials: x86-64's `pclmulqdq` or ARM64's `pmull`.
    pub(crate) fn has_carryless(&self) -> bool {
        self.has_x64(X64Feature::Pclmul) || self.has_arm64(Arm64Feature::Aes)
    }

    pub(crate) fn has_sha256(&self) -> bool {
        self.has_x64(X64Feature::Sha) || self.has_arm64(Arm64Feature::Sha2)
    }

    /// Whether code may have WebAssembly's `i8x16.swizzle`.
    pub(crate) fn has_simd128(&self) -> bool {
        matches!(self, Options::Wasm32(it) if it.features.has(Wasm32Feature::Simd128))
    }
}
