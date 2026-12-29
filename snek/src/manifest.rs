//! What every `snek.toml` says: the pins, which crates there are, what each uses, and what Rust is made of its MIR.

use crate::Digest;
use crate::answers::Wanted;
use crate::names;
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use rattle_lower::library::Avx2;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

#[cfg(test)]
mod test;

/// The crates of the standard library, each with those that it uses.
pub const LIBRARY: [(&str, &[&str]); 7] = [
    ("core", &[]),
    ("os", &["core"]),
    ("access", &["core", "os"]),
    ("heap", &["core", "access", "os"]),
    ("global", &["core"]),
    ("alloc", &["core", "global"]),
    ("std", &["core", "access", "alloc", "global", "heap", "os"]),
];

/// Where the Rust of a crate is tested.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Runner {
    /// This host, in debug and in release.
    Host,
    /// AddressSanitizer.
    Asan,
    /// ThreadSanitizer.
    Tsan,
    /// 32 bits, in wasmtime.
    Wasm32,
    /// 32 bits, on an AArch32-capable Linux host.
    Armv7,
    /// Each set of vector registers.
    Simd,
    /// Emulated CPUs that lack what `avx2` picks, for each crate that has that.
    #[serde(skip)]
    Avx2,
}

/// The `snek.toml` at the root.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Root {
    /// The folder with the crates.
    #[serde(default = "crates_dir")]
    pub crates_dir: String,
    /// The folders in that with proofs that `snek` leaves to something else.
    #[serde(default)]
    pub skipped: BTreeSet<String>,
    /// Where a crate's Rust is tested, unless its own file says.
    #[serde(default = "host_only")]
    pub targets: Vec<Runner>,
    /// The repository on GitHub that owns these crates. One with only crates of Cargo to release needs none.
    pub repository: Option<String>,
    /// How `snek release` plans and bumps the crates of Cargo, which reads it itself.
    pub release: Option<toml::Value>,
    /// Public HTTPS base for MIR, line maps and the pinned standard library.
    pub mir_url: Option<String>,
    /// What proves all crates.
    pub rattle: Rattle,
    /// What the ports are from, by name.
    #[serde(default)]
    pub upstream: BTreeMap<String, Upstream>,
    /// The crates of other repositories that ours use, by name.
    #[serde(default)]
    pub external: BTreeMap<String, External>,
}

/// A crate of another repository, at one commit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct External {
    /// Where Git gets that, over HTTPS.
    pub git: String,
    /// The commit, which no branch, tag or shorter hash can stand for.
    pub rev: String,
    /// The crate's folder there.
    pub path: String,
}

impl External {
    /// Checks that a crate of this name can be there.
    pub fn check(&self, name: &str) -> Result<(), Error> {
        check_name(name)?;
        let bad = |why: &str| Err(Error::BadExternal(name.to_owned(), why.to_owned()));
        let is_plain = |it: char| {
            it.is_ascii_alphanumeric() || matches!(it, '-' | '_' | '.' | '~' | '/' | ':')
        };
        // Nobody's password gets into a file or a message by this either.
        let Some(url) = self.git.strip_prefix("https://") else {
            return bad("has a `git` that doesn't start with https://");
        };
        if !url.starts_with(|it: char| it.is_ascii_alphanumeric()) || !url.chars().all(is_plain) {
            return bad("has a `git` that isn't a plain URL");
        }
        if check_commit(&self.rev).is_err() {
            return bad("has a `rev` that isn't the 40 digits of a commit, in lowercase");
        }
        if check_path(name, &self.path).is_err() || check_word(&self.path).is_err() {
            return bad("has a `path` that isn't a plain path to a folder of that repository");
        }
        if name_of(&self.path) != name {
            return bad(
                "has a `path` to a folder of another name, which Rattle would give the crate",
            );
        }
        Ok(())
    }

    /// The name that Git has for a file or folder in the crate's.
    pub fn place(&self) -> String {
        format!("{}:{}", self.rev, self.path)
    }
}

/// What its commit has of a crate of another repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outside {
    /// Where it is from.
    pub from: External,
    /// The names of the crates that it uses: of other repositories too, or ones that `snek` can bring, which it shares with ours.
    pub deps: Vec<String>,
    /// The hash of each file that decides its proof, by Git's name for that, such as `COMMIT:rattle/a/src/lib.rt`.
    pub files: BTreeMap<String, Digest>,
}

/// What stands for the folder in rattle/ of a crate of another repository.
pub fn outside_folder(name: &str) -> String {
    format!("external/{name}")
}

/// The folder with the crates of a repository that says no other.
pub fn crates_dir() -> String {
    "rattle".to_owned()
}

fn host_only() -> Vec<Runner> {
    [Runner::Host].into()
}

/// The pinned Rattle.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rattle {
    /// The commit of its source.
    pub commit: String,
    /// What each host that proves runs of it, in the order of their names. Every `sources.sha256` attests them all, so that it is the
    /// same whichever of them wrote it.
    pub hosts: BTreeMap<Host, Binaries>,
}

/// A host that Rattle can prove on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[non_exhaustive]
pub enum Host {
    /// ARM64 Linux, whose compiler `mir2llvm` makes.
    #[serde(rename = "aarch64-linux")]
    Arm64Linux,
    /// x86-64 Linux, whose compiler Rattle makes itself.
    #[serde(rename = "x86_64-linux")]
    X64Linux,
}

impl Host {
    /// The name that `snek.toml` has for it.
    pub fn as_str(self) -> &'static str {
        match self {
            Host::Arm64Linux => "aarch64-linux",
            Host::X64Linux => "x86_64-linux",
        }
    }

    /// The one with this architecture and system, by Rust's names for them.
    pub fn of(arch: &str, os: &str) -> Option<Self> {
        match (arch, os) {
            ("aarch64", "linux") => Some(Host::Arm64Linux),
            ("x86_64", "linux") => Some(Host::X64Linux),
            _ => None,
        }
    }
}

/// The pinned files for one host.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binaries {
    /// The hash of its compiler.
    pub compiler: Digest,
    /// The hash of the bundle with that compiler, the logic and the proven standard library.
    pub stdlib: Digest,
}

/// A repository that crates are ported from.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upstream {
    /// Where Git gets it.
    pub url: String,
    /// Its commits, each by the name of what is ported from there or compared with it.
    pub pins: BTreeMap<String, String>,
}

/// The `snek.toml` of a crate.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Use the tested `mir2llvm` hosted executable backend for this crate's standalone programs.
    #[serde(default)]
    pub hosted: bool,
    /// The crates that it uses, by their folders in rattle/, or by their names in the root's `[external]`. It can also use all
    /// that those use.
    #[serde(default)]
    pub deps: Vec<String>,
    /// Crates used only when this crate is the root program. They are not part of its library.
    #[serde(default, rename = "program-deps")]
    pub program_deps: Vec<String>,
    /// What Rust is made of its MIR, if any is.
    pub rs: Option<Rs>,
    /// What C calls of it, and what it calls in C, if LLVM makes a library of its MIR.
    pub c: Option<C>,
    /// Exports and replay data for a WebAssembly GC test crate.
    pub js: Option<Js>,
    /// What `snek ffi` leaves out of its bindings, if they lack any export.
    pub ffi: Option<Ffi>,
    /// The foreign code of a program, if it calls any.
    pub foreign: Option<Foreign>,
    /// What it is a port of, if it is one.
    pub oracle: Option<Oracle>,
    /// What `snek ffi` writes all that Rattle sees of it from, if Git doesn't have that.
    pub generated: Option<Generated>,
    /// Whether the repository has no such crate, and `snek` brings it.
    #[serde(skip)]
    pub is_brought: bool,
}

/// What writes a crate of which Git has only the `snek.toml`, the `imports.axioms`, and in `mir/` the hashes of what was proven.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generated {
    /// The crate that it is the glue of, or the folder in the checkout of a library of several.
    pub from: String,
    /// What calls it.
    pub lang: Glue,
}

/// A language that calls Rattle through a crate of its own, by its name for `snek ffi --lang`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Glue {
    /// C, and all that goes through it.
    C,
    /// CPython.
    Python,
    /// Node-API and React Native.
    Node,
    /// The JVM.
    Kotlin,
}

impl Glue {
    /// That name.
    pub fn word(self) -> &'static str {
        match self {
            Glue::C => "c",
            Glue::Python => "python",
            Glue::Node => "node",
            Glue::Kotlin => "kotlin",
        }
    }
}

/// What a crate is a port of, and what compares the two.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Oracle {
    /// The files that it ports: for each pin, such as `moq.wire`, their paths there, and the hash that Git has for each.
    #[serde(default)]
    pub files: BTreeMap<String, BTreeMap<String, String>>,
    /// The folder in parity/ that runs both. Either `run.sh` there gets `compare CRATE COUNT` or `record CRATE`, or its
    /// package does.
    pub harness: Option<String>,
    /// The pin whose commit that builds, all of it.
    pub checkout: Option<String>,
    /// The pins of the files that it builds instead, which are those that our crates port.
    #[serde(default)]
    pub ported: Vec<String>,
    /// The file in the crate's folder with inputs, and what the original answers to them.
    pub answers: Option<String>,
    /// How many random inputs of each kind to compare, if nobody says.
    pub count: Option<u64>,
    /// The profile that the package is built with, if that isn't `fuzz`.
    pub profile: Option<String>,
    /// The test of the package that compares them, if its program doesn't.
    pub test: Option<String>,
}

/// What a folder in parity/ has to have before it builds, which goes to .tmp/ under its name.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Sources<'a> {
    /// All of the commit of this pin.
    Checkout(&'a str),
    /// The files that our crates port from the commits of these pins, each with its pin and Git's hash.
    Ported(BTreeMap<&'a str, (&'a str, &'a str)>),
}

/// The foreign code that a program is joined to, and what its proof takes as given of that. `snek` links the image from what
/// Rattle writes, so a changed source is no matter of trust.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Foreign {
    /// The script that links it, by its path in the checkout. It gets the file to write the image to, and finds what Rattle
    /// wrote for that link in .tmp/proofs/NAME.foreign.
    pub image: String,
    /// All files and folders in the checkout that the image comes from, besides that script and what Rattle wrote.
    pub sources: Vec<String>,
    /// The file in the crate's folder with the axioms that the verdict may take, each with a line on why it holds.
    pub axioms: String,
    /// How many bytes of stack the foreign code can count on.
    pub stack: u32,
}

/// The Rust of a program. The `mir2rs` library reads the exports and the stand-ins too.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Rs {
    /// The name of its package in generated/, if that isn't its folder's.
    pub package: Option<String>,
    /// The functions that safe Rust can call.
    pub exports: Vec<String>,
    /// The functions that Rattle's interpreter runs, for the tests to compare.
    #[serde(default)]
    pub interpreted: Vec<String>,
    /// The function that calls each export and prints a line for each call.
    pub calls: Option<String>,
    /// The functions whose MIR is there only to read.
    #[serde(default)]
    pub shown: Vec<String>,
    /// The Rust module that takes the place of a crate that only the proof needs.
    #[serde(default)]
    pub stand_ins: BTreeMap<String, String>,
    /// Where Rust chooses the AVX2 and FMA copy at run time.
    #[serde(default)]
    pub avx2: Avx2,
    /// Additional entry points for leaf dispatch, by MIR path.
    #[serde(default, rename = "avx2_roots")]
    pub avx2_roots: Vec<String>,
    /// Where it is tested, if not in the places that the root's file has.
    pub targets: Option<Vec<Runner>>,
    /// Whether this crate's tests also run on 32-bit targets.
    #[serde(default)]
    pub test_32bit: bool,
    /// The packages by hand around it, and where each is tested.
    #[serde(default)]
    pub wrappers: BTreeMap<String, Vec<Runner>>,
    /// Where it is measured beside what it was ported from.
    #[serde(default)]
    pub benches: Vec<Bench>,
}

/// The library of a program, which C calls. `mir2llvm` makes it, and the program itself is only there to prove it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct C {
    /// Emit JNI entry points calling the MIR directly, using a per-thread result buffer.
    #[serde(default)]
    pub jni: bool,
    /// The functions that C can call, each with its name there.
    pub exports: BTreeMap<String, String>,
    /// The functions that a crate below only declares, each with the C function that is one. The program has a model of each, in
    /// whose place that goes. The file `imports.axioms` beside this says why it can.
    #[serde(default)]
    pub imports: BTreeMap<String, String>,
    /// The types that only C knows what is in. What the crate has there is for those models.
    #[serde(default)]
    pub opaque: BTreeSet<String>,
    /// The types of ours that C only has the address of.
    #[serde(default)]
    pub handles: BTreeSet<String>,
    /// The types of ours that are one address, which C has as that.
    #[serde(default)]
    pub pointers: BTreeSet<String>,
    /// The types of ours that C keeps as the struct of a borrow.
    #[serde(default)]
    pub borrows: BTreeSet<String>,
    /// The types of ours that C copies as numbers, and never looks into, each with an array of such numbers.
    #[serde(default)]
    pub values: BTreeMap<String, String>,
    /// The C files in the crate's folder that are part of the library, such as those with the imports.
    #[serde(default)]
    pub sources: Vec<String>,
    /// The names of the imports that only the process has which loads the library, as an extension of Python does. A library that
    /// lacks any other name is refused.
    #[serde(default)]
    pub host: BTreeSet<String>,
    /// The tables of an extension of CPython's, whose functions are among the exports. `snek c --python ABI` makes it, and finds by
    /// itself what is CPython's.
    #[cfg(feature = "llvm")]
    pub python: Option<mir2llvm::python::Extension>,
    /// Keep accepting the same manifest when the LLVM backend is not built.
    #[cfg(not(feature = "llvm"))]
    pub python: Option<toml::Value>,
    /// The functions of a Node-API addon, which are among the exports. `snek c --node` makes it.
    #[cfg(feature = "llvm")]
    pub node: Option<mir2llvm::node::Addon>,
    #[cfg(not(feature = "llvm"))]
    pub node: Option<toml::Value>,
    /// The functions that Rattle's interpreter runs, for the tests to compare.
    #[serde(default)]
    pub interpreted: Vec<String>,
    /// The function that calls each export and prints a line for each call.
    pub calls: Option<String>,
    /// The functions whose MIR is there only to read.
    #[serde(default)]
    pub shown: Vec<String>,
}

/// Benchmarks of a port and of its original, written for `swole`.
///
/// A pair names those of the port and then of the original. A `*` in both stands for the same text. Without any, they are
/// those that `parity/cases.rs` makes of the recorded inputs.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bench {
    /// The folder of the package that has them.
    pub package: String,
    /// The name of their `[[bench]]`, or `cases`.
    #[serde(default = "cases")]
    pub name: String,
    /// The folder in parity/ whose sources it builds, if not its own.
    pub harness: Option<String>,
    /// The pin whose commit it builds, if no crate's `[oracle]` says so for that folder.
    pub checkout: Option<String>,
    /// Which to compare.
    #[serde(default, deserialize_with = "pairs")]
    pub pairs: Vec<[String; 2]>,
    /// The same for those that run threads, which only a clock can measure.
    #[serde(default, deserialize_with = "pairs")]
    pub threads: Vec<[String; 2]>,
}

/// Lists of two names. As `[String; 2]`, one of three would be read without its third.
fn pairs<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<[String; 2]>, D::Error> {
    let lists = Vec::<Vec<String>>::deserialize(from)?;
    let two = |it: Vec<String>| {
        it.try_into()
            .map_err(|it: Vec<String>| D::Error::invalid_length(it.len(), &"two names"))
    };
    lists.into_iter().map(two).collect()
}

fn cases() -> String {
    "cases".to_owned()
}

impl Bench {
    /// The folder whose sources it builds.
    pub fn sources(&self) -> &str {
        self.harness.as_deref().unwrap_or(&self.package)
    }

    /// The pairs that count for a crate with this name, by a clock or without one.
    pub fn compared(&self, name: &str, by_clock: bool) -> Vec<[String; 2]> {
        let mut all = self.pairs.clone();
        if by_clock {
            all.extend(self.threads.iter().cloned());
        }
        if self.pairs.is_empty() && self.threads.is_empty() {
            all.push(["port", "original"].map(|it| format!("recorded[{name}/*/{it}]")));
        }
        all
    }
}

/// A file that a crate ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Ported<'a> {
    /// The crate's folder.
    pub folder: &'a str,
    /// The commit that it was ported from, such as `moq.wire`.
    pub pin: &'a str,
    /// Where it was in that commit.
    pub path: &'a str,
    /// The hash that Git had for it.
    pub blob: &'a str,
}

/// The bindings of a program, which have the exports of its `[rs]`. The `snek-ffi` library reads this too.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Ffi {
    /// Reader poll and wake queue, as paths from the crate root.
    pub poll: Option<[String; 2]>,
    /// The exports that `snek-ffi` has no binding for, in any language. Its tests say why.
    #[serde(default)]
    pub refused: Vec<String>,
    /// Those that Python doesn't get either, as it has no value for one of their arguments.
    #[serde(default)]
    pub refused_by_python: Vec<String>,
    /// The number `T` for each type that borrows a `&[T]` in a private field, and has a public `from_parts` and `into_parts` of that.
    #[serde(default)]
    pub parts: BTreeMap<String, String>,
    /// Whether some export may panic. If not, the proof of the C functions shows that none does.
    #[serde(default)]
    pub may_panic: bool,
}

/// A program kept only for WebAssembly GC tests.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Js {
    /// The functions that JavaScript can call, each with its name there.
    #[serde(default)]
    pub exports: BTreeMap<String, String>,
    /// The function that calls each export and prints a line for each call.
    pub calls: Option<String>,
}

/// All of them, checked.
#[derive(Debug)]
pub struct Manifest {
    root: Root,
    /// By their folders in rattle/, or by what stands for that.
    crates: BTreeMap<String, Entry>,
    /// Those that aren't in rattle/.
    outside: BTreeMap<String, Outside>,
    is_resolved: bool,
}

/// Why a manifest is refused, or has no such crate.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// This can't be a crate's name.
    BadName(String),
    /// This can't be a commit.
    BadCommit(String),
    /// Nobody can be given this as a release or a repository.
    BadWord(String),
    /// This program has no crate.
    Empty(String),
    /// Two crates that are proved together have this name.
    Twice {
        /// What they are for.
        program: String,
        /// The name.
        name: String,
    },
    /// Two crates have this name, or two have a package of this name.
    Same(String, [String; 2]),
    /// This crate uses one that isn't there. Those that there are come with it.
    NoDep(String, String, Vec<String>),
    /// This crate uses itself, through these.
    Cycle(Vec<String>),
    /// This crate has a stand-in for one that it doesn't use.
    NoStandIn(String, String),
    /// This crate names a file or folder that could be anywhere.
    BadPath(String, String),
    /// We would translate this crate, which calls foreign code.
    ForeignRs(String),
    /// A native foreign image cannot be linked into a hosted executable.
    HostedForeign(String),
    /// This crate selects dispatch boundaries without leaf dispatch.
    BadAvx2(String, String),
    /// This crate's `[c]` stands beside another table that leaves no room for it.
    OtherThanC(String, &'static str),
    /// A web test crate needs exports of its own and no other target.
    BadJs(String),
    /// The root's `[external]` has a crate of this name, about which it says this.
    BadExternal(String, String),
    /// A crate of another repository uses this one from there, and ours use the one that `snek` brings.
    Brought(String, External),
    /// A crate of this name is in both of these places.
    Clash(String, [String; 2]),
    /// No crate has this name. Those that there are come with it.
    Unknown(String, Vec<String>),
    /// This crate's `[oracle]` says this, which makes no sense.
    BadOracle(String, String),
    /// No upstream has a pin of this name. Those that there are come with it.
    NoPin(String, Vec<String>),
    /// A program-only dependency was already declared.
    Duplicate(String, String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadName(it) => write!(f, "`{it}` can't be the name of a crate"),
            Error::BadCommit(it) => write!(f, "`{it}` isn't the 40 digits of a commit"),
            Error::BadWord(it) => write!(f, "`{it}` can't be a release or a repository"),
            Error::Empty(it) => write!(f, "the program `{it}` has no crate"),
            Error::Twice { program, name } => {
                write!(f, "two crates that `{program}` needs are named `{name}`")
            }
            Error::Same(name, [a, b]) => write!(f, "`{a}` and `{b}` are both `{name}`"),
            Error::NoDep(it, dep, known) => {
                write!(
                    f,
                    "`{it}` uses `{dep}`, which has no snek.toml{}",
                    suggestion(known, dep)
                )
            }
            Error::Duplicate(it, dep) => write!(f, "`{it}` repeats `{dep}` in program-deps"),
            Error::Cycle(it) => write!(f, "these crates use each other: {}", it.join(", ")),
            Error::NoStandIn(it, name) => {
                write!(
                    f,
                    "`{it}` has a stand-in for `{name}`, which it doesn't use"
                )
            }
            Error::BadPath(it, path) => {
                write!(
                    f,
                    "`{it}` names `{path}`, which isn't a plain path to something below"
                )
            }
            Error::BadOracle(it, why) => write!(f, "the [oracle] of `{it}` {why}"),
            Error::BadExternal(it, why) => write!(f, "[external.{it}] {why}"),
            Error::Brought(name, from) => {
                let External { git, rev, path } = from;
                write!(
                    f,
                    "a crate that you pin uses the `{name}` of its own repository, so yours can't use the one of snek too. Pin the same in the snek.toml at the root:\n[external.{name}]\ngit = {git:?}\nrev = {rev:?}\npath = {path:?}"
                )
            }
            Error::Clash(name, [a, b]) => {
                write!(
                    f,
                    "{a} and {b} are both `{name}`, and Rattle tells crates apart only by name"
                )
            }
            Error::BadAvx2(it, why) => write!(f, "the [rs] of `{it}`: {why}"),
            Error::HostedForeign(it) => write!(
                f,
                "`{it}` cannot combine hosted = true with [foreign], which needs a native image"
            ),
            Error::ForeignRs(it) => {
                write!(
                    f,
                    "`{it}` has both [rs] and [foreign], and mir2rs translates no foreign call"
                )
            }
            Error::OtherThanC(it, other) => {
                write!(
                    f,
                    "`{it}` has both [c] and [{other}], and a program is for only one of them"
                )
            }
            Error::BadJs(it) => write!(
                f,
                "`{it}` needs exports in [js] and no [rs], [c] or [foreign]"
            ),
            Error::Unknown(it, known) => {
                write!(
                    f,
                    "no crate is named `{it}`{} (run `snek status` to list all crates)",
                    suggestion(known, it)
                )
            }
            Error::NoPin(it, known) => {
                write!(
                    f,
                    "no pin is named `{it}`{} (check the [upstream.*.pins] tables in the root snek.toml)",
                    suggestion(known, it)
                )
            }
        }
    }
}

impl core::error::Error for Error {}

fn suggestion(known: &[String], wanted: &str) -> String {
    let names = known.iter().cloned().collect();
    let near = names::near(&names, wanted);
    if !near.is_close {
        return String::new();
    }
    // A shared prefix works for --only, but a manifest needs the whole name.
    let found: Vec<_> = near
        .prefixes
        .iter()
        .filter(|it| names.contains(*it))
        .take(5)
        .map(|it| format!("`{it}`"))
        .collect();
    if found.is_empty() {
        String::new()
    } else {
        format!("; did you mean {}?", found.join(", "))
    }
}

/// The name that Rattle has for the crate in this folder.
pub fn name_of(folder: &str) -> &str {
    folder.rsplit('/').next().unwrap_or(folder)
}

/// Checks that a crate can have this name, and that the standard library doesn't.
pub fn check_name(name: &str) -> Result<(), Error> {
    let mut letters = name.chars();
    let starts = letters
        .next()
        .is_some_and(|it| it == '_' || it.is_ascii_lowercase());
    let goes_on = letters.all(|it| it == '_' || it.is_ascii_lowercase() || it.is_ascii_digit());
    if starts && goes_on && LIBRARY.iter().all(|it| it.0 != name) {
        Ok(())
    } else {
        Err(Error::BadName(name.to_owned()))
    }
}

/// Checks that crates can be proved together, which Rattle tells apart only by name.
pub fn check_chain(program: &str, folders: &[String]) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    for name in folders.iter().map(|it| name_of(it)) {
        check_name(name)?;
        if !seen.insert(name) {
            return Err(Error::Twice {
                program: program.to_owned(),
                name: name.to_owned(),
            });
        }
    }
    if folders.is_empty() {
        return Err(Error::Empty(program.to_owned()));
    }
    Ok(())
}

fn check_commit(commit: &str) -> Result<(), Error> {
    let is_digit = |it: char| it.is_ascii_digit() || ('a'..='f').contains(&it);
    if commit.len() == 40 && commit.chars().all(is_digit) {
        Ok(())
    } else {
        Err(Error::BadCommit(commit.to_owned()))
    }
}

/// Shell scripts and `gh` get these.
fn check_word(word: &str) -> Result<(), Error> {
    let is_plain = |it: char| it.is_ascii_alphanumeric() || matches!(it, '-' | '_' | '.' | '/');
    if word.starts_with(|it: char| it.is_ascii_alphanumeric()) && word.chars().all(is_plain) {
        Ok(())
    } else {
        Err(Error::BadWord(word.to_owned()))
    }
}

/// Checks that this crate names something below the folder that it means.
fn check_path(folder: &str, path: &str) -> Result<(), Error> {
    let is_plain = |it: &str| !it.is_empty() && it != "." && it != "..";
    if path.split('/').all(is_plain) {
        Ok(())
    } else {
        Err(Error::BadPath(folder.to_owned(), path.to_owned()))
    }
}

impl Foreign {
    fn check(&self, folder: &str) -> Result<(), Error> {
        let mut paths = self.sources.iter().chain([&self.image, &self.axioms]);
        paths.try_for_each(|it| check_path(folder, it))
    }
}

impl Oracle {
    fn check(&self, folder: &str, root: &Root) -> Result<(), Error> {
        let bad = |why: &str| Err(Error::BadOracle(folder.to_owned(), why.to_owned()));
        for (pin, files) in &self.files {
            root.pin(pin)?;
            for (path, blob) in files {
                check_path(folder, path)?;
                check_commit(blob)?;
            }
        }
        let paths = [&self.harness, &self.answers];
        paths
            .into_iter()
            .flatten()
            .try_for_each(|it| check_path(folder, it))?;
        let pins = self.checkout.iter().chain(&self.ported);
        pins.map(|it| root.pin(it)).collect::<Result<Vec<_>, _>>()?;
        if self.harness.is_none() {
            let rest = Oracle {
                files: BTreeMap::new(),
                ..self.clone()
            };
            return match rest == Oracle::default() {
                true => Ok(()),
                false => bad("has no `harness`, so nothing would read the rest"),
            };
        }
        match (self.checkout.is_some(), self.ported.is_empty()) {
            (true, true) | (false, false) => Ok(()),
            _ => bad("needs either a `checkout` or what is `ported` for its `harness`"),
        }
    }
}

impl Root {
    fn check(&self) -> Result<(), Error> {
        self.repository.as_deref().map_or(Ok(()), check_word)?;
        check_path("the root", &self.crates_dir)?;
        check_word(&self.crates_dir)?;
        check_commit(&self.rattle.commit)?;
        let pins = self.upstream.values().flat_map(|it| it.pins.values());
        pins.map(String::as_str).try_for_each(check_commit)
    }

    /// The commit of a pin such as `moq.wire`.
    pub fn pin(&self, name: &str) -> Result<&str, Error> {
        let found = name
            .split_once('.')
            .and_then(|(upstream, pin)| self.upstream.get(upstream)?.pins.get(pin));
        found.map(String::as_str).ok_or_else(|| {
            let names = self.upstream.iter().flat_map(|(upstream, it)| {
                it.pins
                    .keys()
                    .map(move |pin| [upstream.as_str(), pin].join("."))
            });
            Error::NoPin(name.to_owned(), names.collect())
        })
    }
}

impl Manifest {
    /// Checks the root's file and those of the crates, each with its folder in rattle/.
    ///
    /// Of a crate of another repository, it only has where that is, until [`Manifest::resolve`].
    pub fn new(root: Root, mut entries: Vec<(String, Entry)>) -> Result<Self, Error> {
        root.check()?;
        for (_, entry) in &mut entries {
            for dep in entry.deps.iter_mut().chain(entry.program_deps.iter_mut()) {
                if root.external.contains_key(dep) {
                    *dep = outside_folder(dep);
                }
            }
        }
        let (mut names, mut packages) = (BTreeMap::new(), BTreeMap::new());
        for (folder, entry) in &entries {
            let name = name_of(folder);
            check_name(name)?;
            let package = entry
                .rs
                .as_ref()
                .map(|it| it.package.as_deref().unwrap_or(name));
            package.map_or(Ok(()), check_name)?;
            let mut seen = BTreeSet::new();
            for dep in &entry.program_deps {
                if entry.deps.contains(dep) || !seen.insert(dep) {
                    return Err(Error::Duplicate(folder.clone(), dep.clone()));
                }
            }
            let same = |name: &str, before: &String| {
                Error::Same(name.to_owned(), [before.clone(), folder.clone()])
            };
            if let Some(before) = names.insert(name, folder) {
                return Err(same(name, before));
            }
            if let Some(package) = package
                && let Some(before) = packages.insert(package, folder)
            {
                return Err(same(package, before));
            }
        }
        let outside = root.external.iter().map(|(name, from)| {
            let it = Outside {
                from: from.clone(),
                deps: Vec::new(),
                files: BTreeMap::new(),
            };
            (name.clone(), it)
        });
        let outside = outside.collect();
        let mut manifest = Manifest {
            crates: entries.into_iter().collect(),
            is_resolved: root.external.is_empty(),
            root,
            outside: BTreeMap::new(),
        };
        manifest.add(outside)?;
        for (folder, entry) in &manifest.crates {
            if let Some(rs) = &entry.rs {
                rs.avx2
                    .check(&rs.avx2_roots)
                    .map_err(|why| Error::BadAvx2(folder.clone(), why))?;
            }
            if let Some(foreign) = &entry.foreign {
                foreign.check(folder)?;
                if entry.hosted {
                    return Err(Error::HostedForeign(folder.clone()));
                }
                if entry.rs.is_some() {
                    return Err(Error::ForeignRs(folder.clone()));
                }
            }
            if let Some(c) = &entry.c {
                for (other, is_there) in [
                    ("rs", entry.rs.is_some()),
                    ("foreign", entry.foreign.is_some()),
                ] {
                    if is_there {
                        return Err(Error::OtherThanC(folder.clone(), other));
                    }
                }
                let mut sources = c.sources.iter();
                sources.try_for_each(|it| check_path(folder, it))?;
            }
            if let Some(js) = &entry.js
                && (js.exports.is_empty()
                    || entry.rs.is_some()
                    || entry.c.is_some()
                    || entry.foreign.is_some())
            {
                return Err(Error::BadJs(folder.clone()));
            }
            if let Some(it) = &entry.generated {
                check_path(folder, &it.from)?;
            }
            if let Some(oracle) = &entry.oracle {
                oracle.check(folder, &manifest.root)?;
            }
            for bench in entry.rs.iter().flat_map(|it| &it.benches) {
                check_path(folder, bench.sources())?;
                manifest.sources(bench.sources())?;
            }
            if let Some(harness) = entry.oracle.as_ref().and_then(|it| it.harness.as_ref()) {
                manifest.sources(harness)?;
            }
        }
        manifest.check_uses()?;
        Ok(manifest)
    }

    /// Checks what each crate uses.
    fn check_uses(&self) -> Result<(), Error> {
        for (folder, entry) in &self.crates {
            let chain = self.walk(folder, true, &entry.program_deps)?;
            // It may be one that a crate uses of which nothing is known yet.
            if !self.is_resolved && chain.iter().any(|it| self.outside.contains_key(it)) {
                continue;
            }
            for name in entry.rs.iter().flat_map(|it| it.stand_ins.keys()) {
                if !chain.iter().any(|it| it != folder && name_of(it) == name) {
                    return Err(Error::NoStandIn(folder.clone(), name.clone()));
                }
            }
        }
        Ok(())
    }

    /// Takes these crates of other repositories, by name, in place of those before.
    fn add(&mut self, outside: BTreeMap<String, Outside>) -> Result<(), Error> {
        let names: BTreeSet<_> = outside.keys().cloned().collect();
        for (name, it) in outside {
            it.from.check(&name)?;
            if let Some(ours) = self.crates().find(|it| name_of(it) == name) {
                if self.is_brought(ours) {
                    return Err(Error::Brought(name, it.from));
                }
                let places = [self.path(ours), it.from.place()];
                return Err(Error::Clash(name, places));
            }
            let entry = Entry {
                deps: (it.deps.iter())
                    .map(|it| match names.contains(it) {
                        true => outside_folder(it),
                        false => it.clone(),
                    })
                    .collect(),
                ..Entry::default()
            };
            let folder = outside_folder(&name);
            self.crates.insert(folder.clone(), entry);
            self.outside.insert(folder, it);
        }
        Ok(())
    }

    /// Takes what the commits have of the crates of other repositories, by name: those of the root's `[external]`, and all that
    /// they use. `brought` has those that `snek` brings for them, by their folders.
    pub fn resolve(
        mut self,
        outside: BTreeMap<String, Outside>,
        brought: Vec<(String, Entry)>,
    ) -> Result<Self, Error> {
        for (folder, entry) in brought {
            if let Some(ours) = self.crates().find(|it| name_of(it) == name_of(&folder)) {
                let places = [ours.to_owned(), folder.clone()];
                return Err(Error::Same(name_of(&folder).to_owned(), places));
            }
            self.crates.insert(folder, entry);
        }
        self.add(outside)?;
        self.is_resolved = true;
        self.check_uses()?;
        Ok(self)
    }

    /// Whether it has all of the crates of other repositories, if there are any.
    pub fn is_resolved(&self) -> bool {
        self.is_resolved
    }

    /// The crate of another repository that this stands for.
    pub fn outside(&self, folder: &str) -> Option<&Outside> {
        self.outside.get(folder)
    }

    /// The path in the repository of this folder's crate.
    pub fn path(&self, folder: &str) -> String {
        [self.root.crates_dir.as_str(), folder].join("/")
    }

    /// The root's file.
    pub fn root(&self) -> &Root {
        &self.root
    }

    /// The folder and those that it uses, each after those that it uses itself.
    ///
    /// Without `is_deep`, it has what our own crates name of other repositories, and not what those use.
    /// Only the root can take extra dependencies for its program.
    fn walk(&self, folder: &str, is_deep: bool, extra: &[String]) -> Result<Vec<String>, Error> {
        fn visit(
            all: &Manifest,
            is_deep: bool,
            extra: &[String],
            folder: &str,
            open: &mut Vec<String>,
            found: &mut Vec<String>,
        ) -> Result<(), Error> {
            if found.iter().any(|it| it == folder) {
                return Ok(());
            }
            let is_open = open.iter().any(|it| it == folder);
            open.push(folder.to_owned());
            if is_open {
                let cycle = open.iter().skip_while(|it| *it != folder);
                return Err(Error::Cycle(cycle.cloned().collect()));
            }
            let entry = all.crates.get(folder);
            let entry = entry.filter(|_| is_deep || !all.outside.contains_key(folder));
            for dep in entry.into_iter().flat_map(|it| &it.deps).chain(extra) {
                if !all.crates.contains_key(dep) {
                    let known = all.crates.keys().cloned().collect();
                    return Err(Error::NoDep(folder.to_owned(), dep.clone(), known));
                }
                visit(all, is_deep, &[], dep, open, found)?;
            }
            open.pop();
            found.push(folder.to_owned());
            Ok(())
        }
        let mut found = Vec::new();
        visit(self, is_deep, extra, folder, &mut Vec::new(), &mut found)?;
        Ok(found)
    }

    /// The programs that we translate, by the names of their packages, with their folders.
    pub fn programs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.crates.iter().filter_map(|(folder, it)| {
            let package = it.rs.as_ref()?.package.as_deref();
            Some((package.unwrap_or(name_of(folder)), folder.as_str()))
        })
    }

    /// The programs whose MIR we keep for Rust, LLVM or WebAssembly GC, by name and folder.
    pub fn kept(&self) -> impl Iterator<Item = (&str, &str)> {
        let others = self.crates.iter();
        let others = others.filter(|(_, it)| it.c.is_some() || it.js.is_some());
        self.programs()
            .chain(others.map(|(folder, _)| (name_of(folder), folder.as_str())))
    }

    /// The files in rattle/ with what the originals of this crate and of those below it answer.
    pub fn answers(&self, folder: &str) -> Result<BTreeSet<String>, Error> {
        let mut found = BTreeSet::new();
        let extra = self
            .crates
            .get(folder)
            .map_or(&[][..], |it| &it.program_deps);
        for it in self.walk(folder, true, extra)? {
            let answers = self.oracle(&it).and_then(|it| it.answers.as_ref());
            found.extend(answers.map(|answers| format!("{}/{answers}", self.path(&it))));
        }
        Ok(found)
    }

    /// The name of the package that is made of this folder's crate, if any is.
    pub fn program_in(&self, folder: &str) -> Option<&str> {
        self.programs().find(|it| it.1 == folder).map(|it| it.0)
    }

    /// The name that a user has for this folder's program, if we keep its MIR.
    pub fn kept_in(&self, folder: &str) -> Option<&str> {
        self.kept().find(|it| it.1 == folder).map(|it| it.0)
    }

    /// The folder of a crate, by its package's name, its own or its folder in rattle/. A package's name comes first.
    pub fn folder(&self, name: &str) -> Result<&str, Error> {
        let folders = || self.crates();
        let package = self.programs().find(|it| it.0 == name).map(|it| it.1);
        package
            .or_else(|| folders().find(|it| *it == name))
            .or_else(|| folders().find(|it| name_of(it) == name))
            .ok_or_else(|| {
                let names: BTreeSet<_> = self.programs().map(|it| it.0).chain(folders()).collect();
                Error::Unknown(
                    name.to_owned(),
                    names.into_iter().map(ToOwned::to_owned).collect(),
                )
            })
    }

    /// The folders that this folder's crate is proved with, its own last, if it has a `snek.toml`.
    pub fn chain(&self, folder: &str) -> Option<Vec<String>> {
        let entry = self.crates.get(folder)?;
        self.walk(folder, true, &entry.program_deps).ok()
    }

    /// The same without what only crates of other repositories use, which is the same whether those are here or not.
    pub fn declared(&self, folder: &str) -> Option<Vec<String>> {
        let entry = self.crates.get(folder)?;
        self.walk(folder, false, &entry.program_deps).ok()
    }

    /// What the manifest declares when this crate is used as a library, for the MIR source hash.
    pub fn library_declared(&self, folder: &str) -> Option<Vec<String>> {
        self.crates.get(folder)?;
        self.walk(folder, false, &[]).ok()
    }

    /// The chain of a crate as a library, excluding its program-only dependencies.
    pub fn library_chain(&self, folder: &str) -> Option<Vec<String>> {
        self.crates.get(folder)?;
        self.walk(folder, true, &[]).ok()
    }

    /// The names a dependency or a library's tests can use.
    pub fn library_below(&self, folder: &str) -> Option<Vec<String>> {
        let mut chain = self.library_chain(folder)?;
        chain.pop();
        Some(chain.iter().map(|it| name_of(it).to_owned()).collect())
    }

    /// The names of the crates that this folder's crate can use.
    pub fn below(&self, folder: &str) -> Option<Vec<String>> {
        let mut chain = self.chain(folder)?;
        chain.pop();
        Some(chain.iter().map(|it| name_of(it).to_owned()).collect())
    }

    /// The names of the crates that a crate can use, one that isn't the last of those that are proved together, after these. It
    /// sees just those that it names and that those use, so that an edit to another makes no proof of it stale. A list of folders
    /// can lack one of them, or have a crate with no `snek.toml`: then it sees all before it, as the last one always does.
    pub fn seen(&self, folder: Option<&str>, before: Vec<String>) -> Vec<String> {
        let used = folder.and_then(|it| self.library_below(it));
        let used = used.filter(|it| it.iter().all(|it| before.contains(it)));
        used.unwrap_or(before)
    }

    /// What is printed of this folder's program, and run in the interpreter, if we keep any of it.
    pub fn wanted(&self, folder: &str) -> Option<Wanted> {
        if let Some(it) = self.c(folder) {
            return Some(Wanted {
                shown: it.shown.clone(),
                exports: it.exports.keys().cloned().collect(),
                interpreted: it.interpreted.clone(),
                calls: it.calls.clone(),
            });
        }
        let Some(rs) = self.rs(folder) else {
            let js = self.js(folder)?;
            return Some(Wanted {
                exports: js.exports.keys().cloned().collect(),
                calls: js.calls.clone(),
                ..Wanted::default()
            });
        };
        Some(Wanted {
            shown: rs.shown.clone(),
            exports: rs.exports.clone(),
            interpreted: rs.interpreted.clone(),
            calls: rs.calls.clone(),
        })
    }

    /// Whether this folder in rattle/ has a `snek.toml`.
    pub fn has(&self, folder: &str) -> bool {
        self.crates.contains_key(folder) && !self.outside.contains_key(folder)
    }

    /// The Rust that is made of this folder's crate, if any is.
    pub fn rs(&self, folder: &str) -> Option<&Rs> {
        self.crates.get(folder)?.rs.as_ref()
    }

    /// Whether this crate's tests run on 32-bit targets.
    pub fn test_32bit(&self, folder: &str) -> bool {
        self.crates
            .get(folder)
            .is_some_and(|entry| entry.rs.as_ref().is_some_and(|rs| rs.test_32bit))
    }

    /// The library that C calls of this folder's crate, if there is one.
    pub fn c(&self, folder: &str) -> Option<&C> {
        self.crates.get(folder)?.c.as_ref()
    }

    /// The exports of a program kept only for web tests.
    pub fn js(&self, folder: &str) -> Option<&Js> {
        self.crates.get(folder)?.js.as_ref()
    }

    /// The foreign code of this folder's crate, if it says that it has any.
    pub fn foreign(&self, folder: &str) -> Option<&Foreign> {
        self.crates.get(folder)?.foreign.as_ref()
    }

    /// Whether standalone executable builds of this crate explicitly use hosted mir2llvm.
    pub fn hosted(&self, folder: &str) -> bool {
        self.crates.get(folder).is_some_and(|entry| entry.hosted)
    }

    /// What writes this folder's crate, if Git doesn't have it whole.
    pub fn generated(&self, folder: &str) -> Option<&Generated> {
        self.crates.get(folder)?.generated.as_ref()
    }

    /// What this folder's crate is a port of, if it says.
    pub fn oracle(&self, folder: &str) -> Option<&Oracle> {
        self.crates.get(folder)?.oracle.as_ref()
    }

    /// The files that crates port, with the crate, the pin and the hash that Git has for each.
    pub fn ported(&self) -> impl Iterator<Item = Ported<'_>> {
        self.crates.iter().flat_map(|(folder, it)| {
            let pins = it.oracle.iter().flat_map(|it| &it.files);
            pins.flat_map(move |(pin, files)| {
                files.iter().map(move |(path, blob)| Ported {
                    folder,
                    pin,
                    path,
                    blob,
                })
            })
        })
    }

    /// What this folder in parity/ has to have before it builds, if some crate says so.
    pub fn sources(&self, harness: &str) -> Result<Option<Sources<'_>>, Error> {
        let mut found: Option<(&str, Sources)> = None;
        for (folder, it) in &self.crates {
            let oracle = it.oracle.iter();
            let oracle = oracle.filter(|it| it.harness.as_deref() == Some(harness));
            let oracle = oracle.map(|it| (it.checkout.as_deref(), it.ported.as_slice()));
            let benches = it.rs.iter().flat_map(|it| &it.benches);
            let benches = benches.filter(|it| it.sources() == harness && it.checkout.is_some());
            let benches = benches.map(|it| (it.checkout.as_deref(), [].as_slice()));
            for (checkout, pins) in oracle.chain(benches) {
                let new = match checkout {
                    Some(it) => {
                        self.root.pin(it)?;
                        Sources::Checkout(it)
                    }
                    None => Sources::Ported(self.files_of(folder, pins)?),
                };
                match &found {
                    Some((other, before)) if *before != new => {
                        let why = format!("wants other sources for {harness} than `{other}`");
                        return Err(Error::BadOracle(folder.clone(), why));
                    }
                    _ => found = Some((folder, new)),
                }
            }
        }
        Ok(found.map(|it| it.1))
    }

    /// The files that any crate ports from these pins. Several crates may port parts of the same one.
    fn files_of(
        &self,
        folder: &str,
        pins: &[String],
    ) -> Result<BTreeMap<&str, (&str, &str)>, Error> {
        let mut files = BTreeMap::new();
        for it in self
            .ported()
            .filter(|it| pins.iter().any(|pin| pin == it.pin))
        {
            let new = (it.pin, it.blob);
            let before = files.insert(it.path, new);
            if before.is_some_and(|before| before != new) {
                let why = format!("wants {} of two commits", it.path);
                return Err(Error::BadOracle(folder.to_owned(), why));
            }
        }
        Ok(files)
    }

    /// What each crate's `snek.toml` says, by its folder.
    pub fn entries(&self) -> impl Iterator<Item = (&String, &Entry)> {
        self.crates.iter()
    }

    /// Whether only `snek` has the crate in this folder.
    pub fn is_brought(&self, folder: &str) -> bool {
        self.crates.get(folder).is_some_and(|it| it.is_brought)
    }

    /// The folders of all crates in rattle/.
    pub fn crates(&self) -> impl Iterator<Item = &str> {
        let folders = self.crates.keys().map(String::as_str);
        folders.filter(|it| !self.outside.contains_key(*it))
    }

    /// The packages whose tests run there: those that are generated, and those by hand around them.
    pub fn tested_on(&self, runner: Runner) -> Vec<&str> {
        self.packages(runner, false)
    }

    /// The same, and each package by hand around a generated one that is tested there, which has to build.
    pub fn built_for(&self, runner: Runner) -> Vec<&str> {
        self.packages(runner, true)
    }

    fn packages(&self, runner: Runner, is_build: bool) -> Vec<&str> {
        let mut found = Vec::new();
        for (package, folder) in self.programs() {
            let Some(rs) = self.rs(folder) else { continue };
            let is_tested = match runner {
                Runner::Avx2 => rs.avx2 != Avx2::Off,
                _ => rs
                    .targets
                    .as_ref()
                    .unwrap_or(&self.root.targets)
                    .contains(&runner),
            };
            found.extend(is_tested.then_some(package));
            let wrappers = rs.wrappers.iter();
            let chosen = wrappers.filter(|it| it.1.contains(&runner) || (is_build && is_tested));
            found.extend(chosen.map(|it| it.0.as_str()));
        }
        found
    }
}
