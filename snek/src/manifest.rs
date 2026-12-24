//! What every `snek.toml` says: the pins, which crates there are, what each uses, and what Rust is made of its MIR.

use crate::Digest;
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use serde::Deserialize;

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
    /// 32 bits, in QEMU.
    Armv7,
    /// Each set of vector registers.
    Simd,
}

/// The `snek.toml` at the root.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Root {
    /// Where a crate's Rust is tested, unless its own file says.
    pub targets: Vec<Runner>,
    /// The repository on GitHub whose releases have the standard library and the MIR.
    pub repository: String,
    /// What proves all crates.
    pub rattle: Rattle,
    /// What the ports are from, by name.
    pub upstream: BTreeMap<String, Upstream>,
}

/// The pinned Rattle.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rattle {
    /// The commit of its source.
    pub commit: String,
    /// The hash of the compiler that this commit builds.
    pub compiler: Digest,
    /// The bundle with that compiler, its logic and its proven standard library.
    pub stdlib: Stdlib,
}

/// The pinned standard library.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stdlib {
    /// The release that has it.
    pub release: String,
    /// The hash of the bundle.
    pub sha256: Digest,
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
    /// The crates that it uses, by their folders in rattle/. It can also use all that those use.
    #[serde(default)]
    pub deps: Vec<String>,
    /// What Rust is made of its MIR, if any is.
    pub rs: Option<Rs>,
    /// The foreign code of a program, if it calls any.
    pub foreign: Option<Foreign>,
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
    /// Where it is tested, if not in the places that the root's file has.
    pub targets: Option<Vec<Runner>>,
    /// The packages by hand around it, and where each is tested.
    #[serde(default)]
    pub wrappers: BTreeMap<String, Vec<Runner>>,
    /// Where it is measured beside what it was ported from.
    #[serde(default)]
    pub benches: Vec<Bench>,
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
    /// The script that fetches the original, if `fetch.sh` in that folder doesn't.
    pub fetch: Option<String>,
    /// Which to compare.
    #[serde(default)]
    pub pairs: Vec<[String; 2]>,
    /// The same for those that run threads, which only a clock can measure.
    #[serde(default)]
    pub threads: Vec<[String; 2]>,
}

fn cases() -> String {
    "cases".to_owned()
}

impl Bench {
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

/// All of them, checked.
#[derive(Debug)]
pub struct Manifest {
    root: Root,
    crates: BTreeMap<String, Entry>,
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
    /// This crate uses one that isn't there.
    NoDep(String, String),
    /// This crate uses itself, through these.
    Cycle(Vec<String>),
    /// This crate has a stand-in for one that it doesn't use.
    NoStandIn(String, String),
    /// This crate names a file or folder that could be anywhere.
    BadPath(String, String),
    /// We would translate this crate, which calls foreign code.
    ForeignRs(String),
    /// No crate has this name. Those that there are come with it.
    Unknown(String, Vec<String>),
    /// No upstream has a pin of this name. Those that there are come with it.
    NoPin(String, Vec<String>),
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
            Error::Same(name, [a, b]) => write!(f, "rattle/{a} and rattle/{b} are both `{name}`"),
            Error::NoDep(it, dep) => {
                write!(
                    f,
                    "rattle/{it} uses `{dep}`, and rattle/{dep}/snek.toml isn't there"
                )
            }
            Error::Cycle(it) => write!(f, "these crates use each other: {}", it.join(", ")),
            Error::NoStandIn(it, name) => {
                write!(
                    f,
                    "rattle/{it} has a stand-in for `{name}`, which it doesn't use"
                )
            }
            Error::BadPath(it, path) => {
                write!(
                    f,
                    "rattle/{it} names `{path}`, which isn't a plain path to something below"
                )
            }
            Error::ForeignRs(it) => {
                write!(
                    f,
                    "rattle/{it} has both [rs] and [foreign], and mir2rs translates no foreign call"
                )
            }
            Error::Unknown(it, known) => {
                write!(
                    f,
                    "no crate is named `{it}`; there are {}",
                    known.join(", ")
                )
            }
            Error::NoPin(it, known) => {
                write!(f, "no pin is named `{it}`; there are {}", known.join(", "))
            }
        }
    }
}

impl core::error::Error for Error {}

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

impl Foreign {
    fn check(&self, folder: &str) -> Result<(), Error> {
        let paths = self.sources.iter().chain([&self.image, &self.axioms]);
        for path in paths {
            let is_plain = |it: &str| !it.is_empty() && it != "." && it != "..";
            if !path.split('/').all(is_plain) {
                return Err(Error::BadPath(folder.to_owned(), path.clone()));
            }
        }
        Ok(())
    }
}

impl Root {
    fn check(&self) -> Result<(), Error> {
        check_word(&self.repository)?;
        check_word(&self.rattle.stdlib.release)?;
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
    pub fn new(root: Root, entries: Vec<(String, Entry)>) -> Result<Self, Error> {
        root.check()?;
        let (mut names, mut packages) = (BTreeMap::new(), BTreeMap::new());
        for (folder, entry) in &entries {
            let name = name_of(folder);
            check_name(name)?;
            let package = entry
                .rs
                .as_ref()
                .map(|it| it.package.as_deref().unwrap_or(name));
            package.map_or(Ok(()), check_name)?;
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
        let manifest = Manifest {
            crates: entries.into_iter().collect(),
            root,
        };
        for (folder, entry) in &manifest.crates {
            if let Some(foreign) = &entry.foreign {
                foreign.check(folder)?;
                if entry.rs.is_some() {
                    return Err(Error::ForeignRs(folder.clone()));
                }
            }
            let chain = manifest.walk(folder)?;
            for name in entry.rs.iter().flat_map(|it| it.stand_ins.keys()) {
                if !chain.iter().any(|it| it != folder && name_of(it) == name) {
                    return Err(Error::NoStandIn(folder.clone(), name.clone()));
                }
            }
        }
        Ok(manifest)
    }

    /// The root's file.
    pub fn root(&self) -> &Root {
        &self.root
    }

    /// The folder and those that it uses, each after those that it uses itself.
    fn walk(&self, folder: &str) -> Result<Vec<String>, Error> {
        fn visit(
            all: &BTreeMap<String, Entry>,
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
            for dep in all.get(folder).into_iter().flat_map(|it| &it.deps) {
                if !all.contains_key(dep) {
                    return Err(Error::NoDep(folder.to_owned(), dep.clone()));
                }
                visit(all, dep, open, found)?;
            }
            open.pop();
            found.push(folder.to_owned());
            Ok(())
        }
        let mut found = Vec::new();
        visit(&self.crates, folder, &mut Vec::new(), &mut found)?;
        Ok(found)
    }

    /// The programs that we translate, by the names of their packages, with their folders.
    pub fn programs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.crates.iter().filter_map(|(folder, it)| {
            let package = it.rs.as_ref()?.package.as_deref();
            Some((package.unwrap_or(name_of(folder)), folder.as_str()))
        })
    }

    /// The name of the package that is made of this folder's crate, if any is.
    pub fn program_in(&self, folder: &str) -> Option<&str> {
        self.programs().find(|it| it.1 == folder).map(|it| it.0)
    }

    /// The folder of a crate, by its package's name, its own or its folder in rattle/. A package's name comes first.
    pub fn folder(&self, name: &str) -> Result<&str, Error> {
        let folders = || self.crates.keys().map(String::as_str);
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
        self.crates.get(folder)?;
        // `new` walked each of them.
        self.walk(folder).ok()
    }

    /// The names of the crates that this folder's crate can use.
    pub fn below(&self, folder: &str) -> Option<Vec<String>> {
        let mut chain = self.chain(folder)?;
        chain.pop();
        Some(chain.iter().map(|it| name_of(it).to_owned()).collect())
    }

    /// Whether this folder has a `snek.toml`.
    pub fn has(&self, folder: &str) -> bool {
        self.crates.contains_key(folder)
    }

    /// The Rust that is made of this folder's crate, if any is.
    pub fn rs(&self, folder: &str) -> Option<&Rs> {
        self.crates.get(folder)?.rs.as_ref()
    }

    /// The foreign code of this folder's crate, if it says that it has any.
    pub fn foreign(&self, folder: &str) -> Option<&Foreign> {
        self.crates.get(folder)?.foreign.as_ref()
    }

    /// All crates' folders.
    pub fn crates(&self) -> impl Iterator<Item = &str> {
        self.crates.keys().map(String::as_str)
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
            let is_tested = rs
                .targets
                .as_ref()
                .unwrap_or(&self.root.targets)
                .contains(&runner);
            found.extend(is_tested.then_some(package));
            let wrappers = rs.wrappers.iter();
            let chosen = wrappers.filter(|it| it.1.contains(&runner) || (is_build && is_tested));
            found.extend(chosen.map(|it| it.0.as_str()));
        }
        found
    }
}
