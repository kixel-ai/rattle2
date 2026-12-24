//! `snek lines`: where each statement of a program is written, which its MIR doesn't say.
//!
//! A compiler that marks its MIR (`rattle/lines`) says so, and that is Rattle's own, which runs only on x86-64 Linux. So Git has the
//! lines of the programs whose libraries other hosts make with debug information. No proof covers them.

use crate::measure::go;
use crate::repo;
use crate::{Host, kept};
use anyhow::{Context, Result, anyhow, ensure};
use rattle_ir::lines::{LINES, Lines};
use rattle_ir::marks;
use snek::Digest;
use snek::manifest::name_of;
use snek::plan::{Kind, Mode, Plan};
use std::collections::BTreeMap;
use std::fs;

/// Writes the file with the lines of each of these programs, or with `is_kept` of those that have it already.
pub fn write(words: &[String], is_kept: bool) -> Result<()> {
    let host = Host::open()?;
    let mut sources = host.repo.sources()?;
    for folder in kept(&host.manifest, words)? {
        let place = host.repo.root.join("rattle").join(&folder);
        if is_kept && !place.join(LINES).exists() {
            continue;
        }
        let was = fs::read_to_string(place.join("mir").join(repo::SOURCES_FILE))?;
        ensure!(
            was == sources.of(&host.manifest, &folder)?,
            "the MIR that Git has of {folder} is of other sources than these, so run `just mir {folder}` first"
        );
        let text = of(&host, &folder)?.text(&place).map_err(|it| anyhow!(it))?;
        repo::write(&place.join(LINES), text.as_bytes())?;
        println!("wrote rattle/{folder}/{LINES}, of {} bytes", text.len());
    }
    Ok(())
}

/// Compiles the program with marks, and says where each statement of its proven MIR is written.
pub fn of(host: &Host, folder: &str) -> Result<Lines> {
    let proven = crate::mir::committed(&host.repo.root.join("rattle").join(folder))?;
    let proven = host.mirs.read(proven);
    let proven = proven.with_context(|| format!("the MIR of rattle/{folder} isn't here"))?;
    let proven = String::from_utf8(proven)?;
    let crates = host.read(&host.chain(folder)?, &mut BTreeMap::new())?;
    let functions = marks::functions(&proven).map_err(|it| anyhow!(it))?;
    let functions = host
        .store
        .add_bytes((functions.join("\n") + "\n").as_bytes())?;
    let mut plan = Plan::new();
    let mode = Mode::Marks { functions };
    plan.add(&crates, &mode, &host.logic, &host.tools, None)?;
    let names = crates
        .iter()
        .map(|it| (it.name().to_owned(), it.folder.clone()));
    let names: BTreeMap<_, _> = names.collect();
    let made = go(host, &plan, 1, &names)?;
    let step = plan.steps().find(|it| it.1.kind == Kind::Marks);
    let outputs = step.and_then(|it| made.get(&it.0));
    let outputs = outputs.context("a step that passed has an output")?;
    let read = |extension: &str| {
        let path = format!("/proofs/{}.{extension}", name_of(folder));
        let digest: Digest = *outputs.get(&path).context("it wrote both")?;
        anyhow::Ok(fs::read_to_string(host.store.file(digest)?)?)
    };
    // What a step sees of each crate, and what that is here.
    let ours = names.iter();
    let ours = ours.map(|(name, folder)| (format!("/crates/{name}/"), folder.clone()));
    let library = ("/rattle/rattle/library/".to_owned(), "library".to_owned());
    let folders: Vec<_> = ours.chain([library]).collect();
    let marks = marks::marks(&read("marked.mir")?, &proven).map_err(|it| anyhow!(it))?;
    Lines::joined(marks, &read("lines")?, &folders).map_err(|it| anyhow!(it))
}
