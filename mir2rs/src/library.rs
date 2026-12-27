//! What a library is made of: a proven crate with its `snek.toml`, or several, which a `library.toml` lists.

use crate::api::Api;
use crate::config::{self, Config};
use crate::emit::{self, Goal, Output, Request};
use crate::interface::Interface;
use crate::modules::{Module, crate_of, twice};
use crate::syntax::Program;
use crate::types::Types;
use rattle_ir::pkg::Package;
use rattle_ir::proof::{self, HASH, read};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

/// The manifest of a library of several crates, in a folder of its own.
pub const MANIFEST: &str = "library.toml";

/// What the crate that a library is has of its own, beside its modules.
const TAKEN: [&str; 4] = ["api", "mir", "rt", "simd"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    /// What the library is called, in Rust too.
    name: String,
    crates: Vec<Listed>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Listed {
    /// The proven crate. One without a proof of its own has to be a part of another's.
    #[serde(rename = "crate")]
    of: String,
    /// What its module is called, if not as the crate.
    module: Option<String>,
    /// The `[rs] exports` that it has here, where `a::b::*` is all of those below `a::b` but the `interpreted` ones, which are for
    /// tests. Without this it has all but those.
    exports: Option<Vec<String>>,
}

/// One crate of Rust, made of one proven crate or of several.
#[derive(Debug)]
pub struct Library {
    pub name: String,
    /// All items of its crates. One that two have is there once.
    pub program: Program,
    pub interface: Interface,
    /// The crates, as MIR names them, whose proofs these are.
    pub crates: Vec<String>,
    /// The resolved folders of the crates listed by a `library.toml`, and of unlisted dependencies
    /// whose names resolve uniquely.
    pub crate_folders: BTreeMap<String, PathBuf>,
    pub modules: Vec<Module>,
    /// The Rust module that takes the place of a Rattle crate.
    pub stand_ins: BTreeMap<String, String>,
    pub avx2: bool,
}

impl Library {
    /// The library of this folder, which has a `library.toml` or is a proven crate's. [`proof::package`] has its package.
    pub fn read(folder: &Path) -> Result<Library> {
        let read = || match folder.join(MANIFEST).exists() {
            true => Library::of_several(folder, &proof::package),
            false => Library::of_crate(folder, proof::package(folder)?, None),
        };
        read().map_err(|error| format!("{}: {error}", folder.display()))
    }

    /// The crate in this folder alone, if this is its package. Safe Rust can call these exports, or those of its `snek.toml`.
    pub fn of_crate(
        folder: &Path,
        package: Package,
        exports: Option<&[String]>,
    ) -> Result<Library> {
        let own = config::of(folder)?.ok_or("its snek.toml has no [rs]")?;
        let exports = exports.unwrap_or(&own.exports);
        let first = exports.first().ok_or("the config has no exports")?;
        let (name, _) = first
            .split_once("::")
            .ok_or("an export has to be a path that starts at its crate")?;
        let Package { program, interface } = package;
        if name != interface.name {
            return Err(format!(
                "its first export has to be of the crate {}",
                interface.name
            ));
        }
        if let Some(path) = interface.imports.keys().next() {
            return Err(format!(
                "no translation for {path}, which its crate only declares in an `unsafe extern \"Rattle\"`: `snek c` puts a function of C's in its place"
            ));
        }
        Ok(Library {
            name: name.to_string(),
            program,
            interface,
            crates: vec![name.to_string()],
            crate_folders: [(name.to_string(), folder.to_path_buf())]
                .into_iter()
                .collect(),
            modules: vec![Module {
                name: None,
                of: name.to_string(),
                exports: exports.to_vec(),
            }],
            stand_ins: own.stand_ins,
            avx2: own.avx2,
        })
    }

    /// The library whose `library.toml` is in this folder, where `package` gives that of a crate's folder.
    pub fn of_several(
        folder: &Path,
        package: &dyn Fn(&Path) -> Result<Package>,
    ) -> Result<Library> {
        let manifest: Manifest = toml::from_str(&read(&folder.join(MANIFEST))?)
            .map_err(|error| format!("{MANIFEST}: {error}"))?;
        let here = folder.canonicalize().map_err(|error| error.to_string())?;
        let rattle = config::rattle(&here)?;
        let mut library: Option<Library> = None;
        let mut configs = Vec::new();
        let mut crate_folders = BTreeMap::new();
        for it in &manifest.crates {
            let folder = config::named(&rattle, &it.of)?;
            crate_folders.insert(it.of.clone(), folder.clone());
            let own = config::of(&folder)?;
            if folder.join(HASH).exists() {
                let failed = |error| format!("{}: {error}", it.of);
                let one = Library::of_crate(&folder, package(&folder)?, None).map_err(failed)?;
                library = Some(match library {
                    None => one,
                    Some(all) => all.join(one).map_err(failed)?,
                });
            }
            configs.push(own);
        }
        let mut library = library.ok_or("none of its crates has a proof")?;
        let paths = library
            .interface
            .functions
            .keys()
            .chain(library.interface.types.keys());
        for path in paths {
            let name = crate_of(path).to_string();
            if !crate_folders.contains_key(&name)
                && let Ok(folder) = config::named(&rattle, &name)
            {
                crate_folders.insert(name, folder);
            }
        }
        library.crate_folders = crate_folders;
        library.modules = modules(&manifest.name, &manifest.crates, &configs)?;
        for it in &library.modules {
            let start = format!("{}::", it.of);
            let interface = &library.interface;
            let mut paths = interface.functions.keys().chain(interface.types.keys());
            if !paths.any(|it| it.starts_with(&start)) {
                let of = &it.of;
                return Err(format!("none of its proofs has a public item of {of}"));
            }
        }
        library.name = manifest.name;
        is_name(&library.name)?;
        Ok(library)
    }

    /// Both in one program.
    fn join(mut self, more: Library) -> Result<Library> {
        for it in [&self, &more] {
            if let Some(name) = it.stand_ins.keys().next() {
                return Err(format!(
                    "no library of several crates for one with a stand-in, as of {name}"
                ));
            }
            if !Types::new(&it.program).has_own_heap() {
                return Err(
                    "no library of several crates for one with a `#[global_allocator]`".into(),
                );
            }
        }
        self.program.join(more.program)?;
        self.interface.join(more.interface)?;
        self.crates.extend(more.crates);
        self.crate_folders.extend(more.crate_folders);
        self.avx2 |= more.avx2;
        Ok(self)
    }

    fn request(&self, goal: Goal, avx2: bool) -> Request<'_> {
        Request {
            interface: &self.interface,
            stand_ins: &self.stand_ins,
            modules: &self.modules,
            entries: &[],
            goal,
            avx2,
        }
    }

    pub(crate) fn emit(&self, goal: Goal) -> Result<Output> {
        let request = self.request(goal, self.avx2);
        emit::emit(&mut Types::new(&self.program), &request)
    }

    /// What safe Rust can call of it.
    pub fn api(&self) -> Result<Api> {
        let request = self.request(Goal::Speed, false);
        let output = emit::emit(&mut Types::new(&self.program), &request)?;
        Ok(output.api)
    }

    /// The names and the text of the files of its Rust.
    pub fn files(&self, goal: Goal) -> Result<Vec<(&'static str, String)>> {
        config::files(self, goal).map(Vec::from)
    }
}

/// What each module exports. A function is in the module of its own crate, whichever crate's exports it is one of.
fn modules(library: &str, listed: &[Listed], configs: &[Option<Config>]) -> Result<Vec<Module>> {
    let mut modules: Vec<Module> = Vec::new();
    for it in listed {
        let name = it.module.as_ref().unwrap_or(&it.of).clone();
        is_name(&name)?;
        if TAKEN.contains(&name.as_str()) || name == library {
            return Err(format!(
                "no module can be called `{name}`, as the library has that name for something else"
            ));
        }
        for other in &modules {
            if other.name.as_ref() == Some(&name) {
                return Err(format!("two modules are called `{name}`"));
            }
            if other.of == it.of {
                return Err(format!("it lists {} twice", it.of));
            }
        }
        modules.push(Module {
            name: Some(name),
            of: it.of.clone(),
            exports: Vec::new(),
        });
    }
    // Each crate's own tests cover its exports, and nothing else.
    let mut tested: BTreeMap<&String, bool> = BTreeMap::new();
    for config in configs.iter().flatten() {
        let all = config.exports.iter();
        tested.extend(all.map(|it| (it, config.interpreted.contains(it))));
    }
    // The functions of crates that aren't listed, with the module that has each.
    let mut others: BTreeMap<String, usize> = BTreeMap::new();
    for (at, (it, config)) in listed.iter().zip(configs).enumerate() {
        for path in chosen(it, config.as_ref(), &tested)? {
            match modules.iter().position(|it| it.of == crate_of(&path)) {
                Some(home) => {
                    let exports = &mut modules[home].exports;
                    if !exports.contains(&path) {
                        exports.push(path);
                    }
                }
                None => {
                    if let Some(other) = others.insert(path.clone(), at).filter(|it| *it != at) {
                        let names = [other, at].map(|it| modules[it].name.as_deref());
                        return Err(twice(&path, names.map(Option::unwrap_or_default)));
                    }
                    modules[at].exports.push(path);
                }
            }
        }
    }
    Ok(modules)
}

/// The exports that the manifest gives a crate.
fn chosen(
    it: &Listed,
    config: Option<&Config>,
    tested: &BTreeMap<&String, bool>,
) -> Result<Vec<String>> {
    let Some(exports) = &it.exports else {
        let all = config.into_iter().flat_map(|config| {
            let is_test = |path: &&String| !config.interpreted.contains(path);
            config.exports.iter().filter(is_test)
        });
        return Ok(all.cloned().collect());
    };
    let mut found = Vec::new();
    for path in exports {
        let start = path.strip_suffix('*').filter(|it| it.ends_with("::"));
        let before = found.len();
        match start {
            Some(start) => {
                let all = tested.iter().filter(|it| it.0.starts_with(start) && !it.1);
                found.extend(all.map(|it| (*it.0).clone()));
            }
            None => found.extend(tested.contains_key(path).then(|| path.clone())),
        }
        if found.len() == before {
            return Err(format!(
                "{path} isn't in the `[rs] exports` of a crate that it lists, whose tests would cover it"
            ));
        }
    }
    Ok(found)
}

/// Checks a name that every language can have.
fn is_name(name: &str) -> Result<()> {
    let is_plain = name.starts_with(|it: char| it.is_ascii_lowercase())
        && name
            .chars()
            .all(|it| it.is_ascii_lowercase() || it.is_ascii_digit() || it == '_');
    match is_plain {
        true => Ok(()),
        false => Err(format!(
            "`{name}` isn't a name of lowercase letters, digits and `_`"
        )),
    }
}
