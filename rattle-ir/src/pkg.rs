//! Reads the package that `mirtext` writes of a proven crate: its MIR, and what its public items ask of a caller.
//!
//! It is one line-broken JSON object, whose keys are in order at each level, so one proof has one text and one hash:
//!
//! - `schema_version` is [`SCHEMA_VERSION`]. This refuses any other.
//! - `program` has the items of the MIR, each a function, type, impl, static or thread-local. Their order is that in which
//!   `mirtext` reached them. Words such as `add.strict` are what Rattle's semantics calls something, and the bits of a
//!   constant are a string, as they can be more than 64.
//! - `interface` is the [`Interface`], without its targets. Each [type](crate::interface::Type) there is the compiler's own,
//!   with no alias in it.
//! - `targets` has what the `targets` attribute of each crate names.
//!
//! - `metadata` may be left out, and is the one place whose keys this doesn't know and ignores. It is only for diagnostics, such as
//!   where an item is in the source. Nothing that a proof or a safe caller relies on may be there, since an older reader misses it:
//!   any change to `program`, `interface` or `targets` needs another [`SCHEMA_VERSION`].
//!
//! `mirtext program` writes one that only has the `program` and its version.
//!
//! [`hosted`] reads another file, of a whole program that calls Rust. Neither reader takes the other's.
//!
//! No other field has a default. A function whose body has a construct that [`crate::syntax`] lacks is refused only if a translation
//! reaches it, and anything else that isn't as this says fails here.

mod decode;
mod hosted;
mod text;
mod width;
pub(crate) mod wire;

use crate::interface::Interface;
use crate::syntax::Program;
use serde::Deserialize;
use serde::de::IgnoredAny;
use std::collections::BTreeMap;

pub use hosted::{HOSTED_VERSION, hosted};

type Result<T> = std::result::Result<T, String>;

/// The only version that this reads. `SCHEMA_VERSION` in `rattle/mirtext/src/main.rt` is the one that is written.
pub const SCHEMA_VERSION: u32 = 3;

/// The MIR of a proven crate, and its public items.
#[derive(Clone, Debug)]
pub struct Package {
    pub program: Program,
    pub interface: Interface,
}

/// A package whose bytes matched the repository's committed `rpkg.sha256`.
/// The fields stay private so callers cannot claim provenance for synthetic
/// MIR by constructing this value directly.
#[derive(Clone, Debug)]
pub struct VerifiedPackage {
    package: Package,
    digest: String,
    folder: std::path::PathBuf,
}

impl VerifiedPackage {
    pub(crate) fn new(package: Package, digest: String, folder: std::path::PathBuf) -> Self {
        Self {
            package,
            digest,
            folder,
        }
    }

    pub fn package(&self) -> &Package {
        &self.package
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }

    pub fn folder(&self) -> &std::path::Path {
        &self.folder
    }

    pub fn into_package(self) -> Package {
        self.package
    }
}

impl std::ops::Deref for VerifiedPackage {
    type Target = Package;

    fn deref(&self) -> &Package {
        &self.package
    }
}

/// Explicit escape hatch for synthetic unit-test programs. Production loaders
/// should use [`crate::proof::load`], which returns [`VerifiedPackage`].
#[derive(Clone, Debug)]
pub struct UnverifiedPackage(Package);

impl UnverifiedPackage {
    pub fn for_testing(package: Package) -> Self {
        Self(package)
    }

    pub fn into_package(self) -> Package {
        self.0
    }
}

impl Package {
    /// Reads what `mirtext package` wrote.
    pub fn read(json: &[u8]) -> Result<Package> {
        let whole: Whole = parse(json)?;
        let mut interface = Interface {
            targets: whole.targets,
            ..whole.interface
        };
        for (path, it) in &interface.types {
            if it.variances.len() != it.lifetimes.len() {
                return Err(format!(
                    "this package is damaged: {path} has {} variances for {} lifetimes",
                    it.variances.len(),
                    it.lifetimes.len()
                ));
            }
        }
        let program = decode::program(&whole.program)?;
        width::record(&program, &mut interface.needs_64bit);
        Ok(Package { program, interface })
    }
}

/// Reads only what `mirtext program` wrote. Full packages require [`Package::read`].
pub fn program(json: &[u8]) -> Result<Program> {
    decode::program(&parse::<Bare>(json)?.program)
}

/// The text of the MIR in either, as [`crate::parse`] reads it. With `functions`, it is only that of
/// these, and of the types that they name.
pub fn text(json: &[u8], functions: &[String]) -> Result<String> {
    let header: Version = parse(json)?;
    let items = if header.interface.is_some() {
        parse::<Whole>(json)?.program
    } else {
        parse::<Bare>(json)?.program
    };
    if functions.is_empty() {
        Ok(text::all(&items))
    } else {
        text::some(&items, functions)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Whole<'a> {
    #[serde(rename = "schema_version")]
    _version: u32,
    #[serde(borrow)]
    program: Vec<wire::Item<'a>>,
    interface: Interface,
    targets: BTreeMap<String, Vec<String>>,
    #[serde(default, rename = "metadata")]
    _metadata: Metadata,
}

/// What only helps a reader of diagnostics, by names that this needn't know. No safety may rest on it.
type Metadata = BTreeMap<String, IgnoredAny>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bare<'a> {
    #[serde(rename = "schema_version")]
    _version: u32,
    #[serde(borrow)]
    program: Vec<wire::Item<'a>>,
}

#[derive(Deserialize)]
struct Version {
    schema_version: u32,
    interface: Option<IgnoredAny>,
}

fn parse<'a, T: Deserialize<'a>>(json: &'a [u8]) -> Result<T> {
    let damaged = |it: serde_json::Error| format!("this isn't a package of `mirtext`: {it}");
    // The version comes first, as nothing else says what the rest means.
    let version: Version = deserialize(json).map_err(damaged)?;
    if version.schema_version != SCHEMA_VERSION {
        return Err(format!(
            "this package has the schema version {}, and this only reads {SCHEMA_VERSION}",
            version.schema_version
        ));
    }
    deserialize(json).map_err(damaged)
}

fn deserialize<'a, T: Deserialize<'a>>(json: &'a [u8]) -> serde_json::Result<T> {
    let mut from = serde_json::Deserializer::from_slice(json);
    // Statements are nested as deeply as their source.
    from.disable_recursion_limit();
    let value = T::deserialize(&mut from)?;
    from.end()?;
    Ok(value)
}
