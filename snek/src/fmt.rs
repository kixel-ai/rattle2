//! `snek fmt`: formats `.rt` files with Rattle's own `rattle_format`, and `.antt` files with `antt fmt`, both of the pinned bundle.
//!
//! Both rewrite files in place. So each gets a copy, and either all of these files get what it made of theirs or none does.
//!
//! AnTT breaks a line by the fixities of its operators, which it reads off the modules that a file imports. A crate has no project file
//! that says where those are, so the copy has one: the logic's libraries, and all crates as one library `Rattle`, in which each module has
//! the name that proofs import it by. AnTT refuses a file if it still can't find an operator.
//!
//! No proof covers any of this.

#[cfg(test)]
mod test;

use crate::chains::Crates;
use crate::external::{self, Externals};
use crate::repo::{self, Pins, Repo, output};
use crate::{bundle, cache, caches, json, toolchain, upstream};
use anyhow::{Context, Result, bail, ensure};
use clap::Args;
use serde::Serialize;
use snek::manifest::{Manifest, module_name};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode};

/// What the first line of each file says that `snek ffi` wrote, after the marker of a comment.
const WRITTEN: &str = "Written by `snek ffi`.";

/// The files of our own repository that rustfmt formats, as Rust shares them. nix/fmt.nix lists them too.
const SHARED: [&str; 3] = [
    "rattle/moq_auth/src/cases.rt",
    "rattle/moq_auth/src/leases.rt",
    "rattle/moq_mux_core/src/cases.rt",
];

/// The repository that has them.
const OURS: &str = "kixel-ai/snek";

/// The folders of a crate with proofs, and the module of each below the crate's own.
const PROOFS: [(&str, &str); 3] = [
    ("specs", "specs"),
    ("lemmas", "specs/Lemmas"),
    ("proofs", "crate/proofs"),
];

/// How many files one process gets, since the arguments of one are limited.
const BATCH: usize = 256;

#[derive(Args)]
pub struct Fmt {
    /// Files, folders or crates by name. Without any, the files that differ from where this branch left --base, committed or not
    #[arg(value_name = "PATH")]
    paths: Vec<String>,
    /// Write nothing, print what would change, and exit with 1 if anything would
    #[arg(long)]
    check: bool,
    /// The commit to compare with if no PATH is given
    #[arg(
        long,
        value_name = "COMMIT",
        default_value = "origin/main",
        conflicts_with = "paths"
    )]
    base: String,
    /// Print the files as JSON, and no diff
    #[arg(long)]
    json: bool,
}

/// What became of the files, by their paths in the repository. All others were as they should be.
#[derive(Debug, Default, Serialize)]
struct Done {
    ok: bool,
    /// Those that were formatted, or with --check those that would be. If any was refused, none was written.
    changed: Vec<String>,
    /// Those that no formatter may change, each with why.
    skipped: BTreeMap<String, &'static str>,
    /// Those that a formatter refused, each with what it said.
    refused: BTreeMap<String, String>,
}

pub fn run(words: &Fmt) -> Result<ExitCode> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let mut done = Done::default();
    let mut files = BTreeMap::new();
    for path in chosen(&repo, &manifest, words)? {
        let whole = repo.root.join(&path);
        ensure!(
            fs::symlink_metadata(&whole)?.is_file(),
            "{path} isn't a regular file"
        );
        let text = fs::read(&whole).with_context(|| format!("can't read {path}"))?;
        match skipped(&manifest, &repo, &path, &text) {
            Some(why) => drop(done.skipped.insert(path, why)),
            None => drop(files.insert(path, text)),
        }
    }

    let work = tempfile::tempdir()?;
    if !files.is_empty() {
        let tools = Tools::open(&repo, &manifest)?;
        let (proofs, sources): (BTreeMap<_, _>, _) =
            files.iter().partition(|it| it.0.ends_with(".antt"));
        let mut new = tools.sources(&sources, &work.path().join("rt"), &mut done.refused)?;
        if !proofs.is_empty() {
            let (manifest, externals) = external::resolve(manifest, &cache()?, &[])?;
            let crates = Crates {
                repo: &repo,
                manifest: &manifest,
                externals: &externals,
            };
            let folder = work.path().join("antt");
            new.extend(tools.proofs(&crates, &proofs, &folder, &mut done.refused)?);
        }
        new.retain(|path, text| files.get(path) != Some(text));
        done.changed = new.keys().cloned().collect();
        if words.check {
            if !words.json {
                print!("{}", diff(&files, &new, &work.path().join("diff"))?);
            }
        } else if done.refused.is_empty() {
            for (path, text) in &new {
                let old = files.get(path).context("it was read")?;
                replace(&repo.root.join(path), old, text)?;
            }
        }
    }
    done.ok = done.refused.is_empty() && (done.changed.is_empty() || !words.check);
    if words.json {
        println!("{}", json(&done)?);
    } else {
        done.say(words.check);
    }
    Ok(ExitCode::from(u8::from(!done.ok)))
}

impl Done {
    fn say(&self, is_check: bool) {
        for (path, why) in &self.skipped {
            eprintln!("skipped {path}: {why}");
        }
        for (path, why) in &self.refused {
            eprintln!("refused {path}: {why}");
        }
        let what = match (is_check, self.refused.is_empty()) {
            (true, _) => "not formatted",
            (false, true) => "formatted",
            // Not some of them, as what is left would look like all.
            (false, false) => "not written",
        };
        for path in &self.changed {
            eprintln!("{what} {path}");
        }
    }
}

/// Whether a formatter knows this file, by its name.
fn is_known(path: &str) -> bool {
    path.ends_with(".rt") || path.ends_with(".antt")
}

/// The files that this is about, by their paths in the repository.
fn chosen(repo: &Repo, manifest: &Manifest, words: &Fmt) -> Result<BTreeSet<String>> {
    if words.paths.is_empty() {
        return changed(repo, &words.base);
    }
    let mut all = BTreeSet::new();
    for word in &words.paths {
        let path = if !word.contains(std::path::is_separator) && manifest.folder(word).is_ok() {
            repo.path(manifest.folder(word)?)
        } else {
            let whole = fs::canonicalize(word)
                .with_context(|| format!("there is no crate, file or folder {word}"))?;
            let inside = whole.strip_prefix(&repo.root);
            let inside = inside.with_context(|| {
                format!("{word} isn't in the repository {}", repo.root.display())
            })?;
            slashed(inside)?
        };
        // Git takes no empty path.
        let below = if path.is_empty() { "." } else { &path };
        let mut found = repo.listed(below)?;
        found.retain(|it| is_known(it));
        ensure!(
            !found.is_empty(),
            "{word} is no .rt or .antt file that Git has or would add, and has none below it"
        );
        all.extend(found);
    }
    Ok(all)
}

/// A path in the repository as Git has it.
fn slashed(path: &Path) -> Result<String> {
    let parts = path.components().map(|it| match it {
        Component::Normal(it) => it.to_str().context("a path isn't UTF-8"),
        _ => bail!("{} isn't a path in the repository", path.display()),
    });
    Ok(parts.collect::<Result<Vec<_>>>()?.join("/"))
}

/// The files that aren't as they were where this branch left that commit, but for those that are gone. The repository may be a folder of
/// Git's own, so these are the paths in it, of only what is below it.
fn changed(repo: &Repo, base: &str) -> Result<BTreeSet<String>> {
    let git = |words: &[&str]| output(upstream::git(&repo.root).args(words));
    let left = git(&["merge-base", "--end-of-options", base, "HEAD"]).with_context(|| {
        format!(
            "can't find where this branch left {base}; name a PATH, or another commit with --base"
        )
    })?;
    let differs = git(&[
        "diff",
        "--name-only",
        "--relative",
        "--no-renames",
        "--no-ext-diff",
        "--diff-filter=d",
        "-z",
        left.trim(),
    ])?;
    let new = git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    let all = differs.split_terminator('\0').chain(new.split('\0'));
    Ok(all.filter(|it| is_known(it)).map(str::to_owned).collect())
}

/// The folder of the crate that this file is in, and its path there.
fn crate_of<'a>(manifest: &Manifest, repo: &Repo, path: &'a str) -> Option<(&'a str, &'a str)> {
    let inside = repo.inside(path)?;
    let mut ends = inside.rmatch_indices('/').map(|it| it.0);
    let end = ends.find(|it| inside.get(..*it).is_some_and(|it| manifest.has(it)))?;
    let (folder, rest) = inside.split_at_checked(end)?;
    Some((folder, rest.strip_prefix('/')?))
}

/// Why no formatter may change this file, if none may.
fn skipped(manifest: &Manifest, repo: &Repo, path: &str, text: &[u8]) -> Option<&'static str> {
    let is_written = ["// ", "-- "].iter().any(|it| {
        text.strip_prefix(it.as_bytes())
            .is_some_and(|it| it.starts_with(WRITTEN.as_bytes()))
    });
    let is_generated =
        || crate_of(manifest, repo, path).is_some_and(|it| manifest.generated(it.0).is_some());
    if is_written || is_generated() {
        return Some("`snek ffi` writes it");
    }
    let is_ours = manifest.root().repository.as_deref() == Some(OURS);
    (is_ours && SHARED.contains(&path)).then_some("rustfmt formats it, as Rust shares it")
}

/// The formatters of the pinned bundle, and the libraries that proofs import.
struct Tools {
    pins: Pins,
    logic: Vec<String>,
}

type Texts<'a> = BTreeMap<&'a String, &'a Vec<u8>>;

impl Tools {
    fn open(repo: &Repo, manifest: &Manifest) -> Result<Self> {
        let pins = Repo::pins(manifest.root(), &caches()?)?;
        let store = crate::Store::open(&cache()?, std::time::SystemTime::now())?;
        store.toolchain(&pins.commit)?;
        ensure!(
            toolchain::is_here(&pins),
            "the pinned Rattle isn't here; run `snek toolchain`"
        );
        for tool in ["rattle_format", "antt"] {
            let path = pins.stdlib.join(tool);
            ensure!(
                path.is_file(),
                "the pinned bundle {} has no {tool}, as it is older than `snek fmt`",
                pins.stdlib.display()
            );
            repo::ensure_host_arch(tool, &path)?;
        }
        toolchain::verify_files(&pins, &pins.stdlib, Some(&repo.seen()))?;
        let logic = repo::logic(&pins)?.linux;
        Ok(Tools { pins, logic })
    }

    /// What `rattle_format` makes of these files, but for those that it refuses.
    fn sources(
        &self,
        files: &Texts<'_>,
        folder: &Path,
        refused: &mut BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, Vec<u8>>> {
        let mut staged = BTreeMap::new();
        for (path, text) in files {
            put(&folder.join(path), text)?;
            // No option can start like this.
            staged.insert(format!("./{path}"), (*path).clone());
        }
        let command = || Command::new(self.pins.stdlib.join("rattle_format"));
        format(command, folder, staged, refused)
    }

    /// What `antt fmt` makes of these files, but for those that it refuses.
    fn proofs(
        &self,
        crates: &Crates<'_>,
        files: &Texts<'_>,
        folder: &Path,
        refused: &mut BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, Vec<u8>>> {
        let mut project = Project::new(folder, &self.pins.stdlib.join("logic"), &self.logic)?;
        let library = self.pins.checkout.join("rattle/library");
        for (name, _) in rattle_ir::stdlib::LIBRARY {
            let mut files = Vec::new();
            for (part, _) in PROOFS {
                pinned(&library.join(name), part, &mut files)?;
            }
            project.add_files(name, files)?;
        }
        // Those that these files are in, and all that they use.
        let (mut wanted, mut staged) = (BTreeSet::new(), BTreeMap::new());
        for path in files.keys() {
            let found = crate_of(crates.manifest, crates.repo, path)
                .and_then(|it| Some((it.0, module(&module_name(it.0), it.1)?)));
            let Some((krate, module)) = found else {
                let why = "it isn't in the specs/, lemmas/ or proofs/ of a crate with a snek.toml, so nothing says how its operators bind";
                refused.insert((*path).clone(), why.to_owned());
                continue;
            };
            let chain = crates.manifest.chain(krate);
            wanted.extend(chain.with_context(|| format!("{krate} has no snek.toml"))?);
            staged.insert(module, (*path).clone());
        }
        for krate in &wanted {
            project.add(crates.repo, crates.externals, krate)?;
        }
        // These are what was read before, also if an edit came since.
        for (module, path) in &staged {
            let text = files.get(path).context("it was read")?;
            put(&project.root.join(module), text)?;
        }
        project.close()?;
        let command = || {
            let mut command = Command::new(self.pins.stdlib.join("antt"));
            command.arg("fmt");
            command
        };
        format(command, &project.root, staged, refused)
    }
}

/// Runs a formatter on these files in this folder, each of which has the path in the repository beside it. Gives what is there then, but
/// for those that it refused.
fn format(
    command: impl Fn() -> Command,
    folder: &Path,
    staged: BTreeMap<String, String>,
    refused: &mut BTreeMap<String, String>,
) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut new = BTreeMap::new();
    let all: Vec<_> = staged.iter().collect();
    for batch in all.chunks(BATCH) {
        let mut command = command();
        command.env_clear().current_dir(folder);
        let done = command.args(batch.iter().map(|it| it.0)).output();
        let done = done.with_context(|| format!("can't start {command:?}"))?;
        let said = String::from_utf8_lossy(&done.stderr);
        let found = refusals(&said, batch);
        ensure!(
            done.status.success() == found.is_empty()
                // AnTT ends with 3 if a file is nested too deep. It does so too if it ran out of memory, but then it is AnTT itself
                // that says so, and the files after that are as they were.
                && (matches!(done.status.code(), Some(1 | 3)) || found.is_empty())
                && !said.lines().any(|it| it.starts_with("antt: ")),
            "{:?} ended with {}: {}",
            command.get_program(),
            done.status,
            said.trim()
        );
        for (at, path) in batch {
            match found.get(at.as_str()) {
                Some(why) => drop(refused.insert((*path).clone(), why.clone())),
                None => drop(new.insert((*path).clone(), fs::read(folder.join(at))?)),
            }
        }
    }
    Ok(new)
}

/// What a formatter said of the files of this batch that it refused. Each starts a line with the file's path, after `error: ` or nothing,
/// and may go on with the line and column, which stay in the reason.
fn refusals<'a>(said: &str, batch: &[(&'a String, &String)]) -> BTreeMap<&'a str, String> {
    let mut found = BTreeMap::<&str, String>::new();
    let mut last = None;
    for line in said.lines() {
        let start = line.strip_prefix("error: ").unwrap_or(line);
        let of = batch.iter().find_map(|(at, _)| {
            let rest = start.strip_prefix(at.as_str())?.strip_prefix(':')?;
            let why = rest.strip_prefix(' ').or_else(|| placed(rest))?;
            Some((at.as_str(), why))
        });
        match (of, last) {
            (Some((at, why)), _) => {
                last = Some(at);
                let why = why.strip_prefix("not formatted: ").unwrap_or(why);
                found.insert(at, why.to_owned());
            }
            (None, Some(at)) => {
                let text = found.entry(at).or_default();
                text.push('\n');
                text.push_str(line);
            }
            (None, None) => {}
        }
    }
    found
}

/// This text, if it starts with `LINE:COL: `.
fn placed(text: &str) -> Option<&str> {
    let (place, _) = text.split_once(": ")?;
    let (line, column) = place.split_once(':')?;
    let is_number = |it: &str| it.parse::<u32>().is_ok();
    (is_number(line) && is_number(column)).then_some(text)
}

/// The file of a module of this crate in the library `Rattle`, for a file at this path in the crate's folder.
fn module(krate: &str, path: &str) -> Option<String> {
    PROOFS.iter().find_map(|(folder, below)| {
        let inside = path.strip_prefix(folder)?.strip_prefix('/')?;
        // The root of a folder is the module that has the others.
        Some(match inside {
            "Lib.antt" => format!("{krate}/{below}.antt"),
            _ => format!("{krate}/{below}/{inside}"),
        })
    })
}

/// A project for AnTT, in a folder of its own.
struct Project {
    /// The sources of the library with all crates.
    root: PathBuf,
    crates: BTreeSet<String>,
}

impl Project {
    /// Mounts these libraries of the bundle, each of which may import those before it.
    fn new(folder: &Path, logic: &Path, names: &[String]) -> Result<Self> {
        let mut mounts = BTreeMap::new();
        for name in names {
            let own = folder.join("logic").join(name);
            library(&own, name, &logic.join(name).join("src"), &mounts)?;
            mounts.insert(name.clone(), own);
        }
        let own = folder.join("Rattle");
        let root = own.join("src");
        library(&own, "Rattle", &root, &mounts)?;
        Ok(Project {
            root,
            crates: BTreeSet::new(),
        })
    }

    /// Adds the crate of the repository, of another one or of `snek` that this folder stands for.
    fn add(&mut self, repo: &Repo, externals: &Externals, folder: &str) -> Result<()> {
        let name = module_name(folder);
        if let Some(place) = externals.place(folder) {
            return self.add_folder(&name, place);
        }
        let own = repo.folder(folder);
        match bundle::crate_at(folder.strip_prefix("rattle/").unwrap_or(folder)) {
            Some(files) if !own.join("snek.toml").exists() => {
                let files = files
                    .into_iter()
                    .map(|(path, text)| (path.to_owned(), text.to_vec()));
                self.add_files(&name, files)
            }
            _ => self.add_folder(&name, &own),
        }
    }

    fn add_folder(&mut self, name: &str, folder: &Path) -> Result<()> {
        let mut files = Vec::new();
        for (part, _) in PROOFS {
            if folder.join(part).is_dir() {
                repo::walk(folder, part, &mut |path, whole| {
                    if path.ends_with(".antt") {
                        files.push((path.to_owned(), fs::read(whole)?));
                    }
                    Ok(())
                })?;
            }
        }
        self.add_files(name, files)
    }

    fn add_files(
        &mut self,
        name: &str,
        files: impl IntoIterator<Item = (String, Vec<u8>)>,
    ) -> Result<()> {
        ensure!(
            self.crates.insert(name.to_owned()),
            "two crates have the name {name}"
        );
        for (path, text) in files {
            if let Some(module) = module(name, &path) {
                put(&self.root.join(module), &text)?;
            }
        }
        Ok(())
    }

    /// Writes the modules that lead to those of the crates.
    fn close(&self) -> Result<()> {
        // A crate's name may be a word of AnTT, such as `record`.
        let list = |names: Vec<&str>| {
            let lines = names.iter().map(|it| format!("pub mod «{it}»\n"));
            lines.collect::<String>()
        };
        for name in &self.crates {
            let own = self.root.join(name);
            let mut below = Vec::new();
            if own.join("specs.antt").exists() {
                below.push("specs");
            }
            if own.join("crate/proofs.antt").exists() {
                below.push("crate");
                put(&own.join("crate.antt"), list(vec!["proofs"]).as_bytes())?;
            }
            put(&own.with_extension("antt"), list(below).as_bytes())?;
        }
        let all = self.crates.iter().map(String::as_str).collect();
        put(&self.root.join("Lib.antt"), list(all).as_bytes())
    }
}

/// Writes the project file of a library.
fn library(
    folder: &Path,
    name: &str,
    sources: &Path,
    mounts: &BTreeMap<String, PathBuf>,
) -> Result<()> {
    let project = serde_json::json!({
        "name": name,
        "src": sources,
        "mounts": mounts,
        "native-extensions": ["nat", "char", "string"],
    });
    put(
        &folder.join("antt-project.json"),
        json(&project)?.as_bytes(),
    )
}

/// Reads the proofs of the pinned source below this path. Some are links to others there, unlike those that a repository may have.
fn pinned(root: &Path, path: &str, to: &mut Vec<(String, Vec<u8>)>) -> Result<()> {
    let whole = root.join(path);
    if whole.is_dir() {
        for entry in fs::read_dir(whole)? {
            let name = entry?.file_name();
            let name = name.to_str().context("a name in Rattle isn't UTF-8")?;
            pinned(root, &format!("{path}/{name}"), to)?;
        }
    } else if path.ends_with(".antt") {
        to.push((path.to_owned(), fs::read(whole)?));
    }
    Ok(())
}

fn put(path: &Path, text: &[u8]) -> Result<()> {
    fs::create_dir_all(path.parent().context("a file has a folder")?)?;
    fs::write(path, text).with_context(|| format!("can't write {}", path.display()))
}

/// Gives a file its new text, unless someone else changed it after it was read.
fn replace(path: &Path, old: &[u8], new: &[u8]) -> Result<()> {
    ensure!(
        fs::read(path)? == old,
        "{} changed while it was formatted",
        path.display()
    );
    let mode = fs::metadata(path)?.permissions();
    repo::place(path, |file| {
        file.write_all(new)?;
        Ok(file.as_file().set_permissions(mode.clone())?)
    })
}

/// What Git says of the difference, with few lines around each.
fn diff(
    old: &BTreeMap<String, Vec<u8>>,
    new: &BTreeMap<String, Vec<u8>>,
    folder: &Path,
) -> Result<String> {
    if new.is_empty() {
        return Ok(String::new());
    }
    for (path, text) in new {
        put(
            &folder.join("a").join(path),
            old.get(path).context("it was read")?,
        )?;
        put(&folder.join("b").join(path), text)?;
    }
    let mut git = upstream::git(folder);
    git.args([
        "-c",
        "core.autocrlf=false",
        "diff",
        "--no-index",
        "--no-ext-diff",
    ]);
    git.args([
        "--no-textconv",
        "--no-color",
        "--text",
        "-U1",
        "--no-prefix",
        "a",
        "b",
    ]);
    let done = git.output().context("can't start git")?;
    // It says so if there is a difference.
    ensure!(
        done.status.code() == Some(1),
        "git diff failed: {}",
        String::from_utf8_lossy(&done.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}
