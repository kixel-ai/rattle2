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
//! `mirtext program` writes one that only has the `program` and its version.
//!
//! No field has a default. A function whose body has a construct that [`crate::syntax`] lacks is refused only if a translation
//! reaches it, and anything else that isn't as this says fails here.

mod decode;
#[cfg(test)]
mod test;
mod text;
pub(crate) mod wire;

use crate::interface::Interface;
use crate::syntax::Program;
use serde::Deserialize;
use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, String>;

/// The only version that this reads. `SCHEMA_VERSION` in `rattle/mirtext/src/main.rt` is the one that is written.
pub const SCHEMA_VERSION: u32 = 1;

/// The MIR of a proven crate, and its public items.
#[derive(Debug)]
pub struct Package {
    pub program: Program,
    pub interface: Interface,
}

impl Package {
    /// Reads what `mirtext package` wrote.
    pub fn read(json: &[u8]) -> Result<Package> {
        let whole: Whole = parse(json)?;
        let interface = Interface {
            targets: whole.targets,
            ..whole.interface
        };
        Ok(Package {
            program: decode::program(&whole.program)?,
            interface,
        })
    }
}

/// Reads the MIR of a package, or of what `mirtext program` wrote.
pub fn program(json: &[u8]) -> Result<Program> {
    decode::program(&items(json)?)
}

/// The text of the MIR in either, as [`crate::parse`] and `rattle/mir2wasm` read it. With `functions`, it is only that of
/// these, and of the types that they name.
pub fn text(json: &[u8], functions: &[String]) -> Result<String> {
    let items = items(json)?;
    if functions.is_empty() {
        Ok(text::all(&items))
    } else {
        text::some(&items, functions)
    }
}

/// The items of either.
pub(crate) fn items(json: &[u8]) -> Result<Vec<wire::Item<'_>>> {
    Ok(parse::<Bare>(json)?.program)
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
}

/// This leaves the other parts of a package unread.
#[derive(Deserialize)]
struct Bare<'a> {
    #[serde(borrow)]
    program: Vec<wire::Item<'a>>,
}

#[derive(Deserialize)]
struct Version {
    schema_version: u32,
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
