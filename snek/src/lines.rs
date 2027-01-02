//! `snek lines`: where each statement of a program is written, which its MIR doesn't say.
//!
//! A compiler that marks its MIR (`rattle/lines`) says so, and that is Rattle's own, which runs only where `snek` proves. So the
//! releases have the lines of the programs whose libraries other hosts make with debug information, and Git their hashes. No proof
//! covers them.

use crate::glue;
use crate::measure_core::go;
use crate::repo::{self, Repo};
use crate::report::Outcome;
use crate::{Answers, Host, kept};
use anyhow::{Context, Result, anyhow, ensure};
use rattle_ir::{marks, pkg};
use rattle_lower::lines::{LINES, Lines};
use snek::Digest;
use snek::manifest::module_name;
use snek::plan::{Kind, Mode, Plan};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// The file with the hash of a program's lines, if it has any.
pub fn path(repo: &Repo, folder: &str) -> PathBuf {
    repo.folder(folder).join(LINES)
}

/// The hash that Git has of them.
pub fn committed(repo: &Repo, folder: &str) -> Result<Digest> {
    let hash = rattle_lower::lines::committed(&repo.folder(folder));
    Ok(hash.map_err(|it| anyhow!(it))?.parse()?)
}

/// Finds the lines of each of these programs, and writes their hashes.
pub fn write(words: &[String]) -> Result<()> {
    let host = Host::open()?;
    let folders = kept(&host.manifest, words)?;
    let chains = folders.iter().map(|it| host.chain(it));
    let chains: Vec<_> = chains.collect::<Result<_>>()?;
    glue::write_all(&host.repo, &host.manifest, &host.generated(&chains))?;
    let mut sources = host.repo.sources()?;
    for folder in folders {
        let place = host.repo.folder(&folder);
        let was = fs::read_to_string(place.join("mir").join(repo::SOURCES_FILE))?;
        ensure!(
            was == sources.of(&host.manifest, &folder)?,
            "the MIR that Git has of {folder} is of other sources than these, so run `snek prove --write {folder}` first"
        );
        let hash = found(&host, &folder)?;
        repo::write(&path(&host.repo, &folder), hash.as_bytes())?;
        println!("wrote {}/{LINES}", host.repo.path(&folder));
    }
    Ok(())
}

/// Finds the lines of a program again after a run that proved it, and writes their hash or compares it.
pub fn keep(host: &Host, folder: &str, answers: Answers, outcome: &mut Outcome) -> Result<()> {
    let (path, hash) = (path(&host.repo, folder), found(host, folder)?);
    if fs::read_to_string(&path)? == hash {
        return Ok(());
    }
    let shown = format!("{}/{LINES}", host.repo.path(folder));
    if answers == Answers::Check {
        outcome.ok = false;
        let name = host.manifest.kept_in(folder);
        outcome.outdated.extend(name.map(str::to_owned));
        outcome.differs.push(shown);
    } else {
        repo::write(&path, hash.as_bytes())?;
        outcome.wrote.push(shown);
    }
    Ok(())
}

/// Finds the lines of a program, keeps them on this host, and gives what [`LINES`] says of them.
fn found(host: &Host, folder: &str) -> Result<String> {
    let digest = host.lines.add(of(host, folder)?.text().as_bytes())?;
    let place = host.repo.folder(folder);
    rattle_lower::lines::hash_file(&place, &digest.to_string()).map_err(|it| anyhow!(it))
}

/// Compiles the program with marks, and says where each statement of its proven MIR is written.
pub fn of(host: &Host, folder: &str) -> Result<Lines> {
    let proven = crate::mir::committed(&host.repo.folder(folder))?;
    let proven = host.mirs.read(proven);
    let proven =
        proven.with_context(|| format!("the MIR of {} isn't here", host.repo.path(folder)))?;
    let crates = host.read(&host.chain(folder)?, &mut BTreeMap::new())?;
    let proven = pkg::Package::read(&proven)
        .map_err(|it| anyhow!(it))?
        .program;
    let mut functions = String::new();
    for it in proven.functions.keys() {
        functions += &format!("{it}\n");
    }
    let functions = host.store.add_bytes(functions.as_bytes())?;
    let mut plan = Plan::new().for_hosted(host.hosted_by_default());
    let mode = Mode::Marks { functions };
    let tools = host.printing_tools(snek::session::Policy::Reuse)?;
    plan.add(&crates, &mode, &host.logic, &tools, None)?;
    let names = crates
        .iter()
        .map(|it| (it.name().to_owned(), it.folder.clone()));
    let names: BTreeMap<_, _> = names.collect();
    let made = go(host, &plan, snek::session::Policy::Reuse, 1, &names, false)?;
    let step = plan.steps().find(|it| it.1.kind == Kind::Marks);
    let outputs = step.and_then(|it| made.get(&it.0));
    let outputs = outputs.context("a step that passed has an output")?;
    let read = |extension: &str| {
        let path = format!("proofs/{}.{extension}", module_name(folder));
        let digest: Digest = *outputs.get(&path).context("it wrote both")?;
        anyhow::Ok(fs::read(host.store.file(digest)?)?)
    };
    // What a step sees of each crate, and what that is here.
    let ours = names.iter();
    let ours = ours.map(|(name, folder)| (format!("crates/{name}/"), folder.clone()));
    let library = ("rattle/rattle/library/".to_owned(), "library".to_owned());
    let folders: Vec<_> = ours.chain([library]).collect();
    let marked = pkg::unproved_program(&read("marked.json")?).map_err(|it| anyhow!(it))?;
    let marks = marks::marks(marked, &proven);
    let written = String::from_utf8(read("lines")?)?;
    Lines::joined(marks, &written, &folders).map_err(|it| anyhow!(it))
}
