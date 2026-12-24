//! Which crates there are, and what each is proved after.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[cfg(test)]
mod test;

/// The crates of the standard library, each with those that it uses.
pub const LIBRARY: [(&str, &[&str]); 7] = [
    ("core", &[]),
    ("os", &["core"]),
    ("access", &["core", "os"]),
    ("heap", &["core", "access", "os"]),
    ("global", &["core"]),
    ("alloc", &["core", "global"]),
    ("std", &["core", "access", "alloc", "global", "heap", "os"]),
];

/// The programs that we translate, each with the folders of the crates that it is proved with, in order. The last is its own.
#[derive(Debug)]
pub struct Manifest {
    programs: BTreeMap<String, Vec<String>>,
}

/// Why a manifest is refused, or has no such crate.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// This can't be a crate's name.
    BadName(String),
    /// This program has no crate.
    Empty(String),
    /// Two crates of this program have this name.
    Twice {
        /// The program.
        program: String,
        /// The name.
        name: String,
    },
    /// The manifest lists this program twice.
    SameProgram(String),
    /// No crate has this name. Those that there are come with it.
    Unknown(String, Vec<String>),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadName(it) => write!(f, "`{it}` can't be the name of a crate"),
            Error::Empty(it) => write!(f, "the program `{it}` has no crate"),
            Error::Twice { program, name } => {
                write!(
                    f,
                    "two crates of the program `{program}` are named `{name}`"
                )
            }
            Error::SameProgram(it) => write!(f, "the program `{it}` is listed twice"),
            Error::Unknown(it, known) => {
                write!(
                    f,
                    "no crate is named `{it}`; there are {}",
                    known.join(", ")
                )
            }
        }
    }
}

impl core::error::Error for Error {}

/// The name that Rattle has for the crate in this folder.
pub fn name_of(folder: &str) -> &str {
    folder.rsplit('/').next().unwrap_or(folder)
}

/// Checks that a crate can have this name, and that the standard library doesn't.
pub fn check_name(name: &str) -> Result<(), Error> {
    let mut letters = name.chars();
    let starts = letters
        .next()
        .is_some_and(|it| it == '_' || it.is_ascii_lowercase());
    let goes_on = letters.all(|it| it == '_' || it.is_ascii_lowercase() || it.is_ascii_digit());
    if starts && goes_on && LIBRARY.iter().all(|it| it.0 != name) {
        Ok(())
    } else {
        Err(Error::BadName(name.to_owned()))
    }
}

/// Checks that crates can be proved together, which Rattle tells apart only by name.
pub fn check_chain(program: &str, folders: &[String]) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    for name in folders.iter().map(|it| name_of(it)) {
        check_name(name)?;
        if !seen.insert(name) {
            return Err(Error::Twice {
                program: program.to_owned(),
                name: name.to_owned(),
            });
        }
    }
    if folders.is_empty() {
        return Err(Error::Empty(program.to_owned()));
    }
    Ok(())
}

impl Manifest {
    /// Checks a manifest: each program with its crates' folders.
    pub fn new(listed: Vec<(String, Vec<String>)>) -> Result<Self, Error> {
        let mut programs = BTreeMap::new();
        for (program, folders) in listed {
            check_name(&program)?;
            check_chain(&program, &folders)?;
            if programs.insert(program.clone(), folders).is_some() {
                return Err(Error::SameProgram(program));
            }
        }
        Ok(Manifest { programs })
    }

    /// The programs that we translate.
    pub fn programs(&self) -> impl Iterator<Item = &str> {
        self.programs.keys().map(String::as_str)
    }

    /// Whether it is a program that we translate.
    pub fn is_program(&self, name: &str) -> bool {
        self.programs.contains_key(name)
    }

    /// The folders that this crate is proved with, its own last. A program's name comes before a library's folder.
    pub fn chain(&self, name: &str) -> Result<Vec<String>, Error> {
        if let Some(folders) = self.programs.get(name) {
            return Ok(folders.clone());
        }
        self.chain_of_folder(name)
            .ok_or_else(|| Error::Unknown(name.to_owned(), self.names()))
    }

    /// The same by the crate's folder, if any program uses it: its own program, or the fewest crates that some program has up
    /// to it.
    pub fn chain_of_folder(&self, folder: &str) -> Option<Vec<String>> {
        let mut found: Option<&[String]> = None;
        for folders in self.programs.values() {
            let Some(end) = folders.iter().position(|it| it == folder) else {
                continue;
            };
            let chain = folders.get(..=end).unwrap_or_default();
            let is_own = end.saturating_add(1) == folders.len();
            if is_own || found.is_none_or(|it| chain.len() < it.len()) {
                found = Some(chain);
            }
            if is_own {
                break;
            }
        }
        found.map(<[String]>::to_vec)
    }

    /// Each crate's folder, with those that it is proved with, those below first.
    pub fn crates(&self) -> Vec<(String, Vec<String>)> {
        let mut seen = BTreeSet::new();
        let mut crates = Vec::new();
        for folder in self.programs.values().flatten() {
            if seen.insert(folder)
                && let Some(chain) = self.chain_of_folder(folder)
            {
                crates.push((folder.clone(), chain));
            }
        }
        crates
    }

    fn names(&self) -> Vec<String> {
        let folders = self.programs.values().flatten();
        let names: BTreeSet<_> = self.programs.keys().chain(folders).collect();
        names.into_iter().cloned().collect()
    }
}
