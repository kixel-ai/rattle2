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
use rattle_ir::stdlib::LIBRARY;
pub use snek_manifest::{
    Avx2, Bench, Binaries, Bundle, C, CratePattern, Entry, External, Ffi, Foreign, Generated, Glue,
    Host, Hosted, Js, Oracle, Rattle, Rs, Runner, Targets, ToolHost, Tools, Upstream,
    check_package_name, crates, crates_dir, normalize_name,
};
pub type Root = snek_manifest::Root<Rattle>;

#[cfg(test)]
mod test;

pub trait CheckExternal {
    fn check(&self, name: &str) -> Result<(), Error>;
}
impl CheckExternal for External {
    /// Checks that a crate of this name can be there.
    fn check(&self, name: &str) -> Result<(), Error> {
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
        if normalize_name(&self.path).ok().as_deref() != Some(name) {
            return bad(
                "has a `path` to a folder of another name, which Rattle would give the crate",
            );
        }
        Ok(())
    }
}

/// What its commit has of a crate of another repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outside {
    /// Where it is from.
    pub from: External,
    /// The names of the crates that it uses: of other repositories too, or ones that `snek` can bring, which it shares with ours.
    pub deps: Vec<String>,
    /// Whether its `snek.toml` says that its bodies are only for proofs.
    pub is_model_only: bool,
    /// The hash of each file that decides its proof, by Git's name for that, such as `COMMIT:rattle/a/src/lib.rt`.
    pub files: BTreeMap<String, Digest>,
}

/// What stands for the folder in rattle/ of a crate of another repository.
pub fn outside_folder(name: &str) -> String {
    format!("external/{name}")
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

/// All of them, checked.
#[derive(Debug)]
pub struct Manifest {
    root: Root,
    /// By their folders in rattle/, or by what stands for that.
    crates: BTreeMap<String, Entry>,
    /// Normalized Rattle module names to repository-relative crate keys.
    by_name: BTreeMap<String, String>,
    /// Repository-relative crate keys to their normalized module names.
    module_names: BTreeMap<String, String>,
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
    /// The `aliases` of this crate say this, which makes no sense.
    BadAliases(String, String),
    /// This crate is `model-only`, and something is made of its MIR.
    TranslatedModel(String),
    /// This crate names a file or folder that could be anywhere.
    BadPath(String, String),
    /// We would translate this crate, which calls foreign code.
    ForeignRs(String),
    /// A native foreign image cannot be linked into a hosted executable.
    HostedForeign(String),
    /// This crate selects dispatch boundaries without leaf dispatch.
    BadAvx2(String, String),
    BadFfi(String, String),
    /// This crate's `[c]` stands beside another table that leaves no room for it.
    OtherThanC(String, &'static str),
    /// A driver must name its imports and a facade needs drivers.
    BadDriver(String),
    /// A translation has no exports, targets or explanation for missing coverage.
    Coverage(String, &'static str),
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
            Error::TranslatedModel(it) => write!(
                f,
                "{it} is `model-only`, so its bodies are only for proofs, and it can have no [rs], [c], [js] or [ffi]"
            ),
            Error::NoStandIn(it, name) => {
                write!(
                    f,
                    "`{it}` has a stand-in for `{name}`, which it doesn't use"
                )
            }
            Error::BadDriver(it) => write!(
                f,
                "`{it}` needs [c] drivers and imports for [ffi] exports, or [c] exports for generated glue"
            ),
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
            Error::BadAliases(it, why) => write!(f, "the aliases of `{it}`: {why}"),
            Error::BadFfi(it, why) => write!(f, "the [ffi] of `{it}`: {why}"),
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
            Error::Coverage(it, why) => write!(f, "`{it}` {why}"),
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

/// The normalized Rust module name of the crate in this folder.
pub fn module_name(folder: &str) -> String {
    normalize_name(folder).unwrap_or_else(|_| name_of(folder).replace('-', "_"))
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
    for folder in folders {
        let name = normalize_name(folder).map_err(|_| Error::BadName(folder.clone()))?;
        if !seen.insert(name.clone()) {
            return Err(Error::Twice {
                program: program.to_owned(),
                name,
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

/// Checks that this can be the `repository` of a root: an owner and a name, as GitHub has them.
pub fn check_repository(repository: &str) -> Result<(), Error> {
    check_word(repository)?;
    let parts: Vec<_> = repository.split('/').collect();
    let is_plain = |it: &&str| !it.is_empty() && *it != "." && *it != "..";
    if parts.len() == 2 && parts.iter().all(is_plain) {
        Ok(())
    } else {
        Err(Error::BadWord(repository.to_owned()))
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

trait CheckForeign {
    fn check(&self, folder: &str) -> Result<(), Error>;
}
impl CheckForeign for Foreign {
    fn check(&self, folder: &str) -> Result<(), Error> {
        let paths = self.sources.iter().chain([&self.image, &self.axioms]);
        paths.clone().try_for_each(|it| check_path(folder, it))?;
        if let Some(hosted) = &self.hosted {
            hosted
                .c
                .iter()
                .chain(&hosted.drivers)
                .chain([&hosted.axioms])
                .try_for_each(|it| check_path(folder, it))?;
            if hosted.imports.is_empty() {
                return Err(Error::BadPath(
                    folder.to_owned(),
                    "[foreign.hosted] needs nonempty imports".to_owned(),
                ));
            }
            if hosted.signatures.len() != hosted.imports.len()
                || hosted
                    .imports
                    .keys()
                    .any(|it| !hosted.signatures.contains_key(it))
                || hosted
                    .signatures
                    .keys()
                    .any(|it| !hosted.imports.contains_key(it))
                || hosted
                    .signatures
                    .values()
                    .any(|it| !it.starts_with("fn(") || it.contains(['\n', '\0']))
            {
                return Err(Error::BadPath(
                    folder.to_owned(),
                    "[foreign.hosted] signatures must cover imports with valid fn(...) text"
                        .to_owned(),
                ));
            }
            if hosted.c.is_empty() && hosted.drivers.is_empty() {
                return Err(Error::BadPath(
                    folder.to_owned(),
                    "[foreign.hosted] needs c or drivers".to_owned(),
                ));
            }
            let valid_symbol = |symbol: &str| {
                let mut chars = symbol.bytes();
                chars
                    .next()
                    .is_some_and(|it| it == b'_' || it.is_ascii_alphabetic())
                    && chars.all(|it| it == b'_' || it.is_ascii_alphanumeric())
            };
            if hosted
                .imports
                .keys()
                .any(|it| it.is_empty() || it.contains(['\n', '\0']))
                || hosted.imports.values().any(|it| !valid_symbol(it))
            {
                return Err(Error::BadPath(
                    folder.to_owned(),
                    "[foreign.hosted] has an invalid import or symbol".to_owned(),
                ));
            }
            if hosted
                .libraries
                .iter()
                .any(|it| !it.starts_with("-l") && !it.starts_with("-framework"))
            {
                return Err(Error::BadPath(
                    folder.to_owned(),
                    "[foreign.hosted] libraries must use -l or -framework".to_owned(),
                ));
            }
            if hosted
                .flags
                .iter()
                .any(|it| it.starts_with("-L") || it.contains('/') || it.contains('\\'))
            {
                return Err(Error::BadPath(
                    folder.to_owned(),
                    "[foreign.hosted] flags cannot name paths".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

trait CheckOracle {
    fn check(&self, folder: &str, root: &Root) -> Result<(), Error>;
}
impl CheckOracle for Oracle {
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

pub trait RootExt {
    fn check(&self) -> Result<(), Error>;
    fn pin(&self, name: &str) -> Result<&str, Error>;
}
impl RootExt for Root {
    fn check(&self) -> Result<(), Error> {
        self.repository.as_deref().map_or(Ok(()), check_word)?;
        if self.crates.is_empty() {
            return Err(Error::BadPath("the root".into(), "crates is empty".into()));
        }
        let mut patterns = BTreeSet::new();
        for pattern in &self.crates {
            let parsed = CratePattern::parse(pattern)
                .map_err(|_| Error::BadPath("the root".into(), pattern.clone()))?;
            if !patterns.insert(parsed) {
                return Err(Error::BadPath("the root".into(), pattern.clone()));
            }
        }
        for skipped in &self.skipped {
            check_path("the root", skipped)?;
        }
        check_commit(&self.rattle.commit)?;
        let pins = self.upstream.values().flat_map(|it| it.pins.values());
        pins.map(String::as_str).try_for_each(check_commit)
    }

    /// The commit of a pin such as `moq.wire`.
    fn pin(&self, name: &str) -> Result<&str, Error> {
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
                if dep.contains('/') {
                    return Err(Error::BadPath("dependency".to_owned(), dep.clone()));
                }
                if root.external.contains_key(dep) {
                    *dep = outside_folder(dep);
                }
            }
        }
        let (mut names, mut packages): (BTreeMap<String, String>, BTreeMap<String, String>) =
            (BTreeMap::new(), BTreeMap::new());
        for (folder, entry) in &entries {
            let name =
                normalize_name(folder).map_err(|_| Error::BadName(name_of(folder).to_owned()))?;
            let package = entry
                .rs
                .as_ref()
                .map(|rs| {
                    let raw = rs.package.as_deref().unwrap_or(name_of(folder));
                    check_package_name(raw)
                        .map(|normalized| (raw.to_owned(), normalized))
                        .map_err(|_| Error::BadName(raw.to_owned()))
                })
                .transpose()?;
            let mut seen = BTreeSet::new();
            for dep in &entry.program_deps {
                if entry.deps.contains(dep) || !seen.insert(dep) {
                    return Err(Error::Duplicate(folder.clone(), dep.clone()));
                }
            }
            let same = |name: &str, before: &String| {
                Error::Same(name.to_owned(), [before.clone(), folder.clone()])
            };
            if let Some(before) = names.insert(name.clone(), folder.clone()) {
                return Err(same(&name, &before));
            }
            if let Some((raw, package)) = package
                && let Some(before) = packages.insert(package.replace('-', "_"), folder.clone())
            {
                return Err(same(&raw, &before));
            }
        }
        let outside = root.external.iter().map(|(name, from)| {
            let it = Outside {
                from: from.clone(),
                deps: Vec::new(),
                is_model_only: false,
                files: BTreeMap::new(),
            };
            (name.clone(), it)
        });
        let outside = outside.collect();
        let mut manifest = Manifest {
            crates: entries.into_iter().collect(),
            module_names: names
                .iter()
                .map(|(name, folder)| (folder.clone(), name.clone()))
                .collect(),
            by_name: names,
            is_resolved: root.external.is_empty(),
            root,
            outside: BTreeMap::new(),
        };
        for entry in manifest.crates.values_mut() {
            for dep in entry.deps.iter_mut().chain(entry.program_deps.iter_mut()) {
                if dep.starts_with("external/") {
                    continue;
                }
                if let Ok(name) = normalize_name(dep)
                    && let Some(folder) = manifest.by_name.get(&name)
                {
                    *dep = folder.clone();
                }
            }
        }
        manifest.add(outside)?;
        for (folder, entry) in &manifest.crates {
            entry
                .check_ffi()
                .map_err(|why| Error::BadFfi(folder.clone(), why))?;
            if let Some(rs) = &entry.rs {
                rs.avx2
                    .check(&rs.avx2_roots)
                    .map_err(|why| Error::BadAvx2(folder.clone(), why))?;
            }
            if let Some(foreign) = &entry.foreign {
                foreign.check(folder)?;
                if entry.hosted && foreign.hosted.is_none() {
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
                let mut sources = c.sources.iter().chain(&c.drivers);
                sources.try_for_each(|it| check_path(folder, it))?;
            }
            let facade = entry.ffi.as_ref().is_some_and(|it| !it.exports.is_empty());
            let drivers = entry.c.as_ref().filter(|it| !it.drivers.is_empty());
            if (facade && drivers.is_none())
                || drivers
                    .is_some_and(|it| it.imports.is_empty() || facade != it.exports.is_empty())
            {
                return Err(Error::BadDriver(folder.clone()));
            }
            if let Some(js) = &entry.js
                && (js.exports.is_empty()
                    || entry.rs.is_some()
                    || entry.c.is_some()
                    || entry.foreign.is_some())
            {
                return Err(Error::BadJs(folder.clone()));
            }
            if entry.model_only
                && (entry.rs.is_some()
                    || entry.c.is_some()
                    || entry.js.is_some()
                    || entry.ffi.is_some())
            {
                return Err(Error::TranslatedModel(folder.clone()));
            }
            if !entry.aliases.is_empty() && entry.rs.is_none() && entry.js.is_none() {
                let why = "it has no [rs] or [js], so no binding is made of it";
                return Err(Error::BadAliases(folder.clone(), why.into()));
            }
            if let Some(rs) = &entry.rs {
                if rs.exports.is_empty() {
                    return Err(Error::Coverage(
                        folder.clone(),
                        "needs nonempty [rs] exports",
                    ));
                }
                if matches!(&rs.targets, Some(Targets::External))
                    && (rs.test_32bit || !rs.wrappers.is_empty())
                {
                    return Err(Error::Coverage(
                        folder.clone(),
                        "has external targets with test-32bit or wrappers",
                    ));
                }
                if matches!(&rs.targets, Some(Targets::Workspace(it)) if it.is_empty()) {
                    return Err(Error::Coverage(
                        folder.clone(),
                        "needs nonempty [rs] targets",
                    ));
                }
            }
            if !facade && entry.c.as_ref().is_some_and(|c| c.exports.is_empty()) {
                return Err(Error::Coverage(
                    folder.clone(),
                    "needs nonempty [c] exports",
                ));
            }
            if manifest
                .no_interp_reason(folder)
                .is_some_and(|why| why.trim().is_empty())
            {
                return Err(Error::Coverage(
                    folder.clone(),
                    "has a blank no-interp-reason",
                ));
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
        manifest.check_uses(None)?;
        Ok(manifest)
    }

    /// Checks what each crate uses, or each of these.
    fn check_uses(&self, only: Option<&[String]>) -> Result<(), Error> {
        let is_asked = |folder: &String| only.is_none_or(|it| it.contains(folder));
        for (folder, entry) in self.crates.iter().filter(|it| is_asked(it.0)) {
            let chain = self.walk(folder, true, &entry.program_deps)?;
            // It may be one that a crate uses of which nothing is known yet.
            if !self.is_resolved && chain.iter().any(|it| self.outside.contains_key(it)) {
                continue;
            }
            for name in entry.rs.iter().flat_map(|it| it.stand_ins.keys()) {
                if !chain
                    .iter()
                    .any(|it| it != folder && normalize_name(it).ok().as_deref() == Some(name))
                {
                    return Err(Error::NoStandIn(folder.clone(), name.clone()));
                }
            }
            for path in entry.aliases.sources() {
                let name = path.split("::").next().unwrap_or(path);
                if !chain
                    .iter()
                    .any(|it| normalize_name(it).ok().as_deref() == Some(name))
                {
                    let why = format!("`{path}` is of a crate that it doesn't use");
                    return Err(Error::BadAliases(folder.clone(), why));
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
            if let Some(ours) = self
                .crates()
                .find(|it| normalize_name(it).ok().as_deref() == Some(name.as_str()))
            {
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
                        false => normalize_name(it)
                            .ok()
                            .and_then(|name| self.by_name.get(&name).cloned())
                            .unwrap_or_else(|| it.clone()),
                    })
                    .collect(),
                model_only: it.is_model_only,
                ..Entry::default()
            };
            let folder = outside_folder(&name);
            self.crates.insert(folder.clone(), entry);
            self.outside.insert(folder, it);
        }
        Ok(())
    }

    /// Takes what the commits have of the crates of other repositories, by name: those of the root's `[external]`, and all that
    /// they use. `brought` has those that `snek` brings for them, by their folders. With `roots`, `outside` has only what those
    /// crates use, so it keeps them and all that they use, and no other crate.
    pub fn resolve(
        mut self,
        outside: BTreeMap<String, Outside>,
        brought: Vec<(String, Entry)>,
        roots: Option<&[String]>,
    ) -> Result<Self, Error> {
        for (folder, entry) in brought {
            let normalized = normalize_name(&folder).map_err(|_| Error::BadName(folder.clone()))?;
            if let Some(ours) = self
                .crates()
                .find(|it| normalize_name(it).ok().as_deref() == Some(normalized.as_str()))
            {
                let places = [ours.to_owned(), folder.clone()];
                return Err(Error::Same(normalized, places));
            }
            let name = normalize_name(&folder).map_err(|_| Error::BadName(folder.clone()))?;
            self.by_name.insert(name, folder.clone());
            self.module_names.insert(
                folder.clone(),
                normalize_name(&folder).map_err(|_| Error::BadName(folder.clone()))?,
            );
            self.crates.insert(folder, entry);
        }
        for entry in self.crates.values_mut() {
            for dep in entry.deps.iter_mut().chain(entry.program_deps.iter_mut()) {
                if dep.starts_with("external/") {
                    continue;
                }
                if let Ok(name) = normalize_name(dep)
                    && let Some(folder) = self.by_name.get(&name)
                {
                    *dep = folder.clone();
                }
            }
        }
        self.add(outside)?;
        if let Some(roots) = roots {
            self.keep(roots)?;
        }
        self.is_resolved = true;
        self.check_uses(roots)?;
        Ok(self)
    }

    /// Forgets all crates but these and what they use, which are only libraries then.
    fn keep(&mut self, roots: &[String]) -> Result<(), Error> {
        let mut kept = BTreeSet::new();
        for root in roots {
            let program = self.crates.get(root).map(|it| it.program_deps.as_slice());
            kept.extend(self.walk(root, true, program.unwrap_or_default())?);
        }
        self.crates.retain(|folder, _| kept.contains(folder));
        let others = self.crates.iter_mut().filter(|it| !roots.contains(it.0));
        for (_, entry) in others {
            entry.program_deps.clear();
        }
        self.outside.retain(|folder, _| kept.contains(folder));
        self.module_names.retain(|folder, _| kept.contains(folder));
        self.by_name.retain(|_, folder| kept.contains(folder));
        Ok(())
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
        let folder = self.key(folder).unwrap_or(folder);
        self.path_of(folder)
    }

    /// Resolves a folder that is already relative to the repository's crate roots.
    fn path_of(&self, folder: &str) -> String {
        let rooted = self.root.crates.iter().any(|pattern| {
            let Ok(pattern) = CratePattern::parse(pattern) else {
                return false;
            };
            let mut candidate = Some(folder);
            while let Some(path) = candidate {
                if pattern.matches(path) {
                    return true;
                }
                candidate = path.rsplit_once('/').map(|(parent, _)| parent);
            }
            false
        });
        if rooted || folder.starts_with("rattle/") || folder.starts_with("external/") {
            folder.to_owned()
        } else {
            format!("rattle/{folder}")
        }
    }

    /// Resolves a package or normalized crate name to its repository-relative folder.
    fn key<'a>(&'a self, folder: &'a str) -> Option<&'a str> {
        if self.crates.contains_key(folder) {
            Some(folder)
        } else {
            self.folder(folder).ok()
        }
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
        self.programs().chain(others.map(|(folder, _)| {
            (
                self.module_names
                    .get(folder)
                    .map(String::as_str)
                    .unwrap_or_else(|| name_of(folder)),
                folder.as_str(),
            )
        }))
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
            .or_else(|| {
                self.by_name
                    .get(name.replace('-', "_").as_str())
                    .map(String::as_str)
            })
            .or_else(|| {
                let path = self.path_of(name);
                folders().find(|it| *it == path)
            })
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
        let folder = self.key(folder)?;
        let entry = self.crates.get(folder)?;
        self.walk(folder, true, &entry.program_deps).ok()
    }

    /// The same without what only crates of other repositories use, which is the same whether those are here or not.
    pub fn declared(&self, folder: &str) -> Option<Vec<String>> {
        let folder = self.key(folder)?;
        let entry = self.crates.get(folder)?;
        self.walk(folder, false, &entry.program_deps).ok()
    }

    /// What the manifest declares when this crate is used as a library, for the MIR source hash.
    pub fn library_declared(&self, folder: &str) -> Option<Vec<String>> {
        let folder = self.key(folder)?;
        self.crates.get(folder)?;
        self.walk(folder, false, &[]).ok()
    }

    /// The chain of a crate as a library, excluding its program-only dependencies.
    pub fn library_chain(&self, folder: &str) -> Option<Vec<String>> {
        let folder = self.key(folder)?;
        self.crates.get(folder)?;
        self.walk(folder, true, &[]).ok()
    }

    /// The names a dependency or a library's tests can use.
    pub fn library_below(&self, folder: &str) -> Option<Vec<String>> {
        let folder = self.key(folder)?;
        let mut chain = self.library_chain(folder)?;
        chain.pop();
        Some(
            chain
                .iter()
                .map(|it| normalize_name(it).unwrap_or_else(|_| name_of(it).to_owned()))
                .collect(),
        )
    }

    /// The names of the crates that this folder's crate can use.
    pub fn below(&self, folder: &str) -> Option<Vec<String>> {
        let mut chain = self.chain(folder)?;
        chain.pop();
        Some(
            chain
                .iter()
                .map(|it| normalize_name(it).unwrap_or_else(|_| name_of(it).to_owned()))
                .collect(),
        )
    }

    /// The names of the crates that a crate can use, one that isn't the last of those that are proved together, after these. It
    /// sees just those that it names and that those use, so that an edit to another makes no proof of it stale. A list of folders
    /// can lack one of them, or have a crate with no `snek.toml`: then it sees all before it, as the last one always does.
    pub fn seen(&self, folder: Option<&str>, before: Vec<String>) -> Vec<String> {
        let used = folder.and_then(|it| self.library_below(it));
        let used = used.filter(|it| it.iter().all(|it| before.contains(it)));
        used.unwrap_or(before)
    }

    /// Why the remaining exports have no direct interpreter calls.
    pub fn no_interp_reason(&self, folder: &str) -> Option<&str> {
        self.rs(folder)
            .and_then(|it| it.no_interp_reason.as_deref())
            .or_else(|| self.c(folder)?.no_interp_reason.as_deref())
    }

    /// What is printed of this folder's program, and run in the interpreter, if we keep any of it.
    pub fn wanted(&self, folder: &str) -> Option<Wanted> {
        if let Some(it) = self.c(folder) {
            return Some(Wanted {
                shown: it.shown.clone(),
                exports: match self.facade(folder) {
                    Some(exports) => exports.to_vec(),
                    None => it.exports.keys().cloned().collect(),
                },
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

    /// The names of the crates whose bodies are only for proofs, of other repositories too.
    pub fn model_only(&self) -> Vec<String> {
        let all = self.crates.iter().filter(|it| it.1.model_only);
        all.map(|it| normalize_name(it.0).unwrap_or_else(|_| name_of(it.0).to_owned()))
            .collect()
    }

    /// Whether this folder's crate is one.
    pub fn is_model_only(&self, folder: &str) -> bool {
        self.key(folder)
            .and_then(|it| self.crates.get(it))
            .is_some_and(|it| it.model_only)
    }

    /// The Rust that is made of this folder's crate, if any is.
    pub fn rs(&self, folder: &str) -> Option<&Rs> {
        self.crates.get(self.key(folder)?)?.rs.as_ref()
    }

    /// Whether this crate's tests run on 32-bit targets.
    pub fn test_32bit(&self, folder: &str) -> bool {
        self.crates
            .get(self.key(folder).unwrap_or(folder))
            .is_some_and(|entry| entry.rs.as_ref().is_some_and(|rs| rs.test_32bit))
    }

    /// The library that C calls of this folder's crate, if there is one.
    pub fn c(&self, folder: &str) -> Option<&C> {
        self.crates.get(self.key(folder)?)?.c.as_ref()
    }

    /// What a driver facade exports to its generated glue, if this folder's crate is one.
    pub fn facade(&self, folder: &str) -> Option<&[String]> {
        let ffi = self.crates.get(self.key(folder)?)?.ffi.as_ref()?;
        (!ffi.exports.is_empty()).then_some(&ffi.exports)
    }

    /// The exports of a program kept only for web tests.
    pub fn js(&self, folder: &str) -> Option<&Js> {
        self.crates.get(self.key(folder)?)?.js.as_ref()
    }

    /// The foreign code of this folder's crate, if it says that it has any.
    pub fn foreign(&self, folder: &str) -> Option<&Foreign> {
        self.crates.get(self.key(folder)?)?.foreign.as_ref()
    }

    /// Whether standalone executable builds of this crate explicitly use hosted mir2llvm.
    pub fn hosted(&self, folder: &str) -> bool {
        self.crates
            .get(self.key(folder).unwrap_or(folder))
            .is_some_and(|entry| entry.hosted)
    }

    /// What writes this folder's crate, if Git doesn't have it whole.
    pub fn generated(&self, folder: &str) -> Option<&Generated> {
        self.crates.get(self.key(folder)?)?.generated.as_ref()
    }

    /// What this folder's crate is a port of, if it says.
    pub fn oracle(&self, folder: &str) -> Option<&Oracle> {
        self.crates.get(self.key(folder)?)?.oracle.as_ref()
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
        self.crates
            .get(self.key(folder).unwrap_or(folder))
            .is_some_and(|it| it.is_brought)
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
            let targets = match &rs.targets {
                Some(Targets::External) => continue,
                Some(Targets::Workspace(it)) => it,
                None => &self.root.targets,
            };
            let is_tested = match runner {
                Runner::Avx2 => rs.avx2 != Avx2::Off,
                _ => targets.contains(&runner),
            };
            found.extend(is_tested.then_some(package));
            let wrappers = rs.wrappers.iter();
            let chosen = wrappers.filter(|it| it.1.contains(&runner) || (is_build && is_tested));
            found.extend(chosen.map(|it| it.0.as_str()));
        }
        found
    }
}
