//! `snek rs inspect`: where a port's Rust spends its instructions through LLVM, by the lines of Rattle that it was made of.
//!
//! `swole` profiles a benchmark. `mir2rs` wrote beside the Rust which statement of MIR each line is from, and a compiler
//! that marks its MIR (`rattle/lines`) says where that statement is written.

use super::bench::{Swole, fetch_mir, harness, targets};
use crate::Host;
use crate::measure::go;
use crate::repo::{Repo, Tree, output};
use crate::upstream;
use anyhow::{Context, Result, ensure};
use clap::Args;
use mir2rs::Map;
use snek::Digest;
use snek::bench::paired;
use snek::manifest::name_of;
use snek::plan::{Kind, Mode, Plan};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
mod test;

#[derive(Args)]
pub struct Inspect {
    /// All that have `[[rs.benches]]` in their snek.toml, without one
    #[arg(value_name = "CRATE")]
    crates: Vec<String>,
    /// Only the benchmarks whose names have this in them, such as `slab[160]`. Give it again for more
    #[arg(long, value_name = "NAME")]
    bench: Vec<String>,
    /// Show what changed since this commit instead
    #[arg(long, value_name = "COMMIT")]
    base: Option<String>,
}

pub fn run(words: &Inspect) -> Result<()> {
    let host = Host::open()?;
    let (targets, _) = targets(&host.manifest, &words.crates)?;
    if words.base.is_some() {
        for ((package, _), crates) in &targets {
            ensure!(
                host.manifest.sources(harness(crates)?)?.is_none(),
                "no --base for {package}: swole builds a base in a checkout that it makes, which lacks the originals that {package} \
                 is built with. `snek rs bench --base` compares the two commits"
            );
        }
    }
    let tree = words.base.as_ref().map(|it| {
        let tree = Tree::of(&host.repo, Tree::commit(&host.repo, it)?)?;
        fetch_mir(&tree.repo()).with_context(|| format!("can't build {}", tree.commit))?;
        anyhow::Ok(tree)
    });
    let tree = tree.transpose()?;
    let commit = tree.as_ref().map(|it| it.commit.as_str());
    let mut head = Side::new(host.repo.root.clone(), Host::open()?)?;
    let mut base = None;
    let mut is_any = false;
    for ((package, target), crates) in targets {
        upstream::prepare(&host.repo.root, &host.manifest, harness(&crates)?)?;
        let swole = Swole::new(&host.repo.root, package, target, false)?;
        for (name, it) in crates {
            let ports = paired(&swole.names, &it.compared(name, false))
                .with_context(|| format!("the benches of {name}, in {package}"))?;
            for [port, _] in ports {
                if !words.bench.is_empty() && !words.bench.iter().any(|it| port.contains(it)) {
                    continue;
                }
                let text = swole.inspect(&port, commit)?;
                if base.is_none()
                    && let Some(tree) = &tree
                {
                    base = Some(at_base(&host.repo, tree)?);
                }
                head.load(&text)?;
                if let Some(base) = &mut base {
                    base.load(&text)?;
                }
                print!(
                    "{}",
                    beside(&text, &head.lines, base.as_ref().map(|it| &it.lines))
                );
                is_any = true;
            }
        }
    }
    ensure!(is_any, "no port's benchmark has any of these names");
    Ok(())
}

/// One build whose instructions swole shows.
struct Side {
    /// The checkout that it was built in.
    root: PathBuf,
    /// What compiles the sources behind it.
    host: Host,
    /// Rattle's own checkout, with its library.
    rattle: PathBuf,
    lines: Lines,
}

/// Where the lines of generated Rust are from.
#[derive(Default)]
struct Lines {
    /// Of each file, by the path that swole gives it, its crate's folder, and its map. `None` if it has no map.
    maps: BTreeMap<String, Option<(String, Map)>>,
    /// Of each crate's program, by the crate's folder.
    places: BTreeMap<String, Places>,
}

/// For each function in MIR, where each of its statements is written, as [`mir2rs::marks`] counts them.
type Places = BTreeMap<String, Vec<Option<Place>>>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Place {
    /// The file on this host.
    file: PathBuf,
    /// What to call it: its path in our checkout or in Rattle's.
    name: String,
    line: usize,
}

impl Side {
    fn new(root: PathBuf, host: Host) -> Result<Self> {
        let pins = Repo::pins(host.manifest.root(), &crate::caches()?)?;
        Ok(Side {
            root,
            host,
            rattle: pins.checkout.join("rattle"),
            lines: Lines::default(),
        })
    }

    /// Reads what there is to know of each file that this text names.
    fn load(&mut self, text: &str) -> Result<()> {
        for line in text.lines() {
            let mut rest = line;
            while let Some((_, path, _, after)) = next_line(rest) {
                rest = after;
                // The other build can have the file in another folder.
                if self.lines.maps.contains_key(path) || !self.root.join(path).exists() {
                    continue;
                }
                let map = self.map(path)?;
                if let Some((folder, _)) = &map
                    && !self.lines.places.contains_key(folder)
                {
                    let places = places(&self.host, folder, &self.rattle)?;
                    self.lines.places.insert(folder.clone(), places);
                }
                self.lines.maps.insert(path.to_owned(), map);
            }
        }
        Ok(())
    }

    /// The map beside this file, if its build wrote one.
    fn map(&self, path: &str) -> Result<Option<(String, Map)>> {
        let file = self.root.join(path).with_file_name(mir2rs::MAP);
        if !file.exists() {
            return Ok(None);
        }
        let programs = self.host.manifest.programs();
        let folder = programs
            .filter(|it| is_build_of(path, it.0))
            .map(|it| it.1.to_owned())
            .next();
        let folder = folder.with_context(|| format!("no program of ours is in {path}"))?;
        let map = Map::parse(&fs::read_to_string(&file)?);
        let map = map.map_err(|it| anyhow::anyhow!("{}: {it}", file.display()))?;
        Ok(Some((folder, map)))
    }
}

impl Lines {
    /// Where the line of this file is from: each place, or for a line that has none, its function.
    fn origins(&self, path: &str, line: usize) -> Vec<Origin> {
        let Some(Some((folder, map))) = self.maps.get(path) else {
            return Vec::new();
        };
        let places = self.places.get(folder);
        let mut found = Vec::new();
        for (function, statement) in map.at(line) {
            let place = statement.and_then(|it| places?.get(function)?.get(it)?.clone());
            let origin = place.map_or(Origin::Function(function.to_owned()), Origin::Place);
            if !found.contains(&origin) {
                found.push(origin);
            }
        }
        found
    }
}

/// Whether the build script of this package wrote this file. Its folder in `build` is the package's name, and a hash.
fn is_build_of(path: &str, package: &str) -> bool {
    let mut parts = path.split('/').skip_while(|it| *it != "build").skip(1);
    parts.next().is_some_and(|it| {
        let rest = it.strip_prefix(package);
        rest.is_some_and(|it| {
            it.is_empty()
                || it
                    .strip_prefix('-')
                    .is_some_and(|it| it.bytes().all(|it| it.is_ascii_hexdigit()))
        })
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Origin {
    Place(Place),
    /// All that is known of the line, which nobody wrote as such.
    Function(String),
}

/// The commit's build, which swole made in a worktree of its own.
fn at_base(repo: &Repo, tree: &Tree) -> Result<Side> {
    let list = output(
        Command::new("git")
            .args(["worktree", "list", "--porcelain"])
            .current_dir(&repo.root),
    )?;
    let own = repo.root.file_name().and_then(|it| it.to_str());
    let own = own.context("the checkout's name isn't UTF-8")?;
    let root = worktree(&list, own, &tree.commit)
        .with_context(|| format!("swole has no worktree of {}", tree.commit))?;
    Side::new(root, Host::at(tree.repo())?)
}

/// The one of these worktrees that swole made of this checkout and commit, which it calls `NAME-HASH`.
fn worktree(list: &str, own: &str, commit: &str) -> Option<PathBuf> {
    let mut found = list.split("\n\n").filter_map(|it| {
        let mut lines = it.lines();
        let path = Path::new(lines.next()?.strip_prefix("worktree ")?);
        let is_at = lines.any(|it| it.strip_prefix("HEAD ") == Some(commit));
        let name = path.file_name()?.to_str()?;
        let hash = name.strip_prefix(own)?.strip_prefix('-')?;
        let is_swoles = path.parent()?.ends_with("swole") && !hash.contains('-');
        (is_at && is_swoles).then(|| path.to_owned())
    });
    found.next().filter(|_| found.next().is_none())
}

/// Compiles the program with marks, and says where each statement of its proven MIR is written.
fn places(host: &Host, folder: &str, rattle: &Path) -> Result<Places> {
    let proven = crate::mir::committed(&host.repo.root.join("rattle").join(folder))?;
    let proven = host.mirs.read(proven);
    let proven = proven.with_context(|| format!("the MIR of rattle/{folder} isn't here"))?;
    let proven = String::from_utf8(proven)?;
    let crates = host.read(&host.chain(folder)?, &mut BTreeMap::new())?;
    let functions = mir2rs::functions(&proven).map_err(|it| anyhow::anyhow!(it))?;
    let functions = host
        .store
        .add_bytes((functions.join("\n") + "\n").as_bytes())?;
    let mut plan = Plan::new();
    let mode = Mode::Marks { functions };
    plan.add(&crates, &mode, &host.logic, &host.tools, None)?;
    let names = crates
        .iter()
        .map(|it| (it.name().to_owned(), it.folder.clone()));
    let names = names.collect();
    let made = go(host, &plan, 1, &names)?;
    let step = plan.steps().find(|it| it.1.kind == Kind::Marks);
    let outputs = step.and_then(|it| made.get(&it.0));
    let outputs = outputs.context("a step that passed has an output")?;
    let read = |extension: &str| {
        let path = format!("/proofs/{}.{extension}", name_of(folder));
        let digest: Digest = *outputs.get(&path).context("it wrote both")?;
        anyhow::Ok(fs::read_to_string(host.store.file(digest)?)?)
    };
    let roots = names_of(host, &names, rattle);
    let marks = mir2rs::marks(&read("marked.mir")?, &proven);
    joined(
        marks.map_err(|it| anyhow::anyhow!(it))?,
        &read("lines")?,
        &roots,
    )
}

/// For each folder that a step sees, where that is here, and what to call it.
type Roots = Vec<(String, (PathBuf, String))>;

fn names_of(host: &Host, crates: &BTreeMap<String, String>, rattle: &Path) -> Roots {
    let ours = crates.iter().map(|(name, folder)| {
        let here = host.repo.root.join(folder);
        (format!("/crates/{name}/"), (here, folder.clone()))
    });
    let library = (rattle.join("library"), "library".to_owned());
    let library = ("/rattle/rattle/library/".to_owned(), library);
    ours.chain([library]).collect()
}

/// The file of a function, and the line of each of its marks.
type Marked = (String, BTreeMap<u64, usize>);

/// Looks up each mark in what `rattle/lines` wrote: for each function its id and name, then its file, and then each mark
/// and its line.
fn joined(marks: BTreeMap<String, Vec<Option<u64>>>, lines: &str, roots: &Roots) -> Result<Places> {
    let refused = |it: &str| format!("this isn't what rattle/lines writes: {it}");
    // By both names that a function can have in MIR, whose text tells two with one name apart by the id of all but one.
    let mut functions: BTreeMap<String, Vec<Marked>> = BTreeMap::new();
    let mut rest = lines.lines().peekable();
    while let Some(head) = rest.next() {
        let parts = head.strip_prefix("fn ").and_then(|it| it.split_once(' '));
        let (id, name) = parts.with_context(|| refused(head))?;
        let file = rest.next().with_context(|| refused(head))?;
        let mut own = BTreeMap::new();
        while let Some(line) = rest.next_if(|it| !it.starts_with("fn ")) {
            let (mark, number) = line.split_once(' ').with_context(|| refused(line))?;
            own.insert(mark.parse()?, number.parse()?);
        }
        for name in [name.to_owned(), format!("{name}#{id}")] {
            let all = functions.entry(name).or_default();
            all.push((file.to_owned(), own.clone()));
        }
    }
    let mut places = Places::new();
    for (function, marks) in marks {
        let Some([(file, own)]) = functions.get(&function).map(Vec::as_slice) else {
            continue;
        };
        let place = roots.iter().find_map(|(at, (folder, shown))| {
            let inside = file.strip_prefix(at.as_str())?;
            Some((folder.join(inside), format!("{shown}/{inside}")))
        });
        let (path, name) = place.with_context(|| format!("no crate has {file}"))?;
        let statements = marks.into_iter().map(|mark| {
            Some(Place {
                file: path.clone(),
                name: name.clone(),
                line: *own.get(&mark?)?,
            })
        });
        places.insert(function, statements.collect());
    }
    Ok(places)
}

const RUST: &str = "/out/mir.rs:";

/// What swole wrote, with the origin of each line of generated Rust beside it.
fn beside(text: &str, head: &Lines, base: Option<&Lines>) -> String {
    let (mut out, mut is_diff, mut names) = (String::new(), false, BTreeMap::new());
    let mut lacks_map = false;
    for line in text.lines() {
        if line.starts_with("```") {
            is_diff = line == "```diff";
        }
        let is_row = line.starts_with('|');
        // Which builds this line of text is of. Each row of a table is of both, as swole compares lines by their number.
        let sides = match base {
            Some(base) if is_diff && line.starts_with('-') => vec![base],
            Some(base) if is_row => vec![head, base],
            _ => vec![head],
        };
        let mut rest = line;
        while let Some((before, path, number, after)) = next_line(rest) {
            let lacks = |it: &&Lines| it.maps.get(path).is_some_and(Option::is_none);
            lacks_map |= sides.iter().any(lacks);
            let short = short(path);
            names.insert(short.clone(), path.to_owned());
            out += before;
            out += &format!("{short}:{number}");
            let origins: Vec<_> = sides.iter().map(|it| it.origins(path, number)).collect();
            if let Some(own) = origins.first() {
                out += &shown(own, is_row);
            }
            if let [own, other] = origins.as_slice()
                && own != other
            {
                out += &match shown(other, is_row) {
                    it if it.is_empty() => ", and in the base from elsewhere".to_owned(),
                    it => format!(", and in the base{it}"),
                };
            }
            rest = after;
        }
        out += rest;
        out.push('\n');
    }
    for (short, path) in names {
        out += &format!("\n{short} is {path}\n");
    }
    if lacks_map {
        out += "\nThe commit is from before `mir2rs` wrote where its lines are from.\n";
    }
    out
}

/// The first line of generated Rust that the text names: what is before it, its file, its number, and what is after it.
fn next_line(text: &str) -> Option<(&str, &str, usize, &str)> {
    let at = text.find(RUST)?;
    let end = at.checked_add(RUST.len())?;
    let start = text.get(..at)?.rfind([' ', '(', '|', '`']);
    let start = start.map_or(Some(0), |it| it.checked_add(1))?;
    let (path, after) = (text.get(start..end)?.strip_suffix(':')?, text.get(end..)?);
    let digits = after
        .find(|it: char| !it.is_ascii_digit())
        .unwrap_or(after.len());
    let (number, after) = after.split_at_checked(digits)?;
    Some((text.get(..start)?, path, number.parse().ok()?, after))
}

/// `slab/mir.rs`, for the file of that package.
fn short(path: &str) -> String {
    let mut parts = path.split('/').skip_while(|it| *it != "build").skip(1);
    format!("{}/mir.rs", parts.next().unwrap_or_default())
}

/// The origins of a line, with what is written there if a table has room for it.
fn shown(origins: &[Origin], has_text: bool) -> String {
    let origins = origins.iter().map(|it| match it {
        Origin::Function(name) => format!("no line of Rattle, in {name}"),
        Origin::Place(it) => {
            let text = has_text
                .then(|| fs::read_to_string(&it.file).ok())
                .flatten();
            let text = text.and_then(|text| {
                let line = text.lines().nth(it.line.checked_sub(1)?)?.trim();
                Some(format!(" `{}`", line.replace('|', "\\|")))
            });
            format!("{}:{}{}", it.name, it.line, text.unwrap_or_default())
        }
    });
    let origins: Vec<_> = origins.collect();
    match origins.is_empty() {
        true => String::new(),
        false => format!(" ← {}", origins.join(" and ")),
    }
}
