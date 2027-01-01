//! What a library is made of: a proven crate with its `snek.toml`, or several, which a `library.toml` lists.

use crate::binding::{Binding, CheckedBinding};
use crate::export::{self, ExportSchema};
use crate::mono::{self, ExternPolicy, LoweredUnit, RuntimeHook};
use crate::safe::Boundary;
use rattle_ir::interface::Interface;
use rattle_ir::pkg::{Package, UnverifiedPackage, VerifiedPackage};
use rattle_ir::proof::{self, HASH, read};
use rattle_ir::syntax::Program;
use rattle_ir::types::Types;
use serde::Deserialize;
use snek_manifest::Aliases;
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
    name: String,
    /// All items of its crates. One that two have is there once.
    program: Program,
    interface: Interface,
    /// The crates, as MIR names them, whose proofs these are.
    crates: Vec<String>,
    /// The resolved folders of the crates listed by a `library.toml`, and of unlisted dependencies
    /// whose names resolve uniquely.
    crate_folders: BTreeMap<String, PathBuf>,
    modules: LibraryModules,
    /// The Rust module that takes the place of a Rattle crate.
    stand_ins: BTreeMap<String, String>,
    /// The crates whose bodies are only for proofs.
    model_only: Vec<String>,
    /// The `[rs.types]` of its crates: what a type at a path is called, if not by the end of that.
    types: BTreeMap<String, String>,
    /// Whether it is one crate with all of its exports, which then have to reach each of `types`.
    is_whole: bool,
    /// What bindings call the modules of its crates.
    aliases: Aliases,
    /// The audited C functions behind its driver facades, if it has any. Only the glue of a language can link those.
    drivers: Option<CheckedBinding>,
}

/// A lone crate exports at the root. Every module of a multi-crate library has a name.
#[derive(Debug)]
pub enum LibraryModules {
    Root(Module),
    Named(Vec<NamedModule>),
}

#[derive(Debug)]
pub struct NamedModule {
    pub name: String,
    pub module: Module,
}

impl LibraryModules {
    pub fn iter(&self) -> impl Iterator<Item = &Module> {
        let (root, named): (_, &[NamedModule]) = match self {
            Self::Root(root) => (Some(root), &[]),
            Self::Named(named) => (None, named),
        };
        root.into_iter().chain(named.iter().map(|it| &it.module))
    }
    pub fn name(&self, index: usize) -> Option<&str> {
        match self {
            Self::Root(_) => None,
            Self::Named(named) => named.get(index).map(|it| it.name.as_str()),
        }
    }
    pub fn len(&self) -> usize {
        match self {
            Self::Root(_) => 1,
            Self::Named(all) => all.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
impl std::ops::Index<usize> for LibraryModules {
    type Output = Module;
    fn index(&self, index: usize) -> &Module {
        match self {
            Self::Root(root) => &std::slice::from_ref(root)[index],
            Self::Named(named) => &named[index].module,
        }
    }
}

impl Library {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn interface(&self) -> &Interface {
        &self.interface
    }
    pub fn crates(&self) -> &[String] {
        &self.crates
    }
    pub fn modules(&self) -> &LibraryModules {
        &self.modules
    }
    pub fn stand_ins(&self) -> &BTreeMap<String, String> {
        &self.stand_ins
    }
    /// What Rust and the foreign bindings call the public type at this path. JavaScript has `aliases`.
    pub fn type_name(&self, path: &str) -> String {
        name_of(&self.types, path)
    }
    /// What bindings call the modules of its crates.
    pub fn aliases(&self) -> &Aliases {
        &self.aliases
    }
    pub fn crate_folders(&self) -> &BTreeMap<String, PathBuf> {
        &self.crate_folders
    }
    pub fn drivers(&self) -> Option<&CheckedBinding> {
        self.drivers.as_ref()
    }
    pub fn into_package(self) -> Package {
        Package {
            program: self.program,
            interface: self.interface,
        }
    }
    /// A binding may omit exports, never introduce a new one.
    pub fn omit(&mut self, path: &str) -> Result<()> {
        let remove = |module: &mut Module| {
            let at = module.exports.iter().position(|it| it == path)?;
            module.has_all_exports = false;
            Some(module.exports.remove(at))
        };
        let removed = match &mut self.modules {
            LibraryModules::Root(root) => remove(root),
            LibraryModules::Named(named) => named.iter_mut().find_map(|it| remove(&mut it.module)),
        };
        removed.ok_or_else(|| format!("it doesn't export {path}, which is to be left out"))?;
        self.is_whole = false;
        Ok(())
    }

    /// The library of this folder, which has a `library.toml` or is a proven crate's. [`proof::package`] has its package.
    pub fn read(folder: &Path) -> Result<Library> {
        Self::load(folder, false)
    }

    /// Collect signatures for native glue. Only that glue can replace a model with a C ABI driver.
    pub fn read_ffi(folder: &Path) -> Result<Library> {
        Self::load(folder, true)
    }

    fn load(folder: &Path, ffi: bool) -> Result<Library> {
        let read = || match folder.join(MANIFEST).exists() {
            true => Library::several(folder, ffi, &|folder, model_only| {
                Self::one(
                    folder,
                    proof::load(folder)?.into_package(),
                    None,
                    model_only,
                    ffi,
                )
            }),
            false => Self::one(
                folder,
                proof::load(folder)?.into_package(),
                None,
                config::model_only(folder)?,
                ffi,
            ),
        };
        read().map_err(|error| format!("{}: {error}", folder.display()))
    }

    /// The library that this folder of an older checkout was, whose packages this gives, to compare its exports with those of now.
    /// Nothing translates it, so no stand-in's contract is checked again.
    pub fn baseline(folder: &Path, package: &dyn Fn(&Path) -> Result<Package>) -> Result<Library> {
        // Only bindings have a baseline, and a facade has no other exports.
        let one = |folder: &Path, model_only| {
            Self::declared(folder, package(folder)?, None, model_only, true)
        };
        let read = || match folder.join(MANIFEST).exists() {
            true => Library::several(folder, true, &one),
            false => one(folder, config::model_only(folder)?),
        };
        read().map_err(|error| format!("{}: {error}", folder.display()))
    }

    /// The library of a crate, or of only these of its functions. It is refused if `stand-ins.axioms` doesn't have the contract of
    /// each function that Rust stands in for.
    pub fn of_crate(package: VerifiedPackage, exports: Option<&[String]>) -> Result<Self> {
        let folder = package.folder().to_owned();
        let model_only = config::model_only(&folder)?;
        Self::one(&folder, package.into_package(), exports, model_only, false)
    }

    /// Checks what the translation of a crate that was just proven takes as given, before its folder has the hash of the package.
    /// `model_only` has the crates that are, of other repositories too, which nothing in this one's folders says.
    pub fn check(folder: &Path, package: Package, model_only: Vec<String>) -> Result<()> {
        let library = Self::one(folder, package, None, model_only, false)?;
        library.lower(&[])?.refuse_models()
    }

    pub fn for_testing(
        folder: &Path,
        package: UnverifiedPackage,
        exports: Option<&[String]>,
    ) -> Result<Self> {
        Self::one(
            folder,
            package.into_package(),
            exports,
            config::model_only(folder)?,
            false,
        )
    }

    fn one(
        folder: &Path,
        package: Package,
        exports: Option<&[String]>,
        model_only: Vec<String>,
        ffi: bool,
    ) -> Result<Self> {
        let mut library = Self::declared(folder, package, exports, model_only, ffi)?;
        // The file is of all that the crate exports, whichever of it this library has.
        library.check_stand_ins(folder)?;
        if let (Some(exports), LibraryModules::Root(root)) = (exports, &mut library.modules) {
            root.exports = exports.to_vec();
        }
        Ok(library)
    }

    /// What its manifest says, with no check of what stands in for a crate.
    fn declared(
        folder: &Path,
        package: Package,
        exports: Option<&[String]>,
        model_only: Vec<String>,
        ffi: bool,
    ) -> Result<Self> {
        let (own, facade) = config::read_for(folder, ffi)?;
        let own = own.ok_or("its snek.toml has no [rs]")?;
        let first = exports
            .unwrap_or(&own.exports)
            .first()
            .ok_or("the config has no exports")?;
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
        let drivers = facade
            .map(|binding| {
                binding.check_facade(&interface)?;
                binding.verify(folder, &program, &interface)
            })
            .transpose()?;
        if drivers.is_none()
            && let Some(path) = interface.imports.keys().next()
        {
            return Err(format!(
                "no translation for {path}, which its crate only declares in an `unsafe extern \"Rattle\"`: `snek c` puts a function of C's in its place"
            ));
        }
        crate::stand_ins::check(name, &own.stand_ins)?;
        check_types(&own.types, &interface)?;
        Ok(Library {
            name: name.to_string(),
            program,
            interface,
            crates: vec![name.to_string()],
            crate_folders: [(name.to_string(), folder.to_path_buf())]
                .into_iter()
                .collect(),
            modules: LibraryModules::Root(Module {
                of: name.to_string(),
                exports: own.exports.clone(),
                avx2: own.avx2,
                avx2_roots: own.avx2_roots,
                has_all_exports: exports
                    .is_none_or(|exports| own.exports.iter().all(|it| exports.contains(it))),
                zeroed: own.zeroed,
                no_boundary_alloc: own.no_boundary_alloc,
            }),
            stand_ins: own.stand_ins,
            model_only,
            types: own.types,
            is_whole: exports.is_none(),
            aliases: config::aliases(folder)?,
            drivers,
        })
    }

    fn check_stand_ins(&self, folder: &Path) -> Result<()> {
        if self.stand_ins.is_empty() {
            return crate::stand_ins::check_none(folder);
        }
        let expected =
            crate::stand_ins::axioms(&self.lower(&[])?, &self.interface, &self.stand_ins)?;
        crate::stand_ins::check_axioms(folder, &expected)
    }

    pub fn several_for_testing(
        folder: &Path,
        package: &dyn Fn(&Path) -> Result<UnverifiedPackage>,
    ) -> Result<Self> {
        Self::several(folder, false, &|path, model_only| {
            Self::one(path, package(path)?.into_package(), None, model_only, false)
        })
    }

    fn several(
        folder: &Path,
        ffi: bool,
        read_crate: &dyn Fn(&Path, Vec<String>) -> Result<Self>,
    ) -> Result<Self> {
        let manifest: Manifest = toml::from_str(&read(&folder.join(MANIFEST))?)
            .map_err(|error| format!("{MANIFEST}: {error}"))?;
        let here = folder.canonicalize().map_err(|error| error.to_string())?;
        let repository = config::root(&here)?.to_owned();
        let model_only = config::model_only_in(&repository)?;
        let mut library: Option<Library> = None;
        let mut configs = Vec::new();
        let mut crate_folders = BTreeMap::new();
        // Each name with the crate that gives it.
        let mut types: BTreeMap<String, (String, &str)> = BTreeMap::new();
        let mut aliases = Aliases::default();
        for it in &manifest.crates {
            let folder = config::named(&repository, &it.of)?;
            crate_folders.insert(it.of.clone(), folder.clone());
            let (own, _) = config::read_for(&folder, ffi)?;
            aliases = aliases.join(config::aliases(&folder)?)?;
            if folder.join(HASH).exists() {
                let failed = |error| format!("{}: {error}", it.of);
                let one = read_crate(&folder, model_only.clone()).map_err(failed)?;
                library = Some(match library {
                    None => one,
                    Some(all) => all.join(one).map_err(failed)?,
                });
            }
            for (path, name) in own.iter().flat_map(|own| &own.types) {
                let own = (name.clone(), it.of.as_str());
                if let Some((other, of)) = types.insert(path.clone(), own)
                    && other != *name
                {
                    return Err(format!(
                        "the `[rs.types]` of {of} calls {path} `{other}`, and that of {} calls it `{name}`",
                        it.of
                    ));
                }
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
                && let Ok(folder) = config::named(&repository, &name)
            {
                crate_folders.insert(name, folder);
            }
        }
        library.crate_folders = crate_folders;
        library.types = types
            .into_iter()
            .map(|(path, (name, _))| (path, name))
            .collect();
        library.is_whole = false;
        // One without a proof of its own has no other check.
        check_types(&library.types, &library.interface)?;
        library.aliases = aliases;
        library.modules =
            LibraryModules::Named(modules(&manifest.name, &manifest.crates, &configs)?);
        for it in library.modules.iter() {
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
        }
        self.drivers = match (self.drivers, more.drivers) {
            (Some(own), Some(more)) => Some(own.join(more)?),
            (own, more) => own.or(more),
        };
        self.program.join(more.program)?;
        self.interface.join(more.interface)?;
        self.crates.extend(more.crates);
        self.crate_folders.extend(more.crate_folders);
        self.aliases = self.aliases.join(more.aliases)?;
        Ok(self)
    }

    /// Select the safe boundary once, including its conversions and destructors, before freezing the program.
    pub fn lower(&self, hooks: &[RuntimeHook]) -> Result<LoweredUnit<'_>> {
        let mut types = Types::new(&self.program);
        let modules = self
            .modules
            .iter()
            .enumerate()
            .map(|(index, it)| export::Module {
                name: self.modules.name(index),
                of: &it.of,
                interface: &self.interface,
            })
            .collect();
        let mut exports = ExportSchema::new(modules, None, self.stand_ins.keys());
        exports.aliases = self.aliases.clone();
        let boundary = Boundary {
            interface: &self.interface,
            modules: &self.modules,
            stand_ins: &self.stand_ins,
            names: &self.types,
        };
        let entries = crate::safe::prepare(boundary, &mut types, &mut exports)?;
        let is_used = |path: &String| exports.named.iter().any(|it| it.path == *path);
        if self.is_whole
            && let Some(path) = self.types.keys().find(|it| !is_used(it))
        {
            return Err(format!(
                "`[rs.types]` has {path}, which none of the crate's exports uses"
            ));
        }
        let request = mono::Request {
            entries: &entries,
            hooks,
            extern_policy: (self.drivers.as_ref())
                .map_or(ExternPolicy::Refuse, ExternPolicy::Checked),
            model_only: &self.model_only,
        };
        Ok(mono::lower(types, exports, &request))
    }
}

/// Whether each path that has a name of its own is that of a public type, which some export may not reach.
fn check_types(types: &BTreeMap<String, String>, interface: &Interface) -> Result<()> {
    match types.keys().find(|it| !interface.types.contains_key(*it)) {
        None => Ok(()),
        Some(path) => Err(format!(
            "`[rs.types]` has {path}, which isn't a public type of the crate"
        )),
    }
}

/// What each module exports. A function is in the module of its own crate, whichever crate's exports it is one of.
fn modules(
    library: &str,
    listed: &[Listed],
    configs: &[Option<Config>],
) -> Result<Vec<NamedModule>> {
    let mut modules: Vec<NamedModule> = Vec::new();
    for (it, config) in listed.iter().zip(configs) {
        let name = it.module.as_ref().unwrap_or(&it.of).clone();
        is_name(&name)?;
        if TAKEN.contains(&name.as_str()) || name == library {
            return Err(format!(
                "no module can be called `{name}`, as the library has that name for something else"
            ));
        }
        for other in &modules {
            if other.name == name {
                return Err(format!("two modules are called `{name}`"));
            }
            if other.module.of == it.of {
                return Err(format!("it lists {} twice", it.of));
            }
        }
        modules.push(NamedModule {
            name,
            module: Module {
                of: it.of.clone(),
                exports: Vec::new(),
                avx2: config.as_ref().map_or(Avx2::Off, |it| it.avx2),
                avx2_roots: config
                    .as_ref()
                    .map_or_else(Vec::new, |it| it.avx2_roots.clone()),
                has_all_exports: false,
                zeroed: config
                    .as_ref()
                    .map_or_else(Vec::new, |it| it.zeroed.clone()),
                no_boundary_alloc: config.as_ref().is_some_and(|it| it.no_boundary_alloc),
            },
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
            match modules
                .iter()
                .position(|it| it.module.of == crate_of(&path))
            {
                Some(home) => {
                    let exports = &mut modules[home].module.exports;
                    if !exports.contains(&path) {
                        exports.push(path);
                    }
                }
                None => {
                    if let Some(other) = others.insert(path.clone(), at) {
                        if other == at {
                            continue;
                        }
                        let names = [other, at].map(|it| modules[it].name.as_str());
                        return Err(twice(&path, names));
                    }
                    modules[at].module.exports.push(path);
                }
            }
        }
    }
    for module in &mut modules {
        let own = &mut module.module;
        let config = listed.iter().zip(configs).find(|(it, _)| it.of == own.of);
        let mut all = config.iter().filter_map(|it| it.1.as_ref());
        own.has_all_exports = all.all(|it| it.exports.iter().all(|it| own.exports.contains(it)));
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
/// A crate of the library, and what safe Rust can call of it.
#[derive(Clone, Debug)]
pub struct Module {
    /// The crate, as MIR names it.
    pub of: String,
    pub exports: Vec<String>,
    pub avx2: Avx2,
    pub avx2_roots: Vec<String>,
    /// The types that safe Rust can make of zeros.
    pub zeroed: Vec<String>,
    /// Whether hidden allocating boundary conversions are refused for this module.
    pub no_boundary_alloc: bool,
    /// Whether nothing of the crate's `[rs] exports` was left out. Otherwise a type of [`Self::zeroed`] may not be here.
    pub has_all_exports: bool,
}

/// Where Rust checks the CPU for AVX2 and FMA, independently for each module of a library.
pub use snek_manifest::Avx2;

/// Why two modules can't both have an item of a crate that the library doesn't list.
pub fn twice(path: &str, modules: [&str; 2]) -> String {
    let ([one, two], of) = (modules, crate_of(path));
    format!(
        "the modules `{one}` and `{two}` would each define {path}. List its crate `{of}` too, whose module then has it"
    )
}

/// The crate of an item, as its path starts.
pub fn crate_of(path: &str) -> &str {
    path.split("::").next().unwrap_or_default()
}
/// The end of a path as a Rust name.
pub fn short(path: &str) -> String {
    let end = path.rsplit("::").next().unwrap_or(path);
    end.chars()
        .map(|it| if it.is_ascii_alphanumeric() { it } else { '_' })
        .collect()
}

/// What a type at a path is called: its own name, if it has one here, or the end of the path.
pub(crate) fn name_of(names: &BTreeMap<String, String>, path: &str) -> String {
    names.get(path).cloned().unwrap_or_else(|| short(path))
}

use config::Config;
pub mod config {
    use super::{Binding, Path, PathBuf, Result, read};
    /// The canonical strict `[rs]` schema shared with the other manifest readers.
    pub type Config = snek_manifest::Rs;

    use snek_manifest::{CratePattern, Root, normalize_name};

    /// The root of the repository that has this folder, which may be a proven crate's.
    pub fn root(here: &Path) -> Result<&Path> {
        find_root(here)?.ok_or_else(|| {
            format!(
                "no folder above {} has a snek.toml with repository settings",
                here.display()
            )
        })
    }

    /// An unnamed release may be a nested repository or a misplaced crate
    /// setting. Refuse the latter before it can shadow any model-only entries.
    fn find_root(here: &Path) -> Result<Option<&Path>> {
        let mut release: Option<&Path> = None;
        for folder in here.ancestors() {
            let config = folder.join("snek.toml");
            if config
                .try_exists()
                .map_err(|error| format!("{}: {error}", config.display()))?
                && let Some(table) = snek_manifest::repository(&read(&config)?)
                    .map_err(|error| format!("{}: {error}", config.display()))?
            {
                if let Some(below) = release {
                    return Err(format!(
                        "{} has a [release], which only the repository's root {} may have",
                        below.join("snek.toml").display(),
                        config.display()
                    ));
                }
                if table.repository.is_some() || table.release.is_none() {
                    return Ok(Some(folder));
                }
                release = Some(folder);
            }
            if release.is_some() && folder.join(".git").exists() {
                break;
            }
        }
        Ok(release)
    }

    /// The `[rs]` of the crate in this folder.
    pub fn of(folder: &Path) -> Result<Option<Config>> {
        Ok(read_for(folder, false)?.0)
    }

    /// The same for bindings if `ffi`, where a facade's exports are those of its `[ffi]`, with its drivers.
    pub(super) fn read_for(folder: &Path, ffi: bool) -> Result<(Option<Config>, Option<Binding>)> {
        let manifest = parse_config(&folder.join("snek.toml"))?;
        manifest.check_ffi()?;
        if let Some(it) = &manifest.rs {
            it.avx2.check(&it.avx2_roots)?;
        }
        if ffi
            && let Some(facade) = manifest.ffi
            && !facade.exports.is_empty()
        {
            let c = manifest.c.ok_or("[ffi] exports need [c] drivers")?;
            let exports = facade.exports;
            let config = Config {
                exports,
                ..manifest.rs.unwrap_or_default()
            };
            return Ok((Some(config), Some(Binding::from(&c))));
        }
        Ok((manifest.rs, None))
    }

    /// What the bindings of the crate in this folder call the modules of others.
    pub fn aliases(folder: &Path) -> Result<snek_manifest::Aliases> {
        Ok(parse_config(&folder.join("snek.toml"))?.aliases)
    }

    fn all_crates(root: &Path, own: &Root) -> Result<Vec<PathBuf>> {
        let mut roots = std::collections::BTreeSet::new();
        for pattern in &own.crates {
            let pattern = CratePattern::parse(pattern).map_err(|error| error.to_string())?;
            match pattern {
                CratePattern::Exact(path) => {
                    let folder = root.join(path);
                    if !folder.is_dir() {
                        return Err(format!(
                            "crate root {} is not a directory",
                            folder.display()
                        ));
                    }
                    roots.insert(folder);
                }
                CratePattern::Glob {
                    parent,
                    prefix,
                    suffix,
                } => {
                    let base = root.join(parent);
                    if !base.is_dir() {
                        return Err(format!("crate root {} is not a directory", base.display()));
                    }
                    for entry in std::fs::read_dir(&base)
                        .map_err(|error| format!("can't read {}: {error}", base.display()))?
                    {
                        let entry = entry.map_err(|error| error.to_string())?;
                        let ty = entry.file_type().map_err(|error| error.to_string())?;
                        let name = entry.file_name();
                        let Some(name) = name.to_str() else { continue };
                        if ty.is_dir()
                            && !ty.is_symlink()
                            && !name.starts_with('.')
                            && name != "target"
                            && name.starts_with(&prefix)
                            && name.ends_with(&suffix)
                        {
                            roots.insert(entry.path());
                        }
                    }
                }
            }
        }
        let mut found = Vec::new();
        let mut visited = std::collections::BTreeSet::new();
        for folder in roots {
            collect(&folder, root, own, &mut visited, &mut found)?;
        }
        let mut names = std::collections::BTreeMap::new();
        for folder in &found {
            let relative = folder
                .strip_prefix(root)
                .map_err(|_| format!("{} isn't below {}", folder.display(), root.display()))?
                .to_str()
                .ok_or_else(|| format!("{} isn't UTF-8", folder.display()))?;
            let name = normalize_name(relative).map_err(|error| format!("{relative}: {error}"))?;
            if let Some(before) = names.insert(name.clone(), relative.to_owned()) {
                return Err(format!(
                    "two crates are named `{name}`: {before} and {relative}"
                ));
            }
        }
        Ok(found)
    }

    fn collect(
        folder: &Path,
        root: &Path,
        own: &Root,
        visited: &mut std::collections::BTreeSet<PathBuf>,
        found: &mut Vec<PathBuf>,
    ) -> Result<()> {
        if !visited.insert(folder.to_owned()) {
            return Ok(());
        }
        let relative = folder
            .strip_prefix(root)
            .map_err(|_| format!("{} isn't below {}", folder.display(), root.display()))?
            .to_str()
            .ok_or_else(|| format!("{} isn't UTF-8", folder.display()))?
            .replace('\\', "/");
        if own
            .skipped
            .iter()
            .any(|skip| relative == *skip || relative.starts_with(&format!("{skip}/")))
        {
            return Ok(());
        }
        if folder.join("snek.toml").is_file() {
            found.push(folder.to_owned());
        }
        let mut entries = std::fs::read_dir(folder)
            .map_err(|error| format!("can't read {}: {error}", folder.display()))?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let ty = entry.file_type().map_err(|error| error.to_string())?;
            let name = entry.file_name();
            if ty.is_dir()
                && !ty.is_symlink()
                && name.to_str().is_some_and(|it| {
                    !it.starts_with('.')
                        && (it != "target"
                            && (!matches!(it, "src" | "specs" | "lemmas" | "proofs" | "mir")
                                || folder.join(it).join("snek.toml").is_file()))
                })
            {
                collect(&entry.path(), root, own, visited, found)?;
            }
        }
        Ok(())
    }

    /// The crates of the repository around a proven crate's folder whose `snek.toml` says that they are `model-only`. `snek prove`
    /// knows those of other repositories too, and keeps no MIR that reaches one.
    pub fn model_only(folder: &Path) -> Result<Vec<String>> {
        let here = std::path::absolute(folder).map_err(|error| error.to_string())?;
        if let Some(root) = find_root(&here)? {
            return model_only_in(root);
        }
        // Outside of a repository there is no other crate that could say so, and nothing that `snek` proved.
        Ok(Vec::new())
    }

    /// The same for the repository with this root.
    pub fn model_only_in(root: &Path) -> Result<Vec<String>> {
        let config = root.join("snek.toml");
        let own: Root = toml::from_str(&read(&config)?)
            .map_err(|error| format!("{}: {error}", config.display()))?;
        let mut found = Vec::new();
        for folder in all_crates(root, &own)? {
            if parse_config(&folder.join("snek.toml"))?.model_only {
                let name = folder
                    .file_name()
                    .and_then(|it| it.to_str())
                    .ok_or("a crate's folder isn't UTF-8")?;
                found.push(normalize_name(name).map_err(|error| error.to_string())?);
            }
        }
        found.sort();
        Ok(found)
    }

    /// The folder of the crate of this name, which has to be one of ours.
    pub fn named(rattle: &Path, name: &str) -> Result<PathBuf> {
        let repository = root(rattle)?;
        let config = repository.join("snek.toml");
        let own: Root = toml::from_str(&read(&config)?).map_err(|error| error.to_string())?;
        let wanted = normalize_name(name).map_err(|error| error.to_string())?;
        let mut found = all_crates(repository, &own)?;
        found.retain(|it| {
            it.file_name()
                .and_then(|it| it.to_str())
                .and_then(|it| normalize_name(it).ok())
                .is_some_and(|it| it == wanted)
        });
        match <[PathBuf; 1]>::try_from(found) {
            Ok([it]) => Ok(it),
            Err(found) => Err(format!("{} crates are called `{name}`", found.len())),
        }
    }

    fn parse_config(config: &Path) -> Result<snek_manifest::Entry> {
        toml::from_str(&read(config)?).map_err(|error| format!("{}: {error}", config.display()))
    }
}

#[cfg(test)]
mod test;
