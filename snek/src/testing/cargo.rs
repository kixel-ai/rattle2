//! What Cargo and rustc say of what they built.

use super::Error;
use super::workspace::Workspace;
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[cfg(test)]
mod test;

/// A line of Cargo's `--message-format=json`.
#[derive(Debug, Deserialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
pub enum Message {
    /// What rustc says of some code.
    CompilerMessage {
        /// The crate.
        package_id: String,
        /// Which part of it.
        target: Part,
        /// What it says.
        message: Diagnostic,
    },
    /// Something that rustc made, or that was there.
    CompilerArtifact {
        /// The crate.
        package_id: String,
        /// Which part of it.
        target: Part,
        /// How.
        profile: Profile,
        /// The files.
        filenames: Vec<String>,
        /// The program, if it is one.
        executable: Option<String>,
    },
    /// A build script that ran, or whose output was there.
    BuildScriptExecuted {
        /// The crate.
        package_id: String,
        /// Where it wrote.
        out_dir: String,
    },
    /// Something else.
    #[serde(other)]
    Other,
}

/// What rustc says.
#[derive(Debug, Deserialize)]
pub struct Diagnostic {
    level: String,
    rendered: Option<String>,
}

/// A library, a test or something else of a crate.
#[derive(Debug, Deserialize)]
pub struct Part {
    name: String,
    kind: Vec<String>,
}

/// How rustc made something.
#[derive(Debug, Deserialize)]
pub struct Profile {
    test: bool,
}

/// What Cargo made of some crates.
#[derive(Debug, Default)]
pub struct Built {
    /// Whether all of it could be built.
    pub is_whole: bool,
    /// The programs with the tests of each crate, by the test's name.
    pub tests: BTreeMap<String, BTreeMap<String, String>>,
    /// rustc's errors in each crate.
    pub errors: BTreeMap<String, String>,
    /// The files of each thing that rustc made of a crate, or with `true` of its tests.
    made: BTreeMap<(String, bool), Vec<Vec<String>>>,
    /// Where the build script of each crate wrote.
    written: BTreeMap<String, BTreeSet<String>>,
    /// What Cargo printed for people.
    pub printed: String,
}

impl Built {
    /// Reads one more line.
    pub fn add(&mut self, workspace: &Workspace, message: Message) {
        let of = |id: &str| workspace.member(id).map(ToOwned::to_owned);
        match message {
            Message::CompilerMessage {
                package_id,
                target,
                message,
            } => {
                let is_error = message.level.starts_with("error") && !target.is_script();
                if let (Some(name), true) = (of(&package_id), is_error) {
                    let text = message.rendered.unwrap_or_default();
                    self.errors.entry(name).or_default().push_str(&text);
                }
            }
            Message::CompilerArtifact {
                package_id,
                target,
                profile,
                filenames,
                executable,
            } => {
                let Some(name) = of(&package_id).filter(|_| !target.is_script()) else {
                    return;
                };
                if profile.test || !target.kind.iter().any(|it| it == "bin") {
                    let made = self.made.entry((name.clone(), profile.test));
                    made.or_default().push(filenames);
                }
                if let (Some(program), true) = (executable, profile.test) {
                    let tests = self.tests.entry(name).or_default();
                    tests.insert(target.name, program);
                }
            }
            Message::BuildScriptExecuted {
                package_id,
                out_dir,
            } => {
                if let Some(name) = of(&package_id) {
                    self.written.entry(name).or_default().insert(out_dir);
                }
            }
            Message::Other => {}
        }
    }

    /// The files of each thing that rustc made of these crates, `name` with its tests and those below it without.
    pub fn made(&self, name: &str, own: &BTreeSet<String>) -> impl Iterator<Item = &[String]> {
        let is_below = move |it: &str, is_test: bool| own.contains(it) && (it == name || !is_test);
        let made = self.made.iter();
        made.filter(move |it| is_below(&it.0.0, it.0.1))
            .flat_map(|it| it.1.iter().map(Vec::as_slice))
    }

    /// Where the build script of a crate wrote what rustc compiled. Cargo has to say it, unless something couldn't be built.
    pub fn written(&self, name: &str) -> Result<impl Iterator<Item = &str>, Error> {
        let found = self.written.get(name);
        if found.is_none() && self.is_whole {
            return Err(Error(format!(
                "Cargo doesn't say what the build of {name} wrote"
            )));
        }
        Ok(found.into_iter().flatten().map(String::as_str))
    }
}

impl Part {
    fn is_script(&self) -> bool {
        self.kind.iter().any(|it| it == "custom-build")
    }
}

/// The names that rustc's list for this file may have, beside it.
pub fn lists_of(made: &str) -> [String; 2] {
    let (folder, name) = made.rsplit_once('/').unwrap_or((".", made));
    let stem = name.strip_prefix("lib").unwrap_or(name);
    let stem = stem.split('.').next().unwrap_or(stem);
    [
        format!("{folder}/{stem}.d"),
        format!("{folder}/lib{stem}.d"),
    ]
}

/// The files that such a list has.
pub fn read_in(list: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for line in list.lines().filter(|it| !it.starts_with('#')) {
        let Some((_, files)) = line.split_once(": ") else {
            continue;
        };
        let mut file = String::new();
        let mut letters = files.chars().peekable();
        while let Some(it) = letters.next() {
            match it {
                '\\' if letters.peek() == Some(&' ') => {
                    letters.next();
                    file.push(' ');
                }
                ' ' => {
                    found.insert(core::mem::take(&mut file));
                }
                _ => file.push(it),
            }
        }
        found.insert(file);
    }
    found.remove("");
    found
}
