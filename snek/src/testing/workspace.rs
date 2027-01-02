//! What each crate of the workspace, and its tests, are made of.

use super::Error;
use crate::manifest::{Manifest, Targets};
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[cfg(test)]
mod test;

/// The library that the build of each generated crate translates with. Its runtime is tested by itself too.
pub const TRANSLATOR: &str = "mir2rs";
/// The zero-dependency crate whose tests exercise translated runtime support.
pub const RUNTIME: &str = "mir2rs-rt";

/// What `cargo metadata` prints.
#[derive(Debug, Deserialize)]
pub struct Metadata {
    packages: Vec<Package>,
    workspace_members: Vec<String>,
    workspace_root: String,
    resolve: Resolve,
}

#[derive(Debug, Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    manifest_path: String,
    metadata: Option<PackageMetadata>,
}

#[derive(Debug, Default, Deserialize)]
struct PackageMetadata {
    #[serde(default)]
    snek: SnekMetadata,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    Tool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SnekMetadata {
    role: Option<Role>,
    #[serde(default)]
    targets: Vec<String>,
    #[serde(default)]
    inputs: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Debug, Deserialize)]
struct Node {
    id: String,
    features: Vec<String>,
    deps: Vec<Dependency>,
}

#[derive(Debug, Deserialize)]
struct Dependency {
    pkg: String,
    dep_kinds: Vec<Kind>,
}

#[derive(Debug, Deserialize)]
struct Kind {
    kind: Option<String>,
}

/// Our crates, and all that their tests read.
#[derive(Debug)]
pub struct Workspace {
    /// The name of each package, by its ID.
    names: BTreeMap<String, String>,
    nodes: BTreeMap<String, Node>,
    /// The ID of each member, by its name.
    members: BTreeMap<String, String>,
    /// What Cargo calls each member, as other packages may have the same name.
    specs: BTreeMap<String, String>,
    /// The folder of each member in the checkout.
    folders: BTreeMap<String, String>,
    metadata: BTreeMap<String, SnekMetadata>,
    /// The files that Git knows or would add.
    files: BTreeSet<String>,
    /// The folder in rattle/ of each generated crate.
    programs: BTreeMap<String, String>,
    /// The recorded answers of each of those, and of the libraries that it has the Rust of.
    answers: BTreeMap<String, BTreeSet<String>>,
    /// Why the Rust of a member can't be tested, though a `snek.toml` is beside its `Cargo.toml`.
    unsupported: BTreeMap<String, String>,
}

/// A crate with all below it.
#[derive(Debug, PartialEq, Eq)]
pub struct Closure {
    /// Our crates, with itself.
    pub own: BTreeSet<String>,
    /// The IDs of the others with their features.
    pub others: BTreeSet<String>,
}

impl Workspace {
    /// Puts together what Cargo, Git and every `snek.toml` say.
    pub fn new(
        metadata: Metadata,
        files: BTreeSet<String>,
        manifest: &Manifest,
    ) -> Result<Self, Error> {
        let member_ids: BTreeSet<_> = metadata.workspace_members.into_iter().collect();
        let (mut names, mut members) = (BTreeMap::new(), BTreeMap::new());
        let (mut specs, mut folders, mut package_metadata) =
            (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        let targets = super::targets::names();
        for it in metadata.packages {
            if member_ids.contains(&it.id) {
                let folder = it
                    .manifest_path
                    .strip_prefix(&metadata.workspace_root)
                    .and_then(|it| it.strip_prefix('/')?.strip_suffix("/Cargo.toml"));
                let folder = folder.ok_or_else(|| {
                    Error(format!(
                        "{} isn't in the workspace's folder",
                        it.manifest_path
                    ))
                })?;
                folders.insert(it.name.clone(), folder.to_owned());
                specs.insert(it.name.clone(), format!("{}@{}", it.name, it.version));
                members.insert(it.name.clone(), it.id.clone());
                let snek = it.metadata.unwrap_or_default().snek;
                for target in &snek.targets {
                    if !targets.contains(target.as_str()) {
                        return Err(Error(format!(
                            "{}: unknown [package.metadata.snek] target `{target}`; name individual targets such as debug and release",
                            it.manifest_path
                        )));
                    }
                }
                package_metadata.insert(it.name.clone(), snek);
            }
            names.insert(it.id, it.name);
        }
        let nodes = metadata.resolve.nodes.into_iter();
        // One that isn't in the workspace has no Rust to test.
        let (mut programs, mut answers) = (BTreeMap::new(), BTreeMap::new());
        for (name, folder) in manifest.programs() {
            if members.contains_key(name) {
                if matches!(
                    manifest.rs(folder).and_then(|it| it.targets.as_ref()),
                    Some(Targets::External)
                ) {
                    return Err(Error(format!(
                        "{name} is a workspace member, so its [rs] targets cannot be external"
                    )));
                }
                let recorded = manifest.answers(folder);
                answers.insert(
                    name.to_owned(),
                    recorded.map_err(|it| Error(format!("{it}")))?,
                );
                programs.insert(name.to_owned(), manifest.path(folder));
            }
        }
        let unsupported = folders
            .iter()
            .filter(|(_, folder)| files.contains(&format!("{folder}/snek.toml")))
            .filter_map(|(name, folder)| Some((name.clone(), misplaced(manifest, name, folder)?)))
            .collect();
        Ok(Workspace {
            names,
            nodes: nodes.map(|it| (it.id.clone(), it)).collect(),
            members,
            specs,
            folders,
            metadata: package_metadata,
            files,
            programs,
            answers,
            unsupported,
        })
    }

    /// The names of our crates.
    pub fn members(&self) -> BTreeSet<String> {
        self.members.keys().cloned().collect()
    }

    /// The name of our crate with this ID.
    pub fn member(&self, id: &str) -> Option<&str> {
        let name = self.names.get(id)?;
        (self.members.get(name)? == id).then_some(name)
    }

    /// The package name in Cargo's formatted dependency ID, such as
    /// `registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0 ["std"]`.
    pub fn dependency_name(&self, formatted: &str) -> Option<&str> {
        let id = formatted.split_once(' ').map_or(formatted, |(id, _)| id);
        self.names.get(id).map(String::as_str)
    }

    /// What Cargo calls a crate of ours.
    pub fn spec(&self, name: &str) -> Result<&str, Error> {
        let spec = self.specs.get(name).map(String::as_str);
        spec.ok_or_else(|| Error(format!("the workspace has no crate `{name}`")))
    }

    /// The files that Git knows or would add.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.files.iter().map(String::as_str)
    }

    /// The folder of a crate of ours.
    pub fn folder(&self, name: &str) -> Result<&str, Error> {
        let folder = self.folders.get(name).map(String::as_str);
        folder.ok_or_else(|| Error(format!("the workspace has no crate `{name}`")))
    }

    /// The crates whose Rust `mir2rs` writes.
    pub fn generated(&self) -> impl Iterator<Item = &str> {
        self.programs.keys().map(String::as_str)
    }

    /// Whether `mir2rs` writes this crate's Rust.
    pub fn is_generated(&self, name: &str) -> bool {
        self.programs.contains_key(name)
    }

    /// Whether this is the repository of `mir2rs`, whose own files and checks no other has.
    pub fn has_translator(&self) -> bool {
        self.members.contains_key(TRANSLATOR)
    }

    /// Fails if one of these crates, or one of ours below it, has a `snek.toml` whose program no key would have.
    pub fn check_layout<'a>(
        &self,
        names: impl IntoIterator<Item = &'a String>,
    ) -> Result<(), Error> {
        let mut found = BTreeSet::new();
        for name in names {
            for it in self.closure(name)?.own {
                found.extend(self.unsupported.get(&it).map(String::as_str));
            }
        }
        if found.is_empty() {
            return Ok(());
        }
        let found: Vec<_> = found.into_iter().collect();
        Err(Error(found.join("\n")))
    }

    /// Whether a package is a tool that has its own checks instead of crate tests.
    pub fn is_tool(&self, name: &str) -> bool {
        matches!(
            self.metadata.get(name).and_then(|it| it.role.as_ref()),
            Some(Role::Tool)
        )
    }

    /// Whether a package has opted into a target by name.
    pub fn metadata_targets(&self, name: &str) -> &[String] {
        self.metadata
            .get(name)
            .map_or(&[], |it| it.targets.as_slice())
    }

    /// Extra files a package's tests read outside its normal source tree.
    pub fn metadata_inputs(&self, name: &str) -> &[String] {
        self.metadata
            .get(name)
            .map_or(&[], |it| it.inputs.as_slice())
    }

    /// A crate with all that it and its tests use. What `mir2rs` writes stands for it below others.
    pub fn closure(&self, name: &str) -> Result<Closure, Error> {
        self.reach(name, true)
    }

    /// The crates of ours that a build without tests has: this one with all that it uses, but for its tests.
    pub fn below(&self, name: &str) -> Result<BTreeSet<String>, Error> {
        Ok(self.reach(name, false)?.own)
    }

    fn reach(&self, name: &str, has_tests: bool) -> Result<Closure, Error> {
        let missing = |it: &str| Error(format!("Cargo's metadata has no crate `{it}`"));
        let first = self.members.get(name).ok_or_else(|| missing(name))?;
        let (mut own, mut others) = (BTreeSet::new(), BTreeSet::new());
        let (mut found, mut waiting) = (BTreeSet::new(), Vec::from([first]));
        while let Some(id) = waiting.pop() {
            if !found.insert(id) {
                continue;
            }
            let node = self.nodes.get(id).ok_or_else(|| missing(id))?;
            match self.member(id) {
                Some(TRANSLATOR) if id != first => continue,
                Some(it) => {
                    own.insert(it.to_owned());
                }
                None => {
                    let mut features: Vec<_> = node.features.iter().collect();
                    features.sort();
                    others.insert(format!("{id} {features:?}"));
                }
            }
            // Only a crate's own tests use what it has for tests.
            let is_used = |it: &&Dependency| {
                (has_tests && id == first)
                    || it
                        .dep_kinds
                        .iter()
                        .any(|it| it.kind.as_deref() != Some("dev"))
            };
            waiting.extend(node.deps.iter().filter(is_used).map(|it| &it.pkg));
        }
        Ok(Closure { own, others })
    }

    /// The files that a crate and its tests are made of, but for the Rust that `mir2rs` writes.
    pub fn inputs(&self, name: &str) -> Result<BTreeSet<String>, Error> {
        let mut found = BTreeSet::new();
        for it in self.closure(name)?.own {
            if it == name {
                found.extend(self.metadata_inputs(&it).iter().cloned());
            }
            let folder = self.folder(&it)?;
            let is_input = |file: &&String| {
                let Some(inside) = below(file, folder) else {
                    return false;
                };
                let part = inside.split_once('/').map_or("", |it| it.0);
                // `snek` runs no benchmark, and only the tests of a crate itself.
                let is_unread =
                    part == "benches" || it != name && matches!(part, "examples" | "tests");
                !is_unread && !file.ends_with(".sh") && !file.ends_with(".py")
            };
            found.extend(self.files.iter().filter(is_input).cloned());
            if it == "record" {
                // Its source for both languages.
                found.insert("rattle/record/src/calls.rt".to_owned());
            }
            if let Some(program) = self.programs.get(&it) {
                found.extend(self.recorded(program));
                let answers = self.answers.get(&it).into_iter().flatten();
                found.extend(answers.filter(|it| self.files.contains(*it)).cloned());
                // These are between what `mir2rs` writes and what a build has. In another repository that is the crate's own
                // build script, and `mir2rs` is a dependency whose ID is in the key.
                let between = [
                    "generated/build.rs",
                    "generated/lib.rs",
                    "mir2rs/Cargo.toml",
                    "mir2rs/build.rs",
                    "mir2rs/src/cache.rs",
                    "mir2rs/src/config.rs",
                    "mir2rs-rt/src/wasm.rs",
                    "rattle-ir/src/proof.rs",
                    "rattle-lower/src/library.rs",
                    "snek-manifest/src/lib.rs",
                ];
                if self.has_translator() {
                    found.extend(between.map(ToOwned::to_owned));
                }
            }
        }
        Ok(found)
    }

    /// The inputs and answers in this folder of rattle/ that the tests of its Rust may read. rustc's own lists say what this
    /// misses.
    fn recorded(&self, folder: &str) -> impl Iterator<Item = String> {
        let is_recorded = move |file: &&String| {
            let Some(inside) = below(file, folder) else {
                return false;
            };
            if let Some(name) = inside.strip_prefix("mir/") {
                // `mir2rs` reads these.
                let name = name.rsplit('/').next().unwrap_or(name);
                return !matches!(name, "rpkg.sha256" | "shown.mir" | "sources.sha256");
            }
            let is_answers = inside.ends_with(".txt") || inside.ends_with(".s16le");
            (is_answers && !inside.contains('/'))
                || matches!(inside, "src/calls.rt" | "src/cases.rt" | "src/leases.rt")
        };
        self.files.iter().filter(is_recorded).cloned()
    }

    /// The files that the runtime's own tests are about, and what they are built with.
    pub fn runtime(&self) -> impl Iterator<Item = &str> {
        let own = ["mir2rs-rt/Cargo.toml", "mir2rs-rt/build.rs"];
        self.files()
            .filter(|it| it.starts_with("mir2rs-rt/src/"))
            .chain(own)
    }
}

/// The path of this file inside of a folder.
fn below<'a>(file: &'a str, folder: &str) -> Option<&'a str> {
    file.strip_prefix(folder)?.strip_prefix('/')
}

/// Why `snek test` can't test this member, whose folder has a `snek.toml`, if it can't.
fn misplaced(manifest: &Manifest, name: &str, folder: &str) -> Option<String> {
    let Some((inside, _)) = manifest
        .entries()
        .find(|(inside, _)| manifest.path(inside) == folder)
    else {
        return Some(format!(
            "`snek test` can't test `{name}`: {folder}/snek.toml is outside of the root's `crates` patterns, where no key would have \
             its MIR; move that crate there"
        ));
    };
    match manifest.program_in(inside)? {
        package if package == name => None,
        package => Some(format!(
            "`snek test` can't test `{name}`: the `[rs]` of {folder}/snek.toml is for the package `{package}`; call the package \
             that, or name it by `package` in that `[rs]`"
        )),
    }
}
