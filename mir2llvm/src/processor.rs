//! What a processor has, by type and for each architecture. The attributes in LLVM's text, the instructions that we write and what
//! `wasm-opt` may use all come from here, so none of them can say something else than another.
//!
//! Only names on these lists are taken. What LLVM doesn't know it only warns of, and what we don't know would be a guess: a processor
//! that we take for a newer one gets an instruction that it stops at. The job `processors` of `just llvm gate` compares the lists with LLVM's own.

use std::fmt;
use std::marker::PhantomData;

type Result<T> = std::result::Result<T, String>;

/// Something that a processor of one architecture may have or lack. What every one of our targets has isn't here, such as `sse2` and
/// `neon`, as nothing can take that away.
pub trait Feature: Copy + fmt::Debug + Eq + 'static {
    /// What messages call the architecture.
    const ARCHITECTURE: &'static str;
    /// All of them. A feature is after those that it needs.
    const ALL: &'static [Self];
    /// What LLVM calls it.
    fn name(self) -> &'static str;
    /// What LLVM takes a processor with this one to have too.
    fn needs(self) -> &'static [Self];
    /// Other names on a command line, which can stand for several.
    fn alias(name: &str) -> &'static [Self];
}

/// A set of features. It has all that each of them needs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Features<F> {
    bits: u32,
    of: PhantomData<F>,
}

impl<F: Feature> Default for Features<F> {
    fn default() -> Self {
        Self {
            bits: 0,
            of: PhantomData,
        }
    }
}

impl<F: Feature> fmt::Debug for Features<F> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl<F: Feature> Features<F> {
    fn bit(it: F) -> u32 {
        F::ALL
            .iter()
            .position(|own| *own == it)
            .map_or(0, |at| 1 << at)
    }

    /// The place of each in [`Feature::ALL`], as a bit.
    pub(crate) fn bits(self) -> u32 {
        self.bits
    }

    pub fn has(self, it: F) -> bool {
        self.bits & Self::bit(it) != 0
    }

    pub fn iter(self) -> impl Iterator<Item = F> {
        F::ALL.iter().copied().filter(move |it| self.has(*it))
    }

    /// With this one, and all that it needs.
    #[must_use]
    pub fn with(mut self, it: F) -> Self {
        self.bits |= Self::bit(it);
        it.needs().iter().fold(self, |all, own| all.with(*own))
    }

    /// Without this one, and all that need it.
    #[must_use]
    pub fn without(mut self, it: F) -> Self {
        self.bits &= !Self::bit(it);
        let users = self.iter().filter(|own| own.needs().contains(&it));
        users.fold(self, |all, own| all.without(own))
    }

    /// Changes the set by a list such as `+ssse3,-avx`, of which the last that says something of a feature counts.
    pub fn parse(self, list: &str) -> Result<Self> {
        if list.is_empty() {
            return Ok(self);
        }
        list.split(',').try_fold(self, |all, flag| {
            let (is_on, name) = match (flag.strip_prefix('+'), flag.strip_prefix('-')) {
                (Some(it), _) => (true, it),
                (_, Some(it)) => (false, it),
                _ => return Err(format!("a feature is `+NAME` or `-NAME`, and not `{flag}`")),
            };
            let own = F::ALL.iter().position(|it| it.name() == name);
            let named = own.map_or(F::alias(name), |at| &F::ALL[at..=at]);
            if named.is_empty() {
                let known: Vec<&str> = F::ALL.iter().map(|it| it.name()).collect();
                return Err(format!(
                    "{} has no optional feature `{name}` here, but {}",
                    F::ARCHITECTURE,
                    known.join(", ")
                ));
            }
            Ok(named.iter().fold(all, |all, it| match is_on {
                true => all.with(*it),
                false => all.without(*it),
            }))
        })
    }

    /// What LLVM has to be told, if it knows already that the processor has `known`. What another feature on the list brings or takes
    /// away isn't on it.
    fn text(self, known: Self) -> String {
        let bits = |bits| Self {
            bits,
            of: PhantomData,
        };
        let added = bits(self.bits & !known.bits);
        let lost = bits(known.bits & !self.bits);
        let is_needed = |it: F| {
            !added
                .iter()
                .any(|own| own != it && Self::default().with(own).has(it))
        };
        let is_lost = |it: F| {
            !lost
                .iter()
                .any(|own| own != it && Self::default().with(it).has(own))
        };
        let added = added.iter().filter(|it| is_needed(*it));
        let added = added.map(|it| format!("+{}", it.name()));
        let lost = lost.iter().filter(|it| is_lost(*it));
        let lost = lost.map(|it| format!("-{}", it.name()));
        added.chain(lost).collect::<Vec<_>>().join(",")
    }
}

/// Declares the features of an architecture, each with LLVM's name for it and what it needs.
macro_rules! features {
    ($(#[$about:meta])* $ty:ident, $architecture:literal, { $($name:ident = $text:literal needs [$($needs:ident),*]),+ $(,)? },
        { $($alias:literal => [$($of:ident),+]),* $(,)? }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $ty { $($name),+ }

        impl Feature for $ty {
            const ARCHITECTURE: &'static str = $architecture;
            const ALL: &'static [Self] = &[$(Self::$name),+];

            fn name(self) -> &'static str {
                match self { $(Self::$name => $text),+ }
            }

            fn needs(self) -> &'static [Self] {
                match self { $(Self::$name => &[$(Self::$needs),*]),+ }
            }

            fn alias(name: &str) -> &'static [Self] {
                match name {
                    $($alias => &[$(Self::$of),+],)*
                    _ => &[],
                }
            }
        }
    };
}

features!(
    /// What x86-64 processors have besides `sse2`.
    X64Feature, "x86-64", {
        Sse3 = "sse3" needs [],
        Ssse3 = "ssse3" needs [Sse3],
        Sse41 = "sse4.1" needs [Ssse3],
        Sse42 = "sse4.2" needs [Sse41],
        Popcnt = "popcnt" needs [],
        Lzcnt = "lzcnt" needs [],
        Movbe = "movbe" needs [],
        Bmi = "bmi" needs [],
        Bmi2 = "bmi2" needs [],
        Pclmul = "pclmul" needs [],
        Aes = "aes" needs [],
        Sha = "sha" needs [],
        Avx = "avx" needs [Sse42],
        F16c = "f16c" needs [Avx],
        Fma = "fma" needs [Avx],
        Avx2 = "avx2" needs [Avx],
    },
    { "pclmulqdq" => [Pclmul] }
);

features!(
    /// What ARM64 processors have besides `neon`. LLVM has `pmull` as a part of `aes`.
    Arm64Feature, "ARM64", {
        Aes = "aes" needs [],
        Sha2 = "sha2" needs [],
    },
    { "pmull" => [Aes], "crypto" => [Aes, Sha2] }
);

features!(
    /// What an engine for WebAssembly may lack. There are no threads, as our runtime for it has none.
    Wasm32Feature, "wasm32", {
        Simd128 = "simd128" needs [],
    },
    {}
);

/// Declares the processors of an architecture, each with LLVM's name for it and what it has.
macro_rules! processors {
    ($(#[$about:meta])* $ty:ident, $feature:ident, { $($name:ident = $text:literal has [$($has:ident),*]),+ $(,)? }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum $ty {
            /// The least that a target asks for. LLVM's text then names none.
            #[default]
            Baseline,
            $($name),+
        }

        impl $ty {
            /// All but the baseline.
            pub const ALL: &'static [Self] = &[$(Self::$name),+];

            /// What LLVM calls it, which is empty for the baseline.
            pub fn name(self) -> &'static str {
                match self { Self::Baseline => "", $(Self::$name => $text),+ }
            }

            /// The one that LLVM calls so.
            pub fn named(name: &str) -> Result<Self> {
                let mut all = [Self::Baseline].into_iter().chain(Self::ALL.iter().copied());
                all.find(|it| it.name() == name).ok_or_else(|| {
                    let known: Vec<&str> = Self::ALL.iter().map(|it| it.name()).collect();
                    format!(
                        "no {} processor is called `{name}` here, but {}",
                        $feature::ARCHITECTURE,
                        known.join(", ")
                    )
                })
            }

            pub fn features(self) -> Features<$feature> {
                let all: &[$feature] = match self {
                    Self::Baseline => &[],
                    $(Self::$name => &[$($feature::$has),*]),+
                };
                all.iter().fold(Features::default(), |all, it| all.with(*it))
            }
        }
    };
}

processors!(
    /// The x86-64 processors that code can be for.
    X64Cpu, X64Feature, {
        X86_64 = "x86-64" has [],
        X86_64V2 = "x86-64-v2" has [Sse42, Popcnt],
        X86_64V3 = "x86-64-v3" has [Popcnt, Lzcnt, Movbe, Bmi, Bmi2, F16c, Fma, Avx2],
        X86_64V4 = "x86-64-v4" has [Popcnt, Lzcnt, Movbe, Bmi, Bmi2, F16c, Fma, Avx2],
        Nocona = "nocona" has [Sse3],
        Core2 = "core2" has [Ssse3],
        Haswell = "haswell" has [Popcnt, Lzcnt, Movbe, Bmi, Bmi2, Pclmul, F16c, Fma, Avx2],
        Skylake = "skylake" has [Popcnt, Lzcnt, Movbe, Bmi, Bmi2, Pclmul, Aes, F16c, Fma, Avx2],
        Znver4 = "znver4" has [Popcnt, Lzcnt, Movbe, Bmi, Bmi2, Pclmul, Aes, Sha, F16c, Fma, Avx2],
    }
);

processors!(
    /// The ARM64 processors that code can be for.
    Arm64Cpu, Arm64Feature, {
        Generic = "generic" has [],
        AppleM1 = "apple-m1" has [Aes, Sha2],
        NeoverseN1 = "neoverse-n1" has [Aes, Sha2],
    }
);

/// A processor of 64 bits, and all the features that code for it may use, which can be more or less than the processor's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Processor {
    X64(X64Cpu, Features<X64Feature>),
    Arm64(Arm64Cpu, Features<Arm64Feature>),
}

impl Processor {
    /// What `target-cpu` is in LLVM's text, or nothing.
    pub fn name(self) -> &'static str {
        match self {
            Processor::X64(cpu, _) => cpu.name(),
            Processor::Arm64(cpu, _) => cpu.name(),
        }
    }

    /// What `target-features` is in LLVM's text: how this differs from what LLVM knows of the processor.
    pub fn features(self) -> String {
        match self {
            Processor::X64(cpu, own) => own.text(cpu.features()),
            Processor::Arm64(cpu, own) => own.text(cpu.features()),
        }
    }

    /// The least processor of the architecture, with the same features on our lists. LLVM takes a named one to have more than those,
    /// such as AVX-512 or LSE, which no test at a program's start could know of.
    #[must_use]
    pub fn over_baseline(self) -> Self {
        match self {
            Processor::X64(_, own) => Processor::X64(X64Cpu::Baseline, own),
            Processor::Arm64(_, own) => Processor::Arm64(Arm64Cpu::Baseline, own),
        }
    }

    /// The features as bits, each at its place in [`Feature::ALL`].
    pub(crate) fn bits(self) -> u32 {
        match self {
            Processor::X64(_, own) => own.bits(),
            Processor::Arm64(_, own) => own.bits(),
        }
    }
}

impl Features<Wasm32Feature> {
    /// What `target-features` is in LLVM's text.
    pub fn names(self) -> String {
        self.text(Self::default())
    }
}

#[cfg(test)]
mod test;
