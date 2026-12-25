//! What each crate of the workspace, and its tests, are made of.

use super::Error;
use crate::manifest::Manifest;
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

/// What the tests of `mir2rs` itself read of the crates, some of it while they run.
const READ_BY_TRANSLATOR: [&str; 10] = [
    "rattle/boundary/mir/interface.txt",
    "rattle/loudness/mir/interface.txt",
    "rattle/loudness/mir/program.sha256",
    "rattle/loudness/snek.toml",
    "rattle/rbsp/mir/interface.txt",
    "rattle/rbsp/mir/program.sha256",
    "rattle/rbsp/snek.toml",
    "rattle/slab/mir/interface.txt",
    "rattle/slab/mir/program.sha256",
    "rattle/slab/snek.toml",
];

/// The mistakes of `planted.py`. A key has the one that it is for.
const MISTAKES: &str = "mir2rs/tests/planted.txt";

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
    /// The files that Git knows or would add.
    files: BTreeSet<String>,
    /// The folder in rattle/ of each generated crate.
    programs: BTreeMap<String, String>,
    /// The recorded answers of each of those, and of the libraries that it has the Rust of.
    answers: BTreeMap<String, BTreeSet<String>>,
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
        let (mut specs, mut folders) = (BTreeMap::new(), BTreeMap::new());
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
            }
            names.insert(it.id, it.name);
        }
        let nodes = metadata.resolve.nodes.into_iter();
        // One that isn't in the workspace has no Rust to test.
        let (mut programs, mut answers) = (BTreeMap::new(), BTreeMap::new());
        for (name, folder) in manifest.programs() {
            if members.contains_key(name) {
                let recorded = manifest.answers(folder);
                answers.insert(
                    name.to_owned(),
                    recorded.map_err(|it| Error(format!("{it}")))?,
                );
                programs.insert(name.to_owned(), format!("rattle/{folder}"));
            }
        }
        Ok(Workspace {
            names,
            nodes: nodes.map(|it| (it.id.clone(), it)).collect(),
            members,
            specs,
            folders,
            files,
            programs,
            answers,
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
        if name == TRANSLATOR {
            found.extend(READ_BY_TRANSLATOR.map(ToOwned::to_owned));
        }
        for it in self.closure(name)?.own {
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
                // These are between what `mir2rs` writes and what a build has.
                let between = [
                    "generated/build.rs",
                    "generated/lib.rs",
                    "mir2rs/Cargo.toml",
                    "mir2rs/src/config.rs",
                    "rattle-ir/src/proof.rs",
                ];
                found.extend(between.map(ToOwned::to_owned));
                // What the tests of several crates share.
                let has = |file: &str| found.contains(&format!("{folder}/tests/{file}.rs"));
                let mut shared = Vec::new();
                if has("said/mod") {
                    shared.push("generated/sorted.rs".to_owned());
                }
                if has("endpoints/tls") {
                    shared.push("generated/kuic_tls.rs".to_owned());
                }
                let of_sessions = ["endpoints", "model"].into_iter();
                let of_sessions = of_sessions.filter(|file| it.ends_with("_session") && has(file));
                shared.extend(of_sessions.map(|file| format!("generated/session_{file}.rs")));
                found.extend(shared);
            }
        }
        found.remove(MISTAKES);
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
                return !matches!(
                    name,
                    "interface.txt" | "program.sha256" | "shown.mir" | "sources.sha256"
                );
            }
            let is_answers = inside.ends_with(".txt") || inside.ends_with(".s16le");
            (is_answers && !inside.contains('/'))
                || matches!(inside, "src/calls.rt" | "src/cases.rt" | "src/leases.rt")
        };
        self.files.iter().filter(is_recorded).cloned()
    }

    /// The files that the runtime's own tests are about, and what they are built with.
    pub fn runtime(&self) -> impl Iterator<Item = &str> {
        let others = ["mir2rs/Cargo.toml", "mir2rs/src/lib.rs"];
        self.files().filter(|it| is_runtime(it)).chain(others)
    }

    /// The files of the library whose tests are the runtime's.
    pub fn translator(&self) -> impl Iterator<Item = &str> {
        self.files().filter(|it| it.starts_with("mir2rs/src/"))
    }
}

/// The path of this file inside of a folder.
fn below<'a>(file: &'a str, folder: &str) -> Option<&'a str> {
    file.strip_prefix(folder)?.strip_prefix('/')
}

fn is_runtime(file: &str) -> bool {
    let is_own = matches!(
        file.rsplit('/').next(),
        Some("rt.rs" | "simd.rs" | "test.rs")
    );
    file.starts_with("mir2rs/src/test/") || file.starts_with("mir2rs/src/") && is_own
}

/// Checks that a file of the translator has no test, and that one of the runtime's tests tests only the runtime. Both are in the
/// same library, and the key of those tests has only the runtime.
pub fn check_runtime(file: &str, text: &str) -> Result<(), Error> {
    if !is_runtime(file) {
        return if text.contains("#[test]") {
            Err(Error(format!(
                "{file} has a test, which has to be in src/test.rs"
            )))
        } else {
            Ok(())
        };
    }
    let is_word = |it: char| it.is_alphanumeric() || it == '_';
    for (at, _) in text.match_indices("crate::") {
        let before = text.get(..at).and_then(|it| it.chars().next_back());
        let after = text.get(at..).and_then(|it| it.strip_prefix("crate::"));
        let after = after.unwrap_or("");
        // As in `mycrate::`.
        if before.is_some_and(is_word) || !after.starts_with(|it| is_word(it) || it == '{') {
            continue;
        }
        let used = after.split(|it| !is_word(it)).next().unwrap_or("");
        if !matches!(used, "rt" | "simd") {
            return Err(Error(format!(
                "{file} uses `crate::{used}`, so the runtime's tests don't only test the runtime"
            )));
        }
    }
    Ok(())
}
