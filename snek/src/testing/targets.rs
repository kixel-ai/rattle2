//! The targets: how each builds and runs a crate, and which crates are tested there.
//!
//! No key has this file, as [`Target::settings`] is in each: all that says how, and nothing that only says which.

use super::Error;
use crate::manifest::{Manifest, Runner};
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

#[cfg(test)]
mod test;

/// Rattle proved it only for x86-64, and `mir2rs` requires 64-bit little-endian.
const WIDE: &str = "spike";

/// Miri’s default on any host. It lacks NEON's shifts, so an ARM host's own target would fail.
const INTERPRETED: &str = "x86_64-unknown-linux-gnu";

/// The word for Rattle's own interpreter, which runs no Rust.
pub const INTERPRETER: &str = "interp";

/// This host.
#[derive(Debug, Clone)]
pub struct Host {
    /// Its CPU, as Rust names it.
    pub arch: &'static str,
    /// Its system, as Rust names it.
    pub os: &'static str,
    /// Both, as rustc names them.
    pub triple: String,
    /// Whether this Linux host can execute AArch32 programs.
    pub has_aarch32: bool,
    /// Whether rustc demonstrated correct vectorized narrow right shifts on wasm32.
    pub has_simd128: bool,
}

/// What builds and runs the tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// Cargo builds them, and `snek` runs them.
    Cargo,
    /// Miri interprets them, each in a process of its own. That takes minutes, so it runs only when asked for.
    Miri,
}

/// How crates are built and run, and which.
#[derive(Debug, Clone)]
pub struct Target {
    /// Its own name.
    pub name: &'static str,
    /// The word that brings it, with others like it.
    pub group: &'static str,
    /// What runs the tests.
    pub tool: Tool,
    /// What Cargo gets for each build.
    pub arguments: Vec<&'static str>,
    /// What Cargo builds for, if not for this host's own.
    pub triple: Option<String>,
    /// What Cargo and the tests find in their environment.
    pub environment: BTreeMap<String, String>,
    /// The program that runs a test.
    pub emulator: Option<&'static str>,
    /// The CPU model for qemu-x86_64.
    pub cpu: Option<&'static str>,
    /// What Cargo builds of each crate.
    pub select: Vec<&'static str>,
    /// Whether the examples in comments are tested too.
    pub has_docs: bool,
    /// Also those of the runtime's own tests that have this in their name.
    pub runtime: Option<&'static str>,
    /// Whether nothing runs there.
    pub is_only_built: bool,
    /// Which target of a crate's `snek.toml` says that it is tested here. A crate of which no `snek.toml` speaks is tested
    /// everywhere, or with `is_chosen` nowhere.
    listed: Runner,
    is_chosen: bool,
    without: &'static [&'static str],
    /// Override the manifest selection. An empty slice runs only refusal checks.
    only: Option<&'static [&'static str]>,
    /// Also check that compilation fails for each of these for the expected reason.
    pub refuses: &'static [&'static str],
}

impl Target {
    fn new(name: &'static str, group: &'static str, listed: Runner) -> Self {
        Target {
            name,
            group,
            listed,
            tool: Tool::Cargo,
            arguments: Vec::new(),
            triple: None,
            environment: BTreeMap::new(),
            emulator: None,
            cpu: None,
            select: vec!["--tests"],
            has_docs: false,
            runtime: None,
            is_only_built: false,
            is_chosen: false,
            without: &[],
            only: None,
            refuses: &[],
        }
    }

    fn set(mut self, name: &str, value: &str) -> Self {
        self.environment.insert(name.to_owned(), value.to_owned());
        self
    }

    fn optimized(self, level: &str) -> Self {
        self.set("CARGO_PROFILE_DEV_OPT_LEVEL", level)
            .set("CARGO_PROFILE_TEST_OPT_LEVEL", level)
    }

    /// Has the tests with many random inputs take only a few. They read this as they are compiled, since an emulator passes on no
    /// environment.
    fn smoked(self) -> Self {
        self.set("SNEK_SMOKE", "1")
    }

    fn built_for(mut self, triple: &str) -> Self {
        self.triple = Some(triple.to_owned());
        self
    }

    /// Rust has all that this target links with, so it needs no C compiler.
    fn linked_for(self, triple: &str) -> Self {
        let name = triple.to_uppercase().replace('-', "_");
        self.built_for(triple)
            .set(&format!("CARGO_TARGET_{name}_LINKER"), "rust-lld")
    }

    /// All that says how a crate is built and run there, for the keys of its passes, and not which crates are.
    pub fn settings(&self) -> String {
        // Whoever adds a field has to say here which of both it is.
        let Target {
            name,
            group: _,
            tool,
            arguments,
            triple,
            environment,
            emulator,
            cpu,
            select,
            has_docs,
            runtime,
            is_only_built,
            listed: _,
            is_chosen: _,
            without: _,
            only: _,
            refuses: _,
        } = self;
        format!(
            "{name:?} {tool:?} {arguments:?} {triple:?} {environment:?} {emulator:?} {cpu:?} {select:?} {has_docs} {runtime:?} {is_only_built}"
        )
    }

    /// The Cargo target directory. The two SIMD fallback checks share one compilation.
    pub fn cargo_dir_name(&self) -> &'static str {
        match self.name {
            "no-avx2" | "no-fma" => "no-avx2-fma",
            name => name,
        }
    }

    /// Whether `mir2rs` writes for size there, as its build does for this level.
    pub fn is_for_size(&self) -> bool {
        let level = self.environment.get("CARGO_PROFILE_DEV_OPT_LEVEL");
        level.is_some_and(|it| it == "z")
    }

    /// The crates to test there, of these members of the workspace.
    pub fn crates(
        &self,
        manifest: &Manifest,
        members: &BTreeSet<String>,
    ) -> Result<BTreeSet<String>, Error> {
        self.crates_with_tools(manifest, members, &BTreeSet::new(), &BTreeSet::new())
    }

    /// The crates to test, with tool packages excluded according to Cargo metadata.
    pub fn crates_with_tools(
        &self,
        manifest: &Manifest,
        members: &BTreeSet<String>,
        tools: &BTreeSet<String>,
        without: &BTreeSet<String>,
    ) -> Result<BTreeSet<String>, Error> {
        let set =
            |it: Vec<&str>| -> BTreeSet<_> { it.into_iter().map(ToOwned::to_owned).collect() };
        let host = set(manifest.tested_on(Runner::Host));
        let here = set(if self.is_only_built {
            manifest.built_for(self.listed)
        } else {
            manifest.tested_on(self.listed)
        });
        if here.is_empty() {
            return Err(Error(format!(
                "no snek.toml has the target of {}",
                self.name
            )));
        }
        let only: BTreeSet<_> = self
            .only
            .unwrap_or_default()
            .iter()
            .map(|it| (*it).to_owned())
            .collect();
        let mut unknown = host.iter().chain(&here).chain(&only);
        if let Some(it) = unknown.find(|it| !members.contains(*it)) {
            return Err(Error(format!(
                "a snek.toml says where `{it}` is tested, and no crate of the workspace has that name"
            )));
        }
        if self.only.is_some() {
            return Ok(only);
        }
        if self.is_chosen {
            return Ok(here);
        }
        let is_left_out = |it: &String| {
            tools.contains(it)
                || without.contains(it)
                || self.without.iter().any(|other| other == it)
                || (host.contains(it) && !here.contains(it))
        };
        Ok(members
            .iter()
            .filter(|it| !is_left_out(it))
            .cloned()
            .collect())
    }

    /// Those of [`Target::crates`] that only have to build there, though the tests of others run.
    pub fn only_built(
        &self,
        crates: &BTreeSet<String>,
        run: &BTreeSet<String>,
    ) -> Result<BTreeSet<String>, Error> {
        if !matches!(self.name, "armv7" | "wasm32") {
            return Ok(BTreeSet::new());
        }
        if let Some(it) = run.iter().find(|it| !crates.contains(*it)) {
            return Err(Error(format!("{} doesn't test `{it}`", self.name)));
        }
        let is_run = |it: &&String| run.contains(*it);
        Ok(crates.iter().filter(|it| !is_run(it)).cloned().collect())
    }
}

/// All targets, as this host builds and runs them.
pub fn all(host: &Host) -> Vec<Target> {
    let mut targets = catalogue(&host.triple, host.os);
    if !host.has_simd128
        && let Some(target) = targets.iter_mut().find(|it| it.name == "simd128")
    {
        target.only = Some(&[]);
        target.runtime = None;
        target.emulator = None;
        target.refuses = &["wire_simd"];
    }
    // Only the integration tests that compare both copies need access to the runtime override.
    if host.arch == "x86_64" {
        for target in &mut targets {
            if matches!(
                target.name,
                "debug" | "release" | "asan" | "avx2" | "no-avx2" | "no-fma"
            ) {
                let flags = target.environment.entry("RUSTFLAGS".into()).or_default();
                if !flags.is_empty() {
                    flags.push(' ');
                }
                flags.push_str("--cfg mir2rs_test_sets");
            }
        }
    }
    targets
}

/// Package metadata names individual targets on any host, never groups.
pub(super) fn names() -> BTreeSet<&'static str> {
    catalogue("", "")
        .into_iter()
        .map(|it| it.name)
        .chain([INTERPRETER])
        .collect()
}

fn catalogue(triple: &str, os: &str) -> Vec<Target> {
    // Stable Rust has the sanitizers, but not the flags for them. With no optimizations, rustc takes functions such as `ptr::read`
    // from `core`'s own build, which checks nothing.
    let sanitized = |it: Target, name: &str| {
        let it = it
            .set("RUSTC_BOOTSTRAP", "1")
            .set("RUSTFLAGS", &format!("-Zsanitizer={name}"))
            .optimized("2")
            .built_for(triple);
        if name == "address" && os == "macos" {
            let linker = format!(
                "CARGO_TARGET_{}_LINKER",
                triple.to_uppercase().replace('-', "_")
            );
            it.set(&linker, "clang").set("CC", "clang")
        } else {
            it
        }
    };
    // Each set of vector registers that `mir2rs-rt/src/simd.rs` has. `debug` has SSE2 on x86-64, and NEON on aarch64.
    let vectors = |name, flags: &str| {
        let it = Target {
            is_chosen: true,
            runtime: Some("simd"),
            ..Target::new(name, "host", Runner::Simd)
        };
        let it = it.optimized("2");
        if flags.is_empty() {
            it
        } else {
            it.set("RUSTFLAGS", flags)
        }
    };
    let old = |name, cpu| Target {
        emulator: Some("qemu-x86_64"),
        cpu: Some(cpu),
        listed: Runner::Avx2,
        // The recorded inputs, in `interpreter` and `calls`. QEMU would take minutes for the random ones, which reach no other code.
        select: vec!["--test", "[ci]*"],
        ..vectors(name, "")
    };
    let miri = |name| {
        Target {
            tool: Tool::Miri,
            ..Target::new(name, "miri", Runner::Host)
        }
        .set("MIRIFLAGS", "-Zmiri-strict-provenance")
        .built_for(INTERPRETED)
    };
    vec![
        Target {
            has_docs: true,
            // Rust has to be able to build them.
            without: &[],
            ..Target::new("debug", "host", Runner::Host)
        }
        // Without optimizations. `release`, `asan` and those for vector registers have all inputs, and the last two the debug checks.
        .smoked(),
        Target {
            arguments: vec!["--release"],
            ..Target::new("release", "host", Runner::Host)
        },
        vectors("scalar", "--cfg mir2rs_scalar"),
        vectors("avx2", "-Ctarget-feature=+avx2,+fma"),
        // What a CPU without AVX2 does with a build that also has code for it, and one with AVX2 but not FMA. Only these stop at an
        // instruction that they lack, and none of our hosts is one.
        old("no-avx2", "qemu64"),
        old("no-fma", "Haswell-noTSX,-fma"),
        Target {
            emulator: Some("wasmtime"),
            ..vectors("simd128", "-Ctarget-feature=+simd128").built_for("wasm32-wasip1")
        },
        vectors("neon", ""),
        // Also for leaks.
        sanitized(Target::new("asan", "asan", Runner::Asan), "address"),
        // For data races in what threads share, also in `std`, which this builds.
        sanitized(
            Target {
                arguments: vec!["-Zbuild-std"],
                select: vec!["--lib", "--test", "threads"],
                is_chosen: true,
                ..Target::new("tsan", "tsan", Runner::Tsan)
            },
            "thread",
        ),
        // Built for size, as a page does, so this also runs what `mir2rs` writes for that. The debug checks stay.
        Target {
            emulator: Some("wasmtime"),
            without: &[],
            refuses: &[WIDE],
            ..Target::new("wasm32", "wasm32", Runner::Wasm32)
        }
        .smoked()
        .optimized("z")
        .built_for("wasm32-wasip1"),
        Target {
            is_only_built: true,
            ..Target::new("web", "wasm32", Runner::Wasm32)
        }
        .optimized("z")
        .built_for("wasm32-unknown-unknown"),
        // Static musl needs no 32-bit loader on an ARM64 Linux host. Keep the debug checks.
        Target {
            runtime: Some(""),
            ..Target::new("armv7", "armv7", Runner::Armv7)
        }
        .smoked()
        .optimized("2")
        .linked_for("armv7-unknown-linux-musleabihf"),
        // Check the 32-bit refusal even on hosts that can't run armv7.
        Target {
            is_only_built: true,
            refuses: &[WIDE],
            ..Target::new("armv7-gnu", "armv7", Runner::Armv7)
        }
        .built_for("armv7-unknown-linux-gnueabihf"),
        // For undefined behavior that no other target sees, and for leaks. It has the vector registers of SSE2.
        Target {
            runtime: Some(""),
            ..miri("miri")
        },
        // The loops that a target without any gets.
        Target {
            select: vec!["--test", "interpreter"],
            only: Some(&["h264_transform", "wire_simd"]),
            ..miri("miri-scalar")
        }
        .set("RUSTFLAGS", "--cfg mir2rs_scalar"),
        // Compare the other scalar alignment and byte order with the same recorded answers.
        Target {
            runtime: Some(""),
            only: Some(&["mir2rs_portability", "moq_wire", "slab", "views"]),
            refuses: &[WIDE, "boundary"],
            ..miri("miri-i686").built_for("i686-unknown-linux-gnu")
        },
        Target {
            runtime: Some(""),
            only: Some(&[
                "mir2rs_portability",
                "moq_wire",
                "slab",
                "boundary",
                "views",
            ]),
            refuses: &[WIDE],
            ..miri("miri-s390x").built_for("s390x-unknown-linux-gnu")
        },
        Target {
            only: Some(&[]),
            refuses: &["mir2rs_portability"],
            ..miri("miri-i586").built_for("i586-unknown-linux-gnu")
        },
        Target {
            runtime: Some(""),
            only: Some(&[]),
            ..miri("miri-aarch64").built_for("aarch64-unknown-linux-gnu")
        },
    ]
}

/// Why this host can't run a target, if it can't.
pub fn foreign(host: &Host, target: &Target) -> Option<&'static str> {
    match target.name {
        "avx2" if host.arch != "x86_64" => Some("it needs an x86-64 CPU"),
        "no-avx2" | "no-fma" if host.arch != "x86_64" || host.os != "linux" => {
            Some("it needs x86-64 Linux")
        }
        "neon" if host.arch != "aarch64" => Some("it needs an aarch64 CPU"),
        "armv7" if !host.has_aarch32 => Some("it needs an AArch32-capable Linux host"),
        _ => None,
    }
}

/// What to run.
#[derive(Debug)]
pub struct Chosen {
    /// The targets.
    pub targets: Vec<Target>,
    /// Those that this host can't run, and why.
    pub skipped: Vec<(&'static str, &'static str)>,
    /// Whether Rattle's own interpreter runs the crates too.
    pub is_interpreted: bool,
}

/// The targets of these words, each its own name or that of a group. Without any, all but those that run only when asked for:
/// Miri's, and Rattle's interpreter, which `snek prove --check` compares with too.
///
/// A target that this host can't run is an error if someone asks for it, and so is a group of which this host can't run a
/// test.
pub fn choose(host: &Host, words: &[String]) -> Result<Chosen, Error> {
    let all = all(host);
    let is_default = words.is_empty();
    let is_meant = |word: &str, it: &Target| word == it.name || word == it.group;
    for word in words.iter().filter(|it| *it != INTERPRETER) {
        let meant: Vec<_> = all.iter().filter(|it| is_meant(word, it)).collect();
        if meant.is_empty() {
            let mut known: Vec<_> = all.iter().map(|it| it.group).collect();
            known.dedup();
            let names = all
                .iter()
                .map(|it| it.name)
                .filter(|it| !known.contains(it));
            return Err(Error(format!(
                "no target is called `{word}`; there are {}, {INTERPRETER}, and of these {}",
                known.join(", "),
                names.collect::<Vec<_>>().join(", ")
            )));
        }
        // A build is no test.
        let runs = |it: &&&Target| foreign(host, it).is_none() && !it.is_only_built;
        let is_build = meant.iter().all(|it| it.is_only_built);
        if !is_build && !meant.iter().any(|it| runs(&it)) {
            let why = meant.iter().find_map(|it| foreign(host, it)).unwrap_or("");
            return Err(Error(format!("this host can't run {word}: {why}")));
        }
    }
    let mut chosen = Chosen {
        targets: Vec::new(),
        skipped: Vec::new(),
        is_interpreted: words.iter().any(|it| it == INTERPRETER),
    };
    for it in all {
        let is_wanted = if is_default {
            it.tool != Tool::Miri
        } else {
            words.iter().any(|word| is_meant(word, &it))
        };
        match foreign(host, &it) {
            _ if !is_wanted => {}
            Some(why) => chosen.skipped.push((it.name, why)),
            None => chosen.targets.push(it),
        }
    }
    Ok(chosen)
}

/// The target of this name, which is never a group. This host can build for it, and may not run it.
pub fn known(host: &Host, name: &str) -> Result<Target, Error> {
    let found = all(host).into_iter().find(|it| it.name == name);
    found.ok_or_else(|| Error(format!("no target has the name `{name}`")))
}

/// The same, or an error if this host can't run it.
pub fn named(host: &Host, name: &str) -> Result<Target, Error> {
    let found = known(host, name)?;
    match foreign(host, &found) {
        Some(why) => Err(Error(format!("this host can't run {name}: {why}"))),
        None => Ok(found),
    }
}
