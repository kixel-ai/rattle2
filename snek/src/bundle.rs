//! What `snek` brings along to any repository: the scripts and programs that prove and print a crate, the crates that every
//! repository can use, and the pinned Rattle.
//!
//! They are part of the executable, so none can be of another version. What a step sees of them is among that step's inputs, so
//! its key has them. The checkout of this repository uses them the same way, after Cargo built `snek` with its own.

use crate::repo::write;
use anyhow::{Context, Result, ensure};
use snek::manifest::{Entry, Root, normalize_name};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod test;

/// Each file, by its path in the repository of `snek`, in order.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/bundle.rs"));

/// Our own folder with the program that runs the interpreter.
pub const INTERPRETING: &str = "interpret";

/// Our own files and folders that print a program, and run the interpreter.
pub const PRINTING: [&str; 2] = ["mirtext", INTERPRETING];

/// The folder that has them in the repository of `snek`. A program's `sources.sha256` names them so in every repository.
const HOME: &str = "rattle";

/// The crates that those of any repository can use, by the folders that `deps` name: `record`, with which any other can print its
/// calls, and what the functions of `snek ffi` need.
pub const CRATES: [&str; 12] = [
    "cpython",
    "cpython_glue",
    "cpython_raw",
    "cpython_values",
    "ffi_free",
    "ffi_parked",
    "ffi_runtime",
    "history",
    "jni_raw",
    "napi_raw",
    "napi_values",
    "record",
];

/// The folders of programs that no proof covers, whose names no crate can have.
const PROGRAMS: [&str; 4] = ["corpus/join", "interpret", "lines", "mirtext"];

/// A file's path in the repository of `snek`, and what is in it.
type Bundled = (&'static str, &'static [u8]);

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

/// Everything that can go into a bootstrap proof, including the scripts, pins and the plan that invokes the compiler.
pub fn bootstrap_key() -> snek::Digest {
    // On ARM64 the runner is packaged with mirtext. Include the scripts and
    // tooling used to rebuild it when the pinned helper is stale.
    let packaging = [
        "mirtext",
        "interpret",
        "interpret.sh",
        "hosted",
        "corpus/join",
        "steps.py",
    ]
    .into_iter()
    .filter(|_| !crate::is_native())
    .flat_map(ours);
    let files = bootstrap_files()
        .chain(packaging)
        .flat_map(|(name, bytes)| [name.as_bytes(), bytes]);
    let plan = include_bytes!("plan.rs").as_slice();
    snek::Digest::of_parts(files.chain([plan]))
}

fn bootstrap_files() -> impl Iterator<Item = Bundled> {
    FILES.iter().copied().filter(|(name, _)| {
        !name.starts_with("rattle/")
            || name.starts_with("rattle/snek")
            || name.starts_with("rattle/sha256/")
    })
}

/// Write a private checkout for the bootstrap. No crate or script comes from the calling repository.
pub fn bootstrap(to: &Path) -> Result<()> {
    for (file, bytes) in bootstrap_files() {
        put(&to.join(file), bytes)?;
    }
    // The root's file names these, which have to be there and hold nothing for the bootstrap.
    let root: snek_manifest::Root = toml::from_str(text("snek.toml")?)?;
    for skipped in &root.skipped {
        std::fs::create_dir_all(to.join(skipped))?;
    }
    Ok(())
}

/// The root's `snek.toml` of this `snek`, with the pins that another repository inherits.
pub fn pins() -> Result<snek_manifest::Root> {
    toml::from_str(text("snek.toml")?).context("the snek.toml in this snek")
}

/// The text of a file.
pub fn text(path: &str) -> Result<&'static str> {
    let bytes = at(path).first().context("snek has no such file")?.1;
    Ok(str::from_utf8(bytes)?)
}

/// The root's `snek.toml` of the repository of `snek`, whose pins hold where nobody has any.
pub fn root() -> Result<Root> {
    Ok(toml::from_str(text("snek.toml")?)?)
}

/// The `[rattle]` of that, for a repository without one. It names where our bundles are, which that repository's `mir-url` needn't have.
pub fn rattle() -> Result<toml::Table> {
    let mut ours: toml::Table = toml::from_str(text("snek.toml")?)?;
    let url = ours.remove("mir-url").context("ours has a mir-url")?;
    let rattle = ours.remove("rattle").context("ours has one")?;
    let mut rattle: toml::Table = rattle.try_into()?;
    rattle.entry("url").or_insert(url);
    Ok(rattle)
}

/// Whether a new crate of this name would hide or meet something that `snek` brings.
pub fn is_taken(name: &str) -> bool {
    CRATES.contains(&name) || PROGRAMS.iter().any(|it| it.split('/').next() == Some(name))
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
            !PROGRAMS.iter().any(|program| {
                let program = format!("rattle/{program}");
                folder == program.as_str() || folder.starts_with(&format!("{program}/"))
            }),
            "no crate can be in the folder `{folder}`, as snek has a program of that name"
        );
    }
    // One that is added may use another.
    let mut users = entries.clone();
    while let Some((folder, user)) = users.pop() {
        for dep in user
            .deps
            .iter()
            .chain(&user.program_deps)
            .filter(|it| CRATES.contains(&it.as_str()))
        {
            let found = entries
                .iter()
                .find(|it| normalize_name(&it.0).ok().as_deref() == Some(dep.as_str()));
            let is_other =
                found.is_some_and(|it| !it.1.is_brought) || root.external.contains_key(dep);
            ensure!(
                !user.is_brought || !is_other,
                "the `{folder}` of snek uses the `{dep}` of snek, and this repository has another: rename that, or have both"
            );
            if found.is_none() && !is_other {
                let added = (format!("{HOME}/{dep}"), entry(dep)?);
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
    let folder = folder.strip_prefix(&format!("{HOME}/")).unwrap_or(folder);
    let path = format!("{HOME}/{folder}");
    unpack(&path, to)?;
    Ok(to.join(path))
}
