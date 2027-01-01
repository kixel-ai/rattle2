//! `snek lookup`: finds what the libraries of the pinned Rattle have, by name or conclusion, and says how to import it.
//!
//! It reads their sources, and not what AnTT made of them. An import is only printed if every module on its path is `pub`, or
//! if a module that is passes the name on.

mod antt;
mod contracts;
mod goal;
#[cfg(test)]
mod test;

use crate::external::{self, Externals};
use crate::repo::{self, PARTS, Repo};
use crate::{bundle, caches, glue, json, toolchain};
use anyhow::{Context, Result, ensure};
use clap::Args;
use contracts::Contract;
use serde::Serialize;
use snek::manifest::{Manifest, module_name};
use snek_manifest::is_rattle_part;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// How many lines of a signature or a contract are printed.
const LINES: usize = 12;

/// The rank of what has some word only in its text.
const IN_TEXT: usize = 3;

/// What the paths of files start with that only `snek` has, as they are nowhere on the disk.
const BUNDLED: &str = "bundled-with-snek";

#[derive(Args)]
pub struct Lookup {
    /// Match all words, ignoring case and treating `-` and `_` alike. Names rank before modules, then text.
    /// In word-only searches, text matches appear only if nothing else fits
    #[arg(value_name = "WORD", required_unless_present_any = ["rulesets", "goal", "conclusion"])]
    words: Vec<String>,
    /// List importable rulesets with their full bodies. Optionally filter by WORDs
    #[arg(long)]
    rulesets: bool,
    /// Also search this crate and all that it uses. It fetches nothing
    #[arg(long = "crate", value_name = "CRATE", conflicts_with = "workspace")]
    crate_name: Option<String>,
    /// Also search all crates of this repository and all that they use. It fetches nothing
    #[arg(long, conflicts_with = "crate_name")]
    workspace: bool,
    /// Suggest lemmas for one ⊢, |- or Rattle goal block. Use - for stdin. AnTT must check each candidate
    #[arg(long, value_name = "TEXT|-", conflicts_with_all = ["rulesets", "conclusion"])]
    goal: Option<String>,
    /// Suggest lemmas by conclusion, ignoring binder names. WORDs filter candidates
    #[arg(long, value_name = "PATTERN", conflicts_with = "rulesets")]
    conclusion: Option<String>,
    /// Print at most this many of each kind (default: 10 each, or all with --rulesets)
    #[arg(long, value_name = "COUNT")]
    limit: Option<usize>,
    /// Print everything as JSON
    #[arg(long)]
    json: bool,
}

/// Something with a name that a proof can import.
#[derive(Debug, Serialize)]
struct Lemma {
    /// The line to paste.
    import: String,
    signature: String,
    /// The sections around it, whose parameters it takes before its own.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    sections: Vec<String>,
    /// Its file, below one of [`Folders`].
    file: String,
    line: usize,
    /// The crate that has it, if that isn't in a library that all proofs get.
    #[serde(rename = "crate", skip_serializing_if = "Option::is_none")]
    crate_name: Option<String>,
}

/// Where the files are, whose paths start with one of these names.
#[derive(Debug, Serialize)]
struct Folders {
    /// The libraries of lemmas that all proofs get, of the pinned bundle.
    logic: PathBuf,
    /// The crates of Rattle's own library, of its pinned source.
    library: PathBuf,
    /// The repository, whose files have no name before them.
    #[serde(skip)]
    root: PathBuf,
}

impl Folders {
    fn shown(&self, file: &Path) -> String {
        let folders = [("logic", &self.logic), ("library", &self.library)];
        let inside = folders
            .iter()
            .find_map(|(name, folder)| Some(Path::new(name).join(file.strip_prefix(folder).ok()?)));
        let inside = inside.or_else(|| Some(file.strip_prefix(&self.root).ok()?.to_owned()));
        inside
            .unwrap_or_else(|| file.to_path_buf())
            .display()
            .to_string()
    }
}

/// A crate of the repository, or one that those use.
struct Scoped {
    name: String,
    /// Where its files are, or what stands for that if only `snek` has them.
    folder: PathBuf,
    /// What Rattle sees of it, by the paths there.
    files: BTreeMap<String, Vec<u8>>,
}

/// The crates that `--crate` or `--workspace` adds. Nothing is fetched.
fn scoped(repo: &Repo, cache: &Path, query: &Lookup) -> Result<Vec<Scoped>> {
    let manifest = repo.manifest()?;
    let mut roots: Vec<String> = match &query.crate_name {
        Some(name) => vec![manifest.folder(name)?.to_owned()],
        None if query.workspace => manifest.crates().map(str::to_owned).collect(),
        None => return Ok(Vec::new()),
    };
    // What an earlier run left of these on the disk may be of an older MIR.
    let chains: Vec<_> = roots
        .iter()
        .filter_map(|it| manifest.declared(it))
        .collect();
    let chained: BTreeSet<_> = chains.iter().flatten().map(String::as_str).collect();
    let failed = glue::try_write(repo, &manifest, &glue::among(&manifest, chained));
    for (folder, why) in &failed {
        ensure!(query.workspace, "{why}");
        eprintln!("lookup leaves out {}: {why}", repo.path(folder));
    }
    roots.retain(|it| !failed.contains_key(it));
    let (manifest, externals) = external::resolve_cached(manifest, cache, &roots)?;
    let mut selected = BTreeSet::new();
    for root in &roots {
        let chain = manifest.chain(root);
        selected.extend(chain.with_context(|| format!("there is no crate {root}"))?);
    }
    let selected = selected.iter().filter(|it| !failed.contains_key(*it));
    selected
        .map(|it| {
            let (folder, files) = sources(repo, &manifest, &externals, it)?;
            Ok(Scoped {
                name: module_name(it),
                folder,
                files,
            })
        })
        .collect()
}

/// Where a crate is, and what Rattle sees of it.
fn sources(
    repo: &Repo,
    manifest: &Manifest,
    externals: &Externals,
    crate_folder: &str,
) -> Result<(PathBuf, BTreeMap<String, Vec<u8>>)> {
    if let Some(place) = externals.place(crate_folder) {
        return Ok((place.to_owned(), externals.files(crate_folder)?));
    }
    if let Some(written) = repo.written(crate_folder) {
        let files = written.iter();
        let files = files.map(|(path, text)| (path.clone(), text.clone().into_bytes()));
        return Ok((repo.glue(crate_folder), files.collect()));
    }
    let folder = repo.folder(crate_folder);
    let mut files = BTreeMap::new();
    // Before the disk, where a folder of that name without a snek.toml is no crate.
    if manifest.is_brought(crate_folder) {
        let name = crate_folder.strip_prefix("rattle/").unwrap_or(crate_folder);
        let own = bundle::crate_at(name).with_context(|| format!("snek has no {name}"))?;
        let own = own.into_iter().filter(|it| is_rattle_part(it.0));
        files.extend(own.map(|(path, bytes)| (path.to_owned(), bytes.to_vec())));
        return Ok((Path::new(BUNDLED).join(name), files));
    }
    for part in PARTS {
        if fs::symlink_metadata(folder.join(part)).is_err() {
            continue;
        }
        repo::walk(&folder, part, &mut |path, whole| {
            if is_rattle_part(path) {
                files.insert(path.to_owned(), fs::read(whole)?);
            }
            Ok(())
        })?;
    }
    Ok((folder, files))
}

#[derive(Debug, Serialize)]
struct Found {
    schema_version: u32,
    advisory: bool,
    folders: Folders,
    lemmas: Vec<Lemma>,
    contracts: Vec<Contract>,
    /// How many of each fit, with those that aren't here.
    total: (usize, usize),
}

/// How well something fits, best first, or nothing if some word is nowhere in it.
fn rank(words: &[String], name: &str, place: &str, text: &str) -> Option<(usize, usize)> {
    let (name, whole) = (plain(name), words.join("-"));
    let mut seen = name.clone();
    let has_all = |seen: &str| words.iter().all(|it| seen.contains(it.as_str()));
    let rank = if name == whole {
        0
    } else if has_all(&seen) {
        1
    } else {
        seen.push(' ');
        seen.push_str(&plain(place));
        if has_all(&seen) {
            2
        } else {
            seen.push(' ');
            seen.push_str(&plain(text));
            if !has_all(&seen) {
                return None;
            }
            IN_TEXT
        }
    };
    Some((rank, name.chars().count()))
}

fn plain(text: &str) -> String {
    text.to_lowercase().replace('_', "-")
}

/// The first of those that fit best, and how many fit.
fn best<K: Ord, T>(mut found: Vec<((usize, usize), K, T)>, limit: usize) -> (Vec<T>, usize) {
    found.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    let total = found.len();
    let first = found.into_iter().take(limit).map(|it| it.2).collect();
    (first, total)
}

/// The crates of Rattle's own library in this folder that a crate can use, which are those that are proved in the other one.
fn crates(folder: &Path, proved: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).with_context(|| format!("can't read {}", folder.display()))? {
        let path = entry?.path();
        if let Some(name) = path.file_name().and_then(OsStr::to_str)
            && proved.join(format!("{name}.rti")).is_file()
        {
            found.push((name.to_owned(), path));
        }
    }
    found.sort();
    ensure!(!found.is_empty(), "{} has no crate", folder.display());
    Ok(found)
}

fn find(
    folders: Folders,
    proved: &Path,
    logic: &[String],
    query: &Lookup,
    conclusion: Option<&goal::Conclusion>,
    scoped: &[Scoped],
) -> Result<Found> {
    let words: Vec<String> = query
        .words
        .iter()
        .flat_map(|it| it.split_whitespace())
        .map(plain)
        .collect();
    ensure!(
        query.rulesets || conclusion.is_some() || !words.is_empty(),
        "say what to look for"
    );
    let crates = crates(&folders.library, proved)?;

    let mut index = antt::Index::default();
    // Proofs get just these, from there.
    for name in logic {
        index.add(name, &folders.logic.join(name).join("src"))?;
    }
    for (name, folder) in &crates {
        let specs = folder.join("specs");
        if specs.is_dir() {
            index.add(&format!("Rattle.{name}.specs"), &specs)?;
        }
    }
    for it in scoped {
        index.add_crate(&it.name, &it.folder, &it.files)?;
    }
    let mut lemmas = Vec::new();
    for (module, it) in index.importable() {
        if (query.rulesets && it.kind != antt::Kind::Ruleset)
            || (conclusion.is_some() && it.kind != antt::Kind::Signature)
        {
            continue;
        }
        if let Some(mut rank) = rank(&words, &it.name, module, &it.text) {
            if let Some(pattern) = conclusion {
                let Some(score) = pattern.rank(it) else {
                    continue;
                };
                rank = (score, 0);
            }
            let lemma = Lemma {
                import: format!("from {module} use {}", it.name),
                signature: it.text.clone(),
                sections: it.sections.clone(),
                file: folders.shown(&it.file),
                line: it.line,
                crate_name: it.crate_name.clone(),
            };
            lemmas.push((rank, (module, &it.name, &it.file, it.line), lemma));
        }
    }

    let mut contracts = Vec::new();
    if !query.rulesets && conclusion.is_none() {
        let mut all = Vec::new();
        for (name, folder) in &crates {
            all.append(&mut contracts::read(name, &folder.join("src"))?);
        }
        for it in scoped {
            all.append(&mut contracts::of_crate(&it.name, &it.folder, &it.files)?);
        }
        for mut it in all {
            let place = format!("{} {}", it.module, it.owner.as_deref().unwrap_or_default());
            if let Some(rank) = rank(&words, &it.name, &place, &it.text) {
                it.file = folders.shown(Path::new(&it.file));
                contracts.push((rank, place, it));
            }
        }
        // What has the words only in its text is for when nothing else has them.
        let ranks = lemmas.iter().map(|it| it.0.0);
        let mut ranks = ranks.chain(contracts.iter().map(|it| it.0.0));
        if ranks.any(|it| it < IN_TEXT) {
            lemmas.retain(|it| it.0.0 < IN_TEXT);
            contracts.retain(|it| it.0.0 < IN_TEXT);
        }
    }
    let limit = query
        .limit
        .unwrap_or(if query.rulesets { usize::MAX } else { 10 });
    let (lemmas, of_lemmas) = best(lemmas, limit);
    let (contracts, of_contracts) = best(contracts, limit);
    Ok(Found {
        schema_version: 1,
        advisory: conclusion.is_some(),
        folders,
        lemmas,
        contracts,
        total: (of_lemmas, of_contracts),
    })
}

fn indented(text: &mut String, block: &str, lines: usize) {
    for line in block.lines().take(lines) {
        text.push_str("    ");
        text.push_str(line);
        text.push('\n');
    }
    let more = block.lines().count().saturating_sub(lines);
    if more > 0 {
        text.push_str(&format!("    … and {more} more lines\n"));
    }
}

impl Found {
    fn text(&self, rulesets: bool) -> String {
        let mut text = format!(
            "logic is {}\nlibrary is {}\n",
            self.folders.logic.display(),
            self.folders.library.display()
        );
        if self.advisory {
            text.push_str("Advisory candidates only. Check each application with AnTT.\n");
        }
        for it in &self.lemmas {
            text.push_str(&format!("\n{}\n", it.import));
            if let Some(crate_name) = &it.crate_name {
                text.push_str(&format!("    -- crate: {crate_name}\n"));
            }
            for section in &it.sections {
                text.push_str(&format!("    -- first takes what this does: {section}\n"));
            }
            indented(
                &mut text,
                &it.signature,
                if rulesets { usize::MAX } else { LINES },
            );
            text.push_str(&format!("    -- {}:{}\n", it.file, it.line));
        }
        for it in &self.contracts {
            let owner = it.owner.as_ref().map(|it| format!(", {it}"));
            text.push_str(&format!("\n{}{}\n", it.module, owner.unwrap_or_default()));
            if let Some(crate_name) = &it.crate_name {
                text.push_str(&format!("    -- crate: {crate_name}\n"));
            }
            indented(&mut text, &it.text, LINES);
            text.push_str(&format!("    -- {}:{}\n", it.file, it.line));
        }
        text.push_str(&format!("\n{} of {} ", self.lemmas.len(), self.total.0));
        if rulesets {
            text.push_str("rulesets");
        } else {
            text.push_str(&format!(
                "lemmas and specs, {} of {} contracts",
                self.contracts.len(),
                self.total.1
            ));
        }
        let is_cut = (self.lemmas.len(), self.contracts.len()) != self.total;
        text.push_str(if is_cut {
            ". More words or --limit give others\n"
        } else {
            "\n"
        });
        text
    }
}

pub fn run(it: &Lookup) -> Result<ExitCode> {
    let pattern = goal::Conclusion::query(it, std::io::stdin().lock())?;
    let repo = Repo::find()?;
    let root = repo.settings()?;
    let pins = Repo::pins(&root, &caches()?)?;
    let store = crate::Store::open(&crate::cache()?, std::time::SystemTime::now())?;
    store.toolchain(&pins.commit)?;
    ensure!(
        toolchain::is_here(&pins),
        "the pinned Rattle isn't here; run `snek toolchain`"
    );
    let logic = repo::logic(&pins)?.crates;
    let scoped = scoped(&repo, &caches()?.join("snek"), it)?;
    let folders = Folders {
        logic: pins.stdlib.join("logic"),
        library: pins.checkout.join("rattle/library"),
        root: repo.root.clone(),
    };
    let found = find(
        folders,
        &pins.stdlib.join("crates"),
        &logic,
        it,
        pattern.as_ref(),
        &scoped,
    )?;
    if it.json {
        println!("{}", json(&found)?);
    } else {
        print!("{}", found.text(it.rulesets));
    }
    Ok(ExitCode::from(u8::from(found.total == (0, 0))))
}

/// Recover a declaration when AnTT points inside its body without naming it.
/// Imports and module headers have no enclosing theorem.
pub(crate) fn declaration(file: &str, source: &str, line: usize) -> Option<String> {
    if file.ends_with(".rt") {
        return source
            .lines()
            .take(line)
            .filter_map(contracts::function)
            .last()
            .map(str::to_owned);
    }
    if !file.ends_with(".antt") {
        return None;
    }
    antt::declaration(source, line)
}
