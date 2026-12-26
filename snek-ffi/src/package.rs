//! What `snek ffi` writes for a library.

use crate::abi::Abi;
use crate::collect::{Sources, collect};
use crate::ir::Api;
use crate::lock::Lock;
use crate::rattle::names::Names;
use crate::{header, rattle};
use mir2rs::Goal;
use serde::Deserialize;
use std::path::Path;

type Result<T> = std::result::Result<T, String>;

/// A library, and all that it exports.
pub struct Library {
    pub name: String,
    pub api: Api,
    pub sources: Sources,
    /// Whether some export may panic. The proof of the glue shows of any other library that none does.
    pub may_panic: bool,
}

/// What calls a library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caller {
    /// C, C++ and Go, through the C functions that Rattle proves.
    C,
    /// Python, whose extension calls the Rust of the crate.
    Rust,
}

/// What a crate's `snek.toml` says of its bindings. `snek` has the rest of it, and refuses a key that it doesn't know.
#[derive(Default, Deserialize)]
struct Manifest {
    #[serde(default)]
    ffi: Ffi,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Ffi {
    #[serde(default)]
    refused: Vec<String>,
    #[serde(default)]
    refused_by_c: Vec<String>,
    #[serde(default)]
    may_panic: bool,
}

/// The API of the library in this folder: a proven crate of `rattle/`, or several that a `library.toml` lists. A crate of examples has
/// exports that no such caller gets, which its `snek.toml` lists.
pub fn read(folder: &Path, caller: Caller) -> Result<Library> {
    read_with(folder, caller, None)
}

/// What the `snek.toml` of a crate says of its bindings, if it is one and not a library.
fn manifest(folder: &Path) -> Result<Ffi> {
    let path = folder.join("snek.toml");
    if !path.exists() {
        return Ok(Ffi::default());
    }
    let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    let text = std::fs::read_to_string(&path).map_err(|error| failed(&error))?;
    let manifest: Manifest = toml::from_str(&text).map_err(|error| failed(&error))?;
    Ok(manifest.ffi)
}

/// The exports that this crate's `snek.toml` says the caller doesn't get.
pub fn refused(folder: &Path, caller: Caller) -> Result<Vec<String>> {
    let mut all = manifest(folder)?;
    if caller == Caller::C {
        all.refused.extend(all.refused_by_c);
    }
    Ok(all.refused)
}

/// As [`read`], but with this one of what the caller doesn't get, for a test of why.
pub fn read_with(folder: &Path, caller: Caller, put_back: Option<&str>) -> Result<Library> {
    let left_out = refused(folder, caller)?;
    let left_out = left_out.iter().filter(|it| Some(it.as_str()) != put_back);
    let mut source = mir2rs::Library::read(folder)?;
    let own = || {
        for path in left_out {
            let mut modules = source.modules.iter_mut();
            let found = modules.find_map(|it| {
                let at = it.exports.iter().position(|own| own == path)?;
                Some(it.exports.remove(at))
            });
            found.ok_or(format!("it doesn't export {path}, which is to be left out"))?;
        }
        let (mut api, sources) = collect(&source)?;
        if caller == Caller::C {
            api.of_rattle();
        }
        Ok(Library {
            name: source.name.clone(),
            api,
            sources,
            may_panic: manifest(folder)?.may_panic,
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

/// The C header of a library, and the types that every library's header shares.
pub fn files(library: &Library) -> Result<Files> {
    let abi = Abi::new(&library.api, &library.name)?;
    let made = header::header(&abi);
    Ok(vec![
        (format!("include/{}.h", abi.prefix), made.text),
        ("include/snek/std.h".into(), header::STD.into()),
    ])
}

/// The crate of Rattle with the C functions that the header of [`files`] declares, for a folder [`crate_of`](crate::rattle::crate_of) it.
pub fn crossing(library: &Library, names: &Names) -> Result<Files> {
    let abi = Abi::new(&library.api, &library.name)?;
    rattle::files(
        &abi,
        &library.sources,
        names,
        header::header(&abi).contract,
        library.may_panic,
    )
}

/// The Cargo package with the Rust that `mir2rs` makes of a crate, for one that no folder of `generated/` has. Python's extension
/// depends on it.
pub fn plain(folder: &Path, goal: Goal) -> Result<Files> {
    let source = mir2rs::Library::read(folder)?;
    if let Some((name, module)) = source.stand_ins.first_key_value() {
        return Err(format!(
            "no package of {} is written here, as the Rust module {module} stands in for its crate {name}: a package in generated/ has to depend on that",
            source.name
        ));
    }
    let manifest = format!(
        r#"# Written by `snek ffi`. Do not edit.
[package]
name = "{}"
version = "0.0.0"
edition = "2024"
publish = false

[features]
# Only for tests of what mir2rs writes.
sets = []

[lints.rust]
unexpected_cfgs = {{ level = "warn", check-cfg = ["cfg(mir2rs_scalar)"] }}
"#,
        source.name
    );
    let mut all = vec![("Cargo.toml".to_string(), manifest)];
    for (file, text) in source.files(goal)? {
        if file != mir2rs::MAP {
            all.push((format!("src/{file}"), text));
        }
    }
    Ok(all)
}
