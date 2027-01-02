//! Repository and crate manifests and crate discovery.
mod discovery;
pub use discovery::{PARTS, adapt_crates, discover, discover_tree, index_crates, is_skipped};
extern crate alloc;
mod aliases;
mod digest;
pub use aliases::Aliases;
pub use digest::Digest;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(try_from = "toml::Value")]
pub enum Avx2 {
    #[default]
    Off,
    Exports,
    Leaves,
}
impl TryFrom<toml::Value> for Avx2 {
    type Error = &'static str;
    fn try_from(value: toml::Value) -> Result<Self, Self::Error> {
        match value {
            toml::Value::Boolean(false) => Ok(Self::Off),
            toml::Value::Boolean(true) => Ok(Self::Exports),
            toml::Value::String(value) if value == "leaves" => Ok(Self::Leaves),
            _ => Err(r#"`avx2` must be false, true or "leaves""#),
        }
    }
}
impl Avx2 {
    pub fn check(self, roots: &[String]) -> Result<(), String> {
        if self != Self::Leaves && !roots.is_empty() {
            Err("`avx2-roots` requires `avx2 = \"leaves\"`".into())
        } else {
            Ok(())
        }
    }
}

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
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Root<Pin = Option<Rattle>> {
    /// The repository-relative crate roots and patterns.
    #[serde(default = "crates")]
    #[serde(deserialize_with = "patterns")]
    pub crates: Vec<String>,
    /// Repository-relative folders with proofs that `snek` leaves to something else.
    #[serde(default)]
    pub skipped: BTreeSet<String>,
    /// Where a crate's Rust is tested, unless its own file says.
    #[serde(default = "host_only")]
    pub targets: Vec<Runner>,
    /// The repository on GitHub that owns these crates. One with only crates of Cargo to release needs none.
    pub repository: Option<String>,
    /// How `snek release` plans and bumps the crates of Cargo, which reads it itself.
    pub release: Option<Release>,
    /// Public HTTPS base for MIR and line maps, and for the standard library of a `[rattle]` that this file has.
    #[serde(rename = "mir-url")]
    pub mir_url: Option<String>,
    /// What proves all crates.
    pub rattle: Pin,
    /// LLVM and Binaryen for hosts that have no fitting ones.
    pub tools: Option<Tools>,
    /// What the ports are from, by name.
    #[serde(default)]
    pub upstream: BTreeMap<String, Upstream>,
    /// The crates of other repositories that ours use, by name.
    #[serde(default)]
    pub external: BTreeMap<String, External>,
}

fn patterns<'de, D: Deserializer<'de>>(de: D) -> Result<Vec<String>, D::Error> {
    let all = Vec::<String>::deserialize(de)?;
    for pattern in &all {
        CratePattern::parse(pattern).map_err(D::Error::custom)?;
    }
    Ok(all)
}

pub fn is_commit(commit: &str) -> bool {
    commit.len() == 40
        && commit
            .bytes()
            .all(|it| it.is_ascii_digit() || (b'a'..=b'f').contains(&it))
}

pub fn is_relative(path: &str) -> bool {
    !path.contains(['\\', ':'])
        && !path.chars().any(char::is_control)
        && path.split('/').all(|it| !matches!(it, "" | "." | ".."))
}

fn relative<'de, D: Deserializer<'de>>(de: D) -> Result<String, D::Error> {
    let path = String::deserialize(de)?;
    if !is_relative(&path) {
        return Err(D::Error::custom(format!("invalid relative path {path:?}")));
    }
    Ok(path)
}

fn paths<'de, D: Deserializer<'de>>(de: D) -> Result<Vec<String>, D::Error> {
    let all = Vec::<String>::deserialize(de)?;
    if let Some(path) = all.iter().find(|path| !is_relative(path)) {
        return Err(D::Error::custom(format!("invalid relative path {path:?}")));
    }
    Ok(all)
}

fn commit<'de, D: Deserializer<'de>>(de: D) -> Result<String, D::Error> {
    let rev = String::deserialize(de)?;
    if !is_commit(&rev) {
        return Err(D::Error::custom(
            "invalid `rev`: expected a 40-digit lowercase commit hash",
        ));
    }
    Ok(rev)
}

/// A crate of another repository, at one commit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct External {
    /// Where Git gets that, over HTTPS.
    pub git: String,
    /// The commit, which no branch, tag or shorter hash can stand for.
    #[serde(deserialize_with = "commit")]
    pub rev: String,
    /// The crate's folder there.
    #[serde(deserialize_with = "relative")]
    pub path: String,
}

/// The folder with the crates of a repository that says no other.
pub fn crates() -> Vec<String> {
    vec![format!("{}/*", crates_dir())]
}

/// The historical default directory, retained for command helpers that need a staging base.
pub fn crates_dir() -> String {
    "rattle".to_owned()
}

/// A validated repository-relative crate root pattern.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum CratePattern {
    /// One literal directory.
    Exact(String),
    /// Direct children of `parent` whose final component starts and ends with these strings.
    Glob {
        parent: String,
        prefix: String,
        suffix: String,
    },
}

impl CratePattern {
    /// Parse a single root pattern, refusing ambiguous or unsafe syntax.
    pub fn parse(pattern: &str) -> Result<Self, String> {
        if pattern.is_empty()
            || pattern.starts_with('/')
            || pattern.ends_with('/')
            || pattern.contains(['\\', ':'])
            || pattern.chars().any(char::is_whitespace)
            || pattern.contains("**")
            || pattern.contains(['?', '[', ']'])
        {
            return Err(format!("invalid crate pattern {pattern:?}"));
        }
        let parts: Vec<_> = pattern.split('/').collect();
        if parts
            .iter()
            .any(|it| it.is_empty() || *it == "." || *it == ".." || it.starts_with('.'))
        {
            return Err(format!("invalid crate pattern {pattern:?}"));
        }
        let stars = pattern.matches('*').count();
        if stars > 1 {
            return Err(format!(
                "invalid crate pattern {pattern:?}: more than one `*`"
            ));
        }
        let Some(_) = pattern.find('*') else {
            return Ok(Self::Exact(pattern.to_owned()));
        };
        let last = parts.last().expect("nonempty pattern");
        if parts[..parts.len() - 1].iter().any(|it| it.contains('*')) {
            return Err(format!(
                "invalid crate pattern {pattern:?}: `*` must be final"
            ));
        }
        let parent = parts[..parts.len() - 1].join("/");
        let (prefix, suffix) = last
            .split_once('*')
            .expect("the pattern has one star in its final segment");
        Ok(Self::Glob {
            parent,
            prefix: prefix.to_owned(),
            suffix: suffix.to_owned(),
        })
    }

    /// Whether a direct child name matches this pattern.
    pub fn matches(&self, path: &str) -> bool {
        match self {
            Self::Exact(wanted) => wanted == path,
            Self::Glob {
                parent,
                prefix,
                suffix,
            } => {
                let (got_parent, child) = path.rsplit_once('/').unwrap_or(("", path));
                got_parent == parent
                    && !child.is_empty()
                    && !child.starts_with('.')
                    && child != "target"
                    && child
                        .strip_prefix(prefix)
                        .is_some_and(|rest| rest.ends_with(suffix))
            }
        }
    }
}

/// Normalize a crate directory's final component to the module name Rattle uses.
pub fn normalize_name(raw: &str) -> Result<String, String> {
    let raw = raw.rsplit('/').next().unwrap_or(raw);
    if raw.is_empty() || raw.split('-').any(str::is_empty) {
        return Err(format!("invalid crate name {raw:?}"));
    }
    let name = raw.replace('-', "_");
    let mut chars = name.chars();
    let valid = chars
        .next()
        .is_some_and(|it| it == '_' || it.is_ascii_lowercase())
        && chars.all(|it| it == '_' || it.is_ascii_lowercase() || it.is_ascii_digit());
    if !valid || name == "_" || rattle_ir::stdlib::names().contains(&name.as_str()) {
        return Err(format!("invalid crate name {raw:?}"));
    }
    Ok(name)
}

/// Validate a Cargo package name and return its normalized Rattle module name.
pub fn check_package_name(name: &str) -> Result<String, String> {
    if name.is_empty() || name.contains('/') {
        return Err(format!("invalid package name {name:?}"));
    }
    normalize_name(name)
}

/// Whether a path inside a crate is an input read by Rattle.
pub fn is_rattle_part(part: &str) -> bool {
    (part.starts_with("src/") && part.ends_with(".rt"))
        || ((part.starts_with("specs/")
            || part.starts_with("lemmas/")
            || part.starts_with("proofs/"))
            && part.ends_with(".antt"))
}

fn host_only() -> Vec<Runner> {
    [Runner::Host].into()
}

/// The pinned Rattle.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Rattle {
    /// The commit of its source.
    pub commit: String,
    /// Public HTTPS base for the bundles of its standard library, if that isn't the `mir-url` beside this pin.
    pub url: Option<String>,
    /// What each host that proves runs of it, in the order of their names. The keys of a host's steps have its own, and no `sources.sha256`
    /// has any, so that it is the same whichever of them wrote it.
    pub hosts: BTreeMap<Host, Binaries>,
}

/// A host that Rattle can prove on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[non_exhaustive]
pub enum Host {
    /// ARM64 macOS, whose compiler `mir2llvm` makes.
    #[serde(rename = "aarch64-darwin")]
    Arm64Darwin,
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
            Host::Arm64Darwin => "aarch64-darwin",
            Host::Arm64Linux => "aarch64-linux",
            Host::X64Linux => "x86_64-linux",
        }
    }

    /// The one with this architecture and system, by Rust's names for them.
    pub fn of(arch: &str, os: &str) -> Option<Self> {
        match (arch, os) {
            ("aarch64", "macos") => Some(Host::Arm64Darwin),
            ("aarch64", "linux") => Some(Host::Arm64Linux),
            ("x86_64", "linux") => Some(Host::X64Linux),
            _ => None,
        }
    }
}

/// The pinned files for one host.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Binaries {
    /// The hash of its compiler.
    pub compiler: Digest,
    /// The hash of the bundle with that compiler, the logic and the proven standard library.
    pub stdlib: Digest,
    /// The hash of the path and the bytes of each file in that bundle, as `snek toolchain` says it. Without it nothing proves there. A
    /// commit from before this key has none.
    pub manifest: Option<Digest>,
}

/// The pinned bundles of LLVM and Binaryen. No proof covers what they make.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "ToolsTable")]
pub struct Tools {
    /// Public HTTPS base for the bundles, instead of the `mir-url` beside the hosts that apply.
    pub url: Option<String>,
    /// The bundle for each host. Without this, those that `snek` pins itself.
    pub hosts: Option<BTreeMap<ToolHost, Bundle>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct ToolsTable {
    url: Option<String>,
    hosts: Option<BTreeMap<ToolHost, Bundle>>,
}

impl TryFrom<ToolsTable> for Tools {
    type Error = &'static str;
    fn try_from(ToolsTable { url, hosts }: ToolsTable) -> Result<Self, Self::Error> {
        if url.is_none() && hosts.is_none() {
            return Err("`[tools]` needs a `url` or `hosts`");
        }
        Ok(Self { url, hosts })
    }
}

/// A host that has a bundle of tools. Unlike a [`Host`], it need not prove.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[non_exhaustive]
pub enum ToolHost {
    /// ARM64 macOS.
    #[serde(rename = "aarch64-darwin")]
    Arm64Darwin,
    /// ARM64 Linux with glibc.
    #[serde(rename = "aarch64-linux")]
    Arm64Linux,
    /// x86-64 Linux with glibc.
    #[serde(rename = "x86_64-linux")]
    X64Linux,
    /// x86-64 Windows.
    #[serde(rename = "x86_64-windows")]
    X64Windows,
}

impl ToolHost {
    /// The name that `snek.toml` has for it.
    pub fn as_str(self) -> &'static str {
        match self {
            ToolHost::Arm64Darwin => "aarch64-darwin",
            ToolHost::Arm64Linux => "aarch64-linux",
            ToolHost::X64Linux => "x86_64-linux",
            ToolHost::X64Windows => "x86_64-windows",
        }
    }

    /// The one with this architecture and system, by Rust's names for them.
    pub fn of(arch: &str, os: &str) -> Option<Self> {
        match (arch, os) {
            ("aarch64", "macos") => Some(ToolHost::Arm64Darwin),
            ("aarch64", "linux") => Some(ToolHost::Arm64Linux),
            ("x86_64", "linux") => Some(ToolHost::X64Linux),
            ("x86_64", "windows") => Some(ToolHost::X64Windows),
            _ => None,
        }
    }
}

/// The bundle of tools for one host.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Bundle {
    /// The hash of its archive, which is also its name there.
    pub sha256: Digest,
    /// Public HTTPS base for this one, instead of the `url` of the `[tools]` that it is in.
    pub url: Option<String>,
}

/// A repository that crates are ported from.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Upstream {
    /// Where Git gets it.
    pub url: String,
    /// Its commits, each by the name of what is ported from there or compared with it.
    pub pins: BTreeMap<String, String>,
}

/// The `snek.toml` of a crate.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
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
    /// Whether its bodies only show a proof that its contracts can be kept, as those of a cipher that gives zeros. No translation
    /// of another crate may run one, so each has to have a stand-in, and it has no translation of its own.
    #[serde(default)]
    pub model_only: bool,
    /// What its bindings call the modules of other crates whose items it exports.
    #[serde(default)]
    pub aliases: Aliases,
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
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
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
    /// Node-API.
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
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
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

/// The foreign code that a program is joined to, and what its proof takes as given of that. `snek` links the image from what
/// Rattle writes, so a changed source is no matter of trust.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Foreign {
    /// The script that links it, by its path in the checkout. It gets the file to write the image to, and finds what Rattle
    /// wrote for that link in .tmp/proofs/NAME.foreign.
    #[serde(deserialize_with = "relative")]
    pub image: String,
    /// All files and folders in the checkout that the image comes from, besides that script and what Rattle wrote.
    #[serde(deserialize_with = "paths")]
    pub sources: Vec<String>,
    /// The file in the crate's folder with the axioms that the verdict may take, each with a line on why it holds.
    #[serde(deserialize_with = "relative")]
    pub axioms: String,
    /// How many bytes of stack the foreign code can count on.
    pub stack: u32,
}

/// Where a generated package has tests.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Targets {
    /// This program has no Cargo package in the workspace.
    External,
    /// The runners of this package.
    #[serde(untagged)]
    Workspace(Vec<Runner>),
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
    /// Why the interpreter cannot call the remaining exports directly.
    pub no_interp_reason: Option<String>,
    /// The function that calls each export and prints a line for each call.
    pub calls: Option<String>,
    /// The functions whose MIR is there only to read.
    #[serde(default)]
    pub shown: Vec<String>,
    /// The Rust module that takes the place of a crate that only the proof needs. The file `stand-ins.axioms` beside this has the
    /// contracts that it keeps, and why.
    #[serde(default)]
    pub stand_ins: BTreeMap<String, String>,
    /// What Rust and the foreign bindings call a public type, by its MIR path, if not by the end of that.
    #[serde(default, deserialize_with = "aliases")]
    pub types: BTreeMap<String, String>,
    /// Where Rust chooses the AVX2 and FMA copy at run time.
    #[serde(default)]
    pub avx2: Avx2,
    /// Additional entry points for leaf dispatch, by MIR path.
    #[serde(default, rename = "avx2-roots")]
    pub avx2_roots: Vec<String>,
    /// The exported types, by MIR path, that safe Rust can make in place on the heap, of zeros.
    #[serde(default)]
    pub zeroed: Vec<String>,
    /// Refuse generated boundary conversions that allocate hidden `Vec` or `String` storage.
    #[serde(default)]
    pub no_boundary_alloc: bool,
    /// Where it is tested, if not in the places that the root's file has.
    pub targets: Option<Targets>,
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
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct C {
    /// Repository-relative Cargo manifests of the static libraries implementing imports.
    #[serde(default)]
    #[serde(deserialize_with = "paths")]
    pub drivers: Vec<String>,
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
    #[serde(deserialize_with = "paths")]
    pub sources: Vec<String>,
    /// The names of the imports that only the process has which loads the library, as an extension of Python does. A library that
    /// lacks any other name is refused.
    #[serde(default)]
    pub host: BTreeSet<String>,
    /// The tables of an extension of CPython's, whose functions are among the exports. `snek c --python ABI` makes it, and finds by
    /// itself what is CPython's.
    pub python: Option<Extension>,
    /// Functions of a Node-API addon.
    pub node: Option<Addon>,
    /// The functions that Rattle's interpreter runs, for the tests to compare.
    #[serde(default)]
    pub interpreted: Vec<String>,
    /// Why the interpreter cannot call the remaining exports directly.
    pub no_interp_reason: Option<String>,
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
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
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

/// What the Rust around a crate's types uses by its bare name, so that no type there can have it.
pub const TAKEN_TYPES: [&str; 20] = [
    "Option",
    "Some",
    "None",
    "Result",
    "Ok",
    "Err",
    "TryFrom",
    "From",
    "Drop",
    "Send",
    "Sync",
    "Copy",
    "Clone",
    "PartialEq",
    "Eq",
    "Fn",
    "FnMut",
    "Self",
    "Vec",
    "String",
];

/// Names for types by their paths, each of which Rust and every foreign language can have. Without a lowercase start, none is a
/// keyword, a number's type or a module.
fn aliases<'de, D: Deserializer<'de>>(from: D) -> Result<BTreeMap<String, String>, D::Error> {
    let all = BTreeMap::<String, String>::deserialize(from)?;
    let mut names = BTreeSet::new();
    for (path, name) in &all {
        if !names.insert(name) {
            return Err(D::Error::custom(format!(
                "`[rs.types]` names two types `{name}`"
            )));
        }
        let is_path = path.contains("::") && path.split("::").all(|it| !it.is_empty());
        if !is_path {
            return Err(D::Error::custom(format!(
                "`[rs.types]` has `{path}`, which isn't the path of a type that starts at its crate"
            )));
        }
        let is_plain = name.starts_with(|it: char| it.is_ascii_uppercase())
            && name
                .chars()
                .all(|it| it.is_ascii_alphanumeric() || it == '_');
        if !is_plain {
            return Err(D::Error::custom(format!(
                "`[rs.types]` calls {path} `{name}`, which isn't an uppercase letter and then ASCII letters, digits and `_`"
            )));
        }
        if TAKEN_TYPES.contains(&name.as_str()) {
            return Err(D::Error::custom(format!(
                "`[rs.types]` calls {path} `{name}`, which the Rust around it uses for something else"
            )));
        }
    }
    Ok(all)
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

/// The bindings of a program, which have the exports of its `[rs]`. The `snek-ffi` library reads this too.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Ffi {
    /// The public Rattle functions of a driver facade, instead of a Rust translation.
    #[serde(default)]
    pub exports: Vec<String>,
    /// Reader poll and wake queue, as paths from the crate root.
    #[serde(default, deserialize_with = "poll")]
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
    /// Whether an export of this crate may panic. The proof of the glue shows of every other export that it does not.
    #[serde(default)]
    pub may_panic: bool,
    /// Exported functions that C and C++ can also start as a cancellable task.
    #[serde(default)]
    pub async_functions: Vec<String>,
}

/// A program kept only for WebAssembly GC tests.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Js {
    /// The functions that JavaScript can call, each with its name there.
    #[serde(default)]
    pub exports: BTreeMap<String, String>,
    /// The function that calls each export and prints a line for each call.
    pub calls: Option<String>,
}

impl External {
    /// The name that Git has for a file or folder in the crate's.
    pub fn place(&self) -> String {
        format!("{}:{}", self.rev, self.path)
    }
}

fn poll<'de, D: Deserializer<'de>>(from: D) -> Result<Option<[String; 2]>, D::Error> {
    let list = Vec::<String>::deserialize(from)?;
    list.try_into()
        .map(Some)
        .map_err(|it: Vec<String>| D::Error::invalid_length(it.len(), &"two paths"))
}
/// An extension module.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extension {
    /// Without its package.
    pub name: String,
    #[serde(default)]
    pub docs: String,
    /// What CPython runs as it loads the module: a function of it that gives 0, or -1 with an exception.
    pub execute: Option<String>,
    /// What drops the value of an instance, in the memory that this then frees.
    pub end: Option<String>,
    /// What gives a buffer of an instance of a class with `has_buffer`.
    pub buffer: Option<String>,
    /// Returns one successful buffer export.
    pub release: Option<String>,
    /// The functions of the module.
    #[serde(default)]
    pub functions: Vec<Method>,
    /// The classes, each made by its place here.
    #[serde(default)]
    pub classes: Vec<Class>,
    /// The functions that classes of Python's own get, each made by its place here.
    #[serde(default)]
    pub attached: Vec<Method>,
    /// The exceptions, each made by its place here.
    #[serde(default)]
    pub exceptions: Vec<Exception>,
}

/// How CPython passes the arguments of a function.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Passes {
    /// `self`, or the module, alone.
    Alone,
    /// One, and no `self`.
    One,
    /// `self`, or the module, an array of all others, and the names of the last ones.
    Fast,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Method {
    pub name: String,
    /// With the signature, as CPython reads it from the first line.
    #[serde(default)]
    pub docs: String,
    /// The MIR path of the function.
    pub path: String,
    pub passes: Passes,
    #[serde(default)]
    pub is_static: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    /// With its package.
    pub name: String,
    #[serde(default)]
    pub docs: String,
    /// Whether another is below it.
    #[serde(default)]
    pub is_base: bool,
    #[serde(default)]
    pub has_buffer: bool,
    #[serde(default)]
    pub methods: Vec<Method>,
    /// The MIR paths of `repr()`, `==`, `hash()` and `len()`.
    pub repr: Option<String>,
    pub compare: Option<String>,
    pub hash: Option<String>,
    pub len: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exception {
    /// With its package.
    pub name: String,
    #[serde(default)]
    pub docs: String,
}

/// An addon.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Addon {
    /// What takes a `Box` of the value that an external had, once JavaScript has lost it.
    pub end: Option<String>,
    /// The MIR path of each function, by its name in JavaScript.
    #[serde(default)]
    pub functions: BTreeMap<String, String>,
    /// What the work of its async functions goes through, if it has any.
    pub tasks: Option<Tasks>,
}

/// The MIR paths of what an addon calls around the work that it queues.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tasks {
    /// Makes an answer of the work, on any thread.
    pub run: String,
    /// Ends the work without making its call, on any thread.
    pub skip: String,
    /// Makes a value of JavaScript's of the answer.
    pub deliver: String,
    /// Drops an answer that JavaScript is no longer there for.
    pub lose: String,
}

impl Tasks {
    /// Each of them, as the addon has to export them all.
    pub fn paths(&self) -> [&String; 4] {
        let Self {
            run,
            skip,
            deliver,
            lose,
        } = self;
        [run, skip, deliver, lose]
    }
}

/// The release configuration from the repository root `snek.toml`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Release {
    /// The GitHub `owner/repository` used for releases, when the root declares it.
    #[serde(skip)]
    pub repository: Option<String>,
    /// Release selection and stable Cargo feature sets, by workspace package name.
    #[serde(default)]
    pub crates: BTreeMap<String, CrateRelease>,
    /// Named sets of crates sharing one `MAJOR.MINOR`, each with its own patch.
    #[serde(default)]
    pub groups: BTreeMap<String, Vec<String>>,
    /// Run after the bumper edits manifests.
    pub post_bump: Option<Vec<String>>,
    /// An external semver checker.
    pub check: Option<Vec<String>>,
    /// The highest level each crate or group may release at, and `default` for the rest, which
    /// `plan` enforces by default.
    #[serde(default)]
    pub policy: BTreeMap<String, Ceiling>,
    /// What `snek ffi pack` and `snek ffi publish` read for each library, by its name.
    #[serde(default, rename = "ffi")]
    pub ffi: BTreeMap<String, LibraryRelease>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct CrateRelease {
    /// Exclude a publishable member from automated releases when false.
    pub release: Option<bool>,
    /// Each row selects one Cargo build. Omission checks all public features together.
    #[serde(default, deserialize_with = "feature_sets")]
    pub features: Option<Vec<Vec<String>>>,
}

/// Keep row order for diagnostics, but give each set a single spelling for comparisons and caching.
fn feature_sets<'de, D: Deserializer<'de>>(de: D) -> Result<Option<Vec<Vec<String>>>, D::Error> {
    let mut sets = Vec::<Vec<String>>::deserialize(de)?;
    if sets.is_empty() {
        return Err(D::Error::custom(
            "features must contain at least one feature set",
        ));
    }
    let mut seen = BTreeSet::new();
    for set in &mut sets {
        set.sort();
        if let Some(pair) = set.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(D::Error::custom(format!("duplicate feature `{}`", pair[0])));
        }
        if !seen.insert(set.as_slice()) {
            return Err(D::Error::custom(format!("duplicate feature set {set:?}")));
        }
    }
    Ok(Some(sets))
}

/// The highest level a crate may release at, in a policy or `plan --max`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ceiling {
    Fix,
    Additive,
    Breaking,
}

impl std::fmt::Display for Ceiling {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Ceiling::Fix => "fix",
            Ceiling::Additive => "additive",
            Ceiling::Breaking => "breaking",
        })
    }
}

impl std::str::FromStr for Ceiling {
    type Err = std::io::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ceiling::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(s))
            .map_err(|_| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("{s} is not fix, additive, or breaking"),
                )
            })
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryRelease {
    /// The Maven group, or `ai.kixel` without one.
    pub maven_group: Option<String>,
    /// Where Maven uploads to, or `MAVEN_REPOSITORY_URL` without one.
    pub maven_url: Option<String>,
    /// The Git repository that gets the SwiftPM package.
    pub swift_repo: Option<String>,
    /// The Git repository that gets the Go module.
    pub go_repo: Option<String>,
}

/// Classify a manifest found while walking ancestors. Both branches parse the entire schema.
pub fn repository(text: &str) -> Result<Option<Root>, toml::de::Error> {
    // Empty files are valid crate manifests. Every nonempty root has at least
    // one field that Entry (which denies unknown fields) cannot accept.
    match toml::from_str::<Root>(text) {
        Ok(root) => {
            let keys: BTreeMap<String, serde::de::IgnoredAny> = toml::from_str(text)?;
            Ok((!keys.is_empty()).then_some(root))
        }
        Err(error) => match toml::from_str::<Entry>(text) {
            Ok(_) => Ok(None),
            Err(entry) => Err(toml::de::Error::custom(format!(
                "invalid crate manifest: {entry}\ninvalid repository manifest: {error}"
            ))),
        },
    }
}

impl Entry {
    /// The functions that `snek js` gives JavaScript: what Rust gets but for what only tests call, or else what `[js]` lists. None if
    /// the crate has neither.
    pub fn web_exports(&self, include_tests: bool) -> Option<Vec<String>> {
        let Some(rs) = &self.rs else {
            let js = self.js.as_ref().filter(|it| !it.exports.is_empty())?;
            return Some(js.exports.keys().cloned().collect());
        };
        let is_test = |path: &String| {
            rs.interpreted.contains(path) || self.js.is_none() && path.contains("::cases::")
        };
        let all = rs.exports.iter().filter(|it| include_tests || !is_test(it));
        Some(all.cloned().collect())
    }

    /// Refusals name exports of this member, even when a library selects only a subset.
    pub fn check_ffi(&self) -> Result<(), String> {
        let Some(ffi) = &self.ffi else { return Ok(()) };
        let rs = self.rs.iter().flat_map(|it| &it.exports);
        let exports: BTreeSet<_> = rs.chain(&ffi.exports).collect();
        let mut seen = BTreeSet::new();
        for path in ffi.refused.iter().chain(&ffi.refused_by_python) {
            if !seen.insert(path) {
                return Err(format!("duplicate refusal for {path}"));
            }
            if !exports.contains(path) {
                return Err(format!("it doesn't export {path}, which is to be left out"));
            }
        }
        let mut tasks = BTreeSet::new();
        for path in &ffi.async_functions {
            if !tasks.insert(path) {
                return Err(format!("async-functions: duplicate `{path}`"));
            }
            // A library of several crates may leave one out, so it couldn't tell that from a mistake.
            if !exports.contains(path) {
                return Err(format!("async-functions: no export at `{path}`"));
            }
            if ffi.refused.contains(path) {
                return Err(format!("async-functions: `{path}` is refused"));
            }
        }
        if let Some([poll, wake]) = &ffi.poll {
            let valid = |path: &str| {
                path.split("::").all(|name| {
                    !name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                })
            };
            if !valid(poll) || !valid(wake) || poll == wake {
                return Err("poll requires two distinct paths".into());
            }
        }
        for (path, ty) in &ffi.parts {
            if !path.contains("::")
                || path.split("::").any(str::is_empty)
                || !matches!(
                    ty.as_str(),
                    "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64" | "f32" | "f64"
                )
            {
                return Err(format!("invalid parts declaration {path} = {ty}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod test;
