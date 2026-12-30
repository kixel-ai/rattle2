//! What `snek ffi` writes for a library.

use crate::abi::Abi;
use crate::collect::{Sources, collect};
use crate::ir::{Api, Form};
use crate::lock::Lock;
use crate::rattle::names::Names;
use crate::{header, rattle};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Caller {
    /// C, C++ and Go, through the C functions that Rattle proves.
    C,
    /// Python, whose extension calls the crate with no C function between.
    Python,
    /// Node, Bun and Deno, whose addon does too.
    JavaScript,
    /// Kotlin and Java through the JVM native interface.
    Kotlin,
}

use snek_manifest::{Entry, Ffi};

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
    let manifest: Entry = toml::from_str(&text).map_err(|error| failed(&error))?;
    manifest.check_ffi().map_err(|error| failed(&error))?;
    Ok(manifest.ffi.unwrap_or_default())
}

/// The exports that this crate's `snek.toml` says the caller doesn't get.
pub fn refused(folder: &Path, caller: Caller) -> Result<Vec<String>> {
    if folder.join(rattle_lower::library::MANIFEST).is_file() {
        return refused_for_library(&rattle_lower::library::Library::read(folder)?, caller);
    }
    let mut all = manifest(folder)?;
    if caller == Caller::Python {
        all.refused.extend(all.refused_by_python);
    }
    Ok(all.refused)
}

fn refused_for_library(
    source: &rattle_lower::library::Library,
    caller: Caller,
) -> Result<Vec<String>> {
    let listed: BTreeSet<&str> = source
        .modules()
        .iter()
        .map(|module| module.of.as_str())
        .collect();
    let mut all = Vec::new();
    for (name, folder) in source.crate_folders() {
        if listed.contains(name.as_str()) {
            all.extend(refused(folder, caller)?);
        }
    }
    all.retain(|path| {
        source
            .modules()
            .iter()
            .any(|module| module.exports.contains(path))
    });
    all.sort();
    all.dedup();
    Ok(all)
}

/// As [`read`], but with this one of what the caller doesn't get, for a test of why.
pub fn read_with(folder: &Path, caller: Caller, put_back: Option<&str>) -> Result<Library> {
    from_source(
        folder,
        rattle_lower::library::Library::read(folder)?,
        caller,
        put_back,
    )
}

pub fn from_source(
    folder: &Path,
    mut source: rattle_lower::library::Library,
    caller: Caller,
    put_back: Option<&str>,
) -> Result<Library> {
    let left_out = if folder.join(rattle_lower::library::MANIFEST).exists() {
        refused_for_library(&source, caller)?
    } else {
        refused(folder, caller)?
    };
    let left_out = left_out.iter().filter(|it| Some(it.as_str()) != put_back);
    let own = || {
        for path in left_out {
            source.omit(path)?;
        }
        // The bindings call native Rattle. Its heap can run code that Rust's constant HasKept hook skips.
        let unit = source.lower(&[])?.finalize()?;
        let (mut api, mut sources) = collect(source.name(), &unit, caller)?;
        api.crates = source.crates().to_vec();
        let (parts, poll, may_panic) = if folder.join(rattle_lower::library::MANIFEST).exists() {
            let (parts, may_panic) = library_ffi(&source, &api, &sources)?;
            (parts, manifest(folder)?.poll, may_panic)
        } else {
            let all = manifest(folder)?;
            for path in all.parts.keys() {
                if !sources.types.values().any(|it| it == path) {
                    return Err(format!("`parts` has {path}, which no export has"));
                }
            }
            (all.parts, all.poll, all.may_panic)
        };
        sources.parts = parts;
        sources.poll = poll;
        api.of_rattle(matches!(caller, Caller::C | Caller::JavaScript));
        // Kotlin data classes provide their own hashCode. Never request a synthetic Rust hash from JNI.
        if caller == Caller::Kotlin {
            let methods = api
                .records
                .iter_mut()
                .filter(|it| it.opaque.is_none())
                .map(|it| &mut it.methods)
                .chain(api.enums.iter_mut().map(|it| &mut it.methods))
                .chain(api.objects.iter_mut().map(|it| &mut it.methods));
            for all in methods {
                all.retain(|it| it.access != crate::ir::Access::Hash);
            }
        }
        Ok(Library {
            name: source.name().to_owned(),
            api,
            sources,
            may_panic,
        })
    };
    own().map_err(|error: String| format!("{}: {error}", folder.display()))
}

/// The `[ffi]` declarations of a multi-crate library, with the listed crates' declarations taking
/// their metadata from the folders that the library resolved for the manifest.
fn library_ffi(
    source: &rattle_lower::library::Library,
    api: &Api,
    sources: &Sources,
) -> Result<(BTreeMap<String, String>, bool)> {
    let mut all = BTreeMap::new();
    let mut owners: BTreeMap<String, (String, PathBuf)> = BTreeMap::new();
    let mut may_panic = false;
    let listed: BTreeSet<&str> = source.modules().iter().map(|it| it.of.as_str()).collect();
    for (crate_name, crate_folder) in source.crate_folders() {
        if !listed.contains(crate_name.as_str()) {
            continue;
        }
        let path = crate_folder.join("snek.toml");
        let ffi = manifest(crate_folder)?;
        may_panic |= ffi.may_panic;
        merge_parts(&mut all, &mut owners, crate_name, &path, ffi.parts)?;
    }

    // A borrowed object represented by a hidden or container form needs its owning crate's
    // private-field metadata. Such a crate may be a transitive dependency and therefore absent
    // from `library.toml`.
    let mut unlisted = BTreeSet::new();
    for object in &api.objects {
        if object.lifetimes == 0 || matches!(&object.form, Form::Struct(_) | Form::Enum(_)) {
            continue;
        }
        let Some(path) = sources.types.get(&object.path) else {
            continue;
        };
        let crate_name = path.split("::").next().unwrap_or_default();
        if !listed.contains(crate_name) {
            unlisted.insert((crate_name.to_string(), path.clone()));
        }
    }
    for (crate_name, type_path) in unlisted {
        let Some(crate_folder) = source.crate_folders().get(&crate_name) else {
            return Err(format!(
                "borrowed private-field type `{type_path}` belongs to unlisted crate `{crate_name}`; its `{crate_name}/snek.toml` metadata source is not unambiguous"
            ));
        };
        let metadata = crate_folder.join("snek.toml");
        let ffi = manifest(crate_folder)?;
        merge_parts(&mut all, &mut owners, &crate_name, &metadata, ffi.parts)?;
        if !all.contains_key(&type_path) {
            return Err(format!(
                "borrowed private-field type `{type_path}` belongs to unlisted crate `{crate_name}`, but its `{}` has no matching `ffi.parts` declaration",
                metadata.display()
            ));
        }
    }

    // A library may intentionally export only part of a crate. Keep declarations for exported
    // types and ignore declarations for omitted types. Single-crate mode remains strict above.
    all.retain(|path, _| sources.types.values().any(|it| it == path));
    Ok((all, may_panic))
}

fn merge_parts(
    all: &mut BTreeMap<String, String>,
    owners: &mut BTreeMap<String, (String, PathBuf)>,
    crate_name: &str,
    metadata: &Path,
    parts: BTreeMap<String, String>,
) -> Result<()> {
    for (path, value) in parts {
        if let Some(previous) = all.get(&path)
            && previous != &value
        {
            let Some((other_crate, other_metadata)) = owners.get(&path) else {
                return Err(format!(
                    "conflicting `parts` declarations for `{path}` have no recorded owner"
                ));
            };
            return Err(format!(
                "conflicting `parts` declarations for `{path}`: crate `{other_crate}` ({}) declares `{previous}`, but crate `{crate_name}` ({}) declares `{value}`",
                other_metadata.display(),
                metadata.display()
            ));
        }
        all.insert(path.clone(), value);
        owners
            .entry(path)
            .or_insert_with(|| (crate_name.to_string(), metadata.to_path_buf()));
    }
    Ok(())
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
