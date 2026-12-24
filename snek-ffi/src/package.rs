//! What `snek ffi` writes for one proven crate.

use crate::abi::Abi;
use crate::collect::{Source, collect};
use crate::ir::Api;
use crate::lock::Lock;
use crate::{glue, header};
use rattle_ir::proof;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

type Result<T> = std::result::Result<T, String>;

/// A crate's `snek.toml`. `snek` has the rest of it, and refuses a key that it doesn't know.
#[derive(Deserialize)]
struct Manifest {
    rs: Option<Config>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Config {
    /// The functions that safe Rust can call.
    exports: Vec<String>,
    /// The Rust module that takes the place of a Rattle crate.
    #[serde(default)]
    stand_ins: BTreeMap<String, String>,
}

/// A library, and all that it exports.
pub struct Library {
    pub name: String,
    pub api: Api,
}

/// The API of the proven crate in this folder of `rattle/`, whose MIR [`proof::mir`] has.
pub fn read(folder: &Path) -> Result<Library> {
    read_without(folder, &[])
}

/// As [`read`], without these of its exports, as a crate of examples has some that no language gets.
pub fn read_without(folder: &Path, left_out: &[&str]) -> Result<Library> {
    let own = || {
        let config = folder.join("snek.toml");
        let manifest: Manifest = toml::from_str(&proof::read(&config)?)
            .map_err(|error| format!("{}: {error}", config.display()))?;
        let mut own = manifest.rs.ok_or("its snek.toml has no [rs]")?;
        if let Some(it) = left_out
            .iter()
            .find(|it| !own.exports.iter().any(|own| own == *it))
        {
            return Err(format!("it doesn't export {it}, which is to be left out"));
        }
        own.exports.retain(|it| !left_out.contains(&it.as_str()));
        let first = own.exports.first().ok_or("its snek.toml has no exports")?;
        let (name, _) = (first.split_once("::"))
            .ok_or("an export has to be a path that starts at its crate")?;
        let interface = proof::interface(folder)?;
        let mir = proof::mir(folder)?;
        let api = collect(&Source {
            name,
            interface: &interface,
            mir: &mir,
            exports: &own.exports,
            stand_ins: &own.stand_ins,
        })?;
        Ok(Library {
            name: name.to_string(),
            api,
        })
    };
    own().map_err(|error: String| format!("{}: {error}", folder.display()))
}

impl Library {
    /// What its `api.json` has to be.
    pub fn lock(&self) -> Lock {
        Lock::new(&self.api, &self.name)
    }

    /// What its C header declares, for a review to read.
    pub fn outline(&self) -> Result<String> {
        Ok(header::outline(&Abi::new(&self.api, &self.name)?))
    }
}

/// Paths below the output folder, and the text of each.
pub type Files = Vec<(String, String)>;

/// The C header of a library, the types that every library's header shares, and the glue to build into it.
pub fn files(library: &Library) -> Result<Files> {
    let abi = Abi::new(&library.api, &library.name)?;
    let made = header::header(&abi);
    Ok(vec![
        (format!("include/{}.h", abi.prefix), made.text),
        (
            "include/snek/std.h".into(),
            include_str!("../../snek-std/include/snek/std.h").into(),
        ),
        ("glue.rs".into(), glue::glue(&abi, made.contract)),
    ])
}
