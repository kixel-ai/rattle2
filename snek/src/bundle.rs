//! What `snek` brings along to any repository: the scripts and programs that prove and print a crate, the crates that every
//! repository can use, the runtimes of its bindings, and the pinned Rattle.
//!
//! They are part of the executable, so none can be of another version. What a step sees of them is among that step's inputs, so
//! its key has them. The checkout of this repository uses them the same way, after Cargo built `snek` with its own.

use crate::repo::write;
use anyhow::{Context, Result, ensure};
use snek::manifest::{Entry, Root};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod test;

/// Each file, by its path in the repository of `snek`, in order.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/bundle.rs"));

/// Our own files and folders that print a program, and run the interpreter.
pub const PRINTING: [&str; 5] = [
    "print.sh",
    "interpret.sh",
    "steps.py",
    "mirtext",
    "interpret",
];

/// The folder that has them in the repository of `snek`. A program's `sources.sha256` names them so in every repository.
const HOME: &str = "rattle";

/// The crates that those of any repository can use, by the folders that `deps` name: `record`, with which any other can print its
/// calls, and what the C functions of `snek ffi` need.
pub const CRATES: [&str; 5] = ["ffi_free", "ffi_parked", "ffi_runtime", "history", "record"];

/// The crate whose TypeScript all other packages of `snek js` import.
pub const JS_STD: &str = "js_std";

/// The folders of programs that no proof covers, whose names no crate can have.
const PROGRAMS: [&str; 4] = ["corpus/join", "interpret", "lines", "mirtext"];

/// The workspace of the runtimes that a repository gets from here.
const WORKSPACE: &str = "\
# Written by snek.
[workspace]
members = [\"snek-python\", \"snek-std\"]
resolver = \"3\"

[workspace.package]
edition = \"2024\"
publish = false

# They inherit these, which are for whoever edits them.
[workspace.lints.rust]
";

/// A file's path in the repository of `snek`, and what is in it.
type Bundled = (&'static str, &'static [u8]);

/// The path of each file.
#[cfg(test)]
pub fn names() -> impl Iterator<Item = &'static str> {
    FILES.iter().map(|it| it.0)
}

/// This file or those below this folder.
fn at(path: &str) -> Vec<Bundled> {
    let is_in = |file: &str| {
        let rest = file.strip_prefix(path);
        rest.is_some_and(|it| it.is_empty() || it.starts_with('/'))
    };
    FILES.iter().copied().filter(|it| is_in(it.0)).collect()
}

/// The same for one that is in `rattle/`, such as `print.sh`.
pub fn ours(name: &str) -> Vec<Bundled> {
    at(&format!("{HOME}/{name}"))
}

/// The text of a file.
pub fn text(path: &str) -> Result<&'static str> {
    let bytes = at(path).first().context("snek has no such file")?.1;
    Ok(str::from_utf8(bytes)?)
}

/// The files of the crate in this folder, by their paths there, if `snek` brings it.
pub fn crate_at(folder: &str) -> Option<Vec<Bundled>> {
    let prefix = format!("{HOME}/{folder}/");
    let inside = |(path, bytes): Bundled| Some((path.strip_prefix(&prefix)?, bytes));
    CRATES
        .contains(&folder)
        .then(|| ours(folder).into_iter().filter_map(inside).collect())
}

/// Adds the crates that some of these use, and that only `snek` has. A repository's own goes first, and so does one of another
/// repository that its root pins. But what `snek` brings uses nothing else than what it was proven with.
pub fn complete(root: &Root, entries: &mut Vec<(String, Entry)>) -> Result<()> {
    for (folder, _) in entries.iter() {
        ensure!(
            !PROGRAMS.iter().any(|it| Path::new(folder).starts_with(it)),
            "no crate can be in the folder `{folder}`, as snek has a program of that name"
        );
    }
    // One that is added may use another.
    let mut users = entries.clone();
    while let Some((folder, user)) = users.pop() {
        for dep in user.deps.iter().filter(|it| CRATES.contains(&it.as_str())) {
            let found = entries.iter().find(|it| it.0 == *dep);
            let is_other =
                found.is_some_and(|it| !it.1.is_brought) || root.external.contains_key(dep);
            ensure!(
                !user.is_brought || !is_other,
                "the `{folder}` of snek uses the `{dep}` of snek, and this repository has another: rename that, or have both"
            );
            if found.is_none() && !is_other {
                let added = (dep.clone(), entry(dep)?);
                users.push(added.clone());
                entries.push(added);
            }
        }
    }
    Ok(())
}

fn entry(folder: &str) -> Result<Entry> {
    let own = text(&format!("{HOME}/{folder}/snek.toml"))?;
    Ok(Entry {
        is_brought: true,
        ..toml::from_str(own)?
    })
}

/// Writes these to a folder, by their paths in the repository of `snek`, but for what is there already.
pub fn unpack(path: &str, to: &Path) -> Result<()> {
    for (file, bytes) in at(path) {
        put(&to.join(file), bytes)?;
    }
    Ok(())
}

fn put(path: &Path, bytes: &[u8]) -> Result<()> {
    // Cargo would build anew what has another time.
    if fs::read(path).is_ok_and(|it| it == bytes) {
        return Ok(());
    }
    write(path, bytes)
}

/// Writes the crate in this folder below another, and says where.
pub fn unpack_crate(folder: &str, to: &Path) -> Result<PathBuf> {
    let path = format!("{HOME}/{folder}");
    unpack(&path, to)?;
    Ok(to.join(path))
}

/// Writes [`JS_STD`] below this folder, and says where.
pub fn unpack_js_std(to: &Path) -> Result<PathBuf> {
    unpack_crate(JS_STD, to)
}

/// The folder of the runtime `snek-std` or `snek-python`: the repository's own, or the one that `snek` brings.
pub fn runtime(root: &Path, name: &str) -> Result<PathBuf> {
    let own = root.join(name);
    if own.join("Cargo.toml").exists() {
        return Ok(own);
    }
    let to = root.join(".tmp/snek/runtime");
    for it in ["snek-python", "snek-std"] {
        unpack(it, &to)?;
    }
    put(&to.join("Cargo.toml"), WORKSPACE.as_bytes())?;
    Ok(to.join(name))
}
