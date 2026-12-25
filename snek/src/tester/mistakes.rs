//! `snek test --mistakes`, for `mir2rs/tests/planted.py`: tests crates whose Rust a `mir2rs` with a planted mistake writes. That
//! script has the mistakes, and judges whether a failure is the one that it expects. So it also records the passes.

use super::attempt::{Building, Tester, tail};
use super::checkout::{Written, read_written};
use super::passes::Passes;
use super::process::each;
use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use snek::Digest;
use snek::testing::key;
use snek::testing::targets::{Host, Target, foreign, known};
use snek::testing::verdict::is_out_of_room;
use snek::testing::workspace::TRANSLATOR;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const VARIABLE: &str = "MIR2RS_PLANTED";
const FEATURE: &str = "mir2rs/planted";

/// What the script asks.
#[derive(Deserialize)]
pub struct Asked {
    /// Its own text, which each key has.
    script: String,
    rows: Vec<Row>,
}

/// A mistake, and the test that has to see it.
#[derive(Debug, Deserialize)]
struct Row {
    name: String,
    mistake: String,
    crates: Vec<String>,
    test: String,
    filters: Vec<String>,
    target: String,
    /// What the failure has to say, which only the script reads. It's in the key.
    #[expect(dead_code, reason = "`Debug` prints it for the key")]
    message: String,
}

#[derive(Serialize)]
pub struct Answer {
    /// Whether no file changed meanwhile, without which nothing counts for a later run.
    is_unchanged: bool,
    /// The answer for each row, by its name.
    rows: BTreeMap<String, Answered>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum Answered {
    /// It was seen before.
    Before,
    /// This host can't run its target, and says why.
    Foreign(&'static str),
    /// It changes the Rust of none of its crates.
    Unchanged,
    /// Its crates couldn't be built, and Cargo says why.
    Unbuilt(String),
    /// Its tests couldn't run, such as on a full disk, and say this. So what they say of the mistake counts for nothing.
    Unrun(String),
    /// Each of the crates that it changes ended like this.
    Tried {
        /// The file that records that it was seen, unless passes are off.
        pass: Option<String>,
        outcomes: Vec<(i32, String)>,
    },
}

/// A row, with the crates that it changes and its key.
struct Changed<'a> {
    row: &'a Row,
    crates: Vec<&'a str>,
    key: Digest,
}

/// Rows with the same mistake on the same target.
struct Group<'a> {
    mistake: &'a str,
    target: Target,
    written: Written,
    rows: Vec<Changed<'a>>,
}

impl Row {
    /// Whether it is about the tests of `mir2rs` itself, which are built once, and make the mistakes at run time.
    fn is_translator(&self) -> bool {
        self.crates.iter().any(|it| it == TRANSLATOR)
    }
}

pub fn answer(
    tester: &Tester,
    passes: &Passes,
    host: &Host,
    asked: &Asked,
    translators: usize,
) -> Result<Answer> {
    let workspace = &tester.checkout.workspace;
    let shipped = tester
        .checkout
        .translate(&tester.folder.join("written"), false, translators)?;
    let planted = plant(tester, asked, &shipped, translators)?;

    let mut rows = BTreeMap::new();
    let mut groups: BTreeMap<(&str, &str), Group> = BTreeMap::new();
    for row in &asked.rows {
        let mut target = known(host, &row.target)?;
        if target.name == "neon" && host.arch == "aarch64" && foreign(host, &target).is_some() {
            // An ARM Mac's own build has the same registers.
            target = known(host, "debug")?;
        }
        // rustc refuses the one mistake for a target that a Mac can't run.
        // Such a build is for the host itself, so it wouldn't have the mistake.
        if let (Some(why), None) = (foreign(host, &target), &target.triple) {
            rows.insert(row.name.clone(), Answered::Foreign(why));
            continue;
        }
        let how = passes.of_target(&target);
        let shown = format!("{row:?}");
        let (mistake, written, changed) = if row.is_translator() {
            ensure!(
                row.crates.len() == 1,
                "{} is about {TRANSLATOR} and others",
                row.name
            );
            ("", Written::default(), vec![TRANSLATOR])
        } else {
            let written = planted.get(row.mistake.as_str());
            let written = written.context("each mistake was planted")?.clone();
            // A crate over generated ones is changed when any of theirs is.
            let mut changed = Vec::new();
            for it in &row.crates {
                let mut below = workspace.closure(it)?.own.into_iter();
                if below.any(|it| written.digests.get(&it) != shipped.digests.get(&it)) {
                    changed.push(it.as_str());
                }
            }
            (row.mistake.as_str(), written, changed)
        };
        if changed.is_empty() {
            rows.insert(row.name.clone(), Answered::Unchanged);
            continue;
        }
        let mut parts = vec![shown.into_bytes()];
        for it in &changed {
            let what = [asked.script.as_str(), include_str!("mistakes.rs")];
            let own = passes.of_crate(tester.checkout, it, &written, &how, &what)?;
            parts.push(own.as_bytes().to_vec());
        }
        let key = key(&[parts]);
        if passes.has(key) {
            rows.insert(row.name.clone(), Answered::Before);
            continue;
        }
        let group = groups.entry((mistake, &row.target));
        let group = group.or_insert_with(|| Group {
            mistake,
            target,
            written,
            rows: Vec::new(),
        });
        group.rows.push(Changed {
            row,
            crates: changed,
            key,
        });
    }
    // The jobserver bounds what these compile at once, and this how much of the disk they take.
    let groups: Vec<_> = groups.into_values().collect();
    for tried in each(&groups, tester.lanes, |it| try_group(tester, passes, it))? {
        rows.extend(tried);
    }
    Ok(Answer {
        is_unchanged: tester.checkout.is_unchanged(),
        rows,
    })
}

/// The Rust that `mir2rs` writes with each mistake, for the crates of these rows and those below them.
fn plant<'a>(
    tester: &Tester,
    asked: &'a Asked,
    shipped: &Written,
    translators: usize,
) -> Result<BTreeMap<&'a str, Written>> {
    let workspace = &tester.checkout.workspace;
    // One program has all of the mistakes, and makes the one that its environment names.
    let into = tester.folder.join("translator");
    let mut cargo = tester.processes.command("cargo", &BTreeMap::new());
    cargo
        .args(["build", "--release", "-p", "snek", "--features", FEATURE])
        .arg("--target-dir")
        .arg(&into)
        .current_dir(&tester.checkout.root);
    let done = tester.processes.run(cargo, false)?;
    ensure!(
        done.status == 0,
        "snek doesn't build with the mistakes:\n{}",
        tail(&done.output)
    );
    let program = into.join("release/snek");

    let mut pairs = BTreeSet::new();
    for row in asked.rows.iter().filter(|it| !it.is_translator()) {
        for name in &row.crates {
            for it in workspace.closure(name)?.own {
                if workspace.is_generated(&it) {
                    pairs.insert((String::new(), it.clone()));
                    pairs.insert((row.mistake.clone(), it));
                }
            }
        }
    }
    let pairs: Vec<_> = pairs.into_iter().collect();
    let digests = each(&pairs, translators, |(mistake, name)| {
        let folder = tester.folder.join("planted").join(mistake).join(name);
        fs::create_dir_all(&folder)?;
        let digest = translate(tester, &program, name, mistake, &folder)
            .with_context(|| format!("{name} with the mistake `{mistake}`"))?;
        fs::remove_dir_all(folder)?;
        Ok(digest)
    })?;
    let mut found: BTreeMap<&str, Written> = BTreeMap::new();
    for ((mistake, name), digest) in pairs.iter().zip(digests) {
        if mistake.is_empty() {
            ensure!(
                shipped.digests.get(name) == Some(&digest),
                "the `mir2rs` with mistakes to pick writes other Rust than ours before it makes one"
            );
            continue;
        }
        let row = asked.rows.iter().find(|it| it.mistake == *mistake);
        let row = row.context("each mistake is one of a row")?;
        let written = found.entry(&row.mistake);
        let written = written.or_insert_with(|| shipped.clone());
        written.digests.insert(name.clone(), digest);
    }
    Ok(found)
}

/// The hash of the Rust that it writes for this crate with a mistake, or of why it refuses to.
fn translate(
    tester: &Tester,
    program: &Path,
    name: &str,
    mistake: &str,
    into: &Path,
) -> Result<Digest> {
    let mut command = tester.processes.command(program, &BTreeMap::new());
    command
        .args(["rs", "emit", name, "--out"])
        .arg(into)
        .current_dir(&tester.checkout.root);
    if !mistake.is_empty() {
        command.env(VARIABLE, mistake);
    }
    let done = tester.processes.run(command, false)?;
    if done.status == 0 {
        return Ok(read_written(into)?.0);
    }
    let is_refusal = done.output.starts_with("error: ") && !is_out_of_room(&done.output);
    ensure!(
        is_refusal && !mistake.is_empty(),
        "mir2rs didn't run: {}",
        done.output
    );
    Ok(Digest::of(done.output.as_bytes()))
}

/// Builds the crates of these rows with their mistake, and gives how the tests of each ended.
fn try_group(tester: &Tester, passes: &Passes, group: &Group) -> Result<Vec<(String, Answered)>> {
    let workspace = &tester.checkout.workspace;
    let target = &group.target;
    let crates: BTreeSet<_> = group.rows.iter().flat_map(|it| &it.crates).collect();
    let tests: BTreeSet<_> = group.rows.iter().map(|it| it.row.test.as_str()).collect();
    let select: Vec<_> = tests.iter().flat_map(|it| ["--test", it]).collect();
    // Cargo takes the feature only for a crate that itself needs `mir2rs`.
    let mut names = BTreeSet::new();
    for it in &crates {
        let below = workspace.closure(it)?.own.into_iter();
        names.extend(below.filter(|it| workspace.is_generated(it)));
        names.insert((**it).to_owned());
    }
    let mut how = Building {
        select: &select,
        more: &["--features", FEATURE],
        environment: BTreeMap::new(),
        keeps_going: true,
        is_only_crates: false,
    };
    let shown = if group.mistake.is_empty() {
        TRANSLATOR
    } else {
        let mistake = group.mistake.to_owned();
        how.environment.insert(VARIABLE.to_owned(), mistake);
        group.mistake
    };
    let into = tester.folder.join(format!("{shown}-{}", target.name));
    let built = tester.build(target, &into, &names, &how)?;
    for it in &crates {
        tester.checkout.check_read(it, &built, &group.written)?;
    }
    let jobs = group.rows.iter().flat_map(|it| {
        let row = it.row;
        it.crates.iter().map(move |name| (row, *name))
    });
    let jobs: Vec<_> = jobs.collect();
    let ended = each(&jobs, tester.lanes, |(row, name)| {
        if let Some(program) = built.tests.get(*name).and_then(|it| it.get(&row.test)) {
            // With more threads, chance decides which of two crashes is the one that is reported.
            let more = [(VARIABLE, row.mistake.as_str()), ("RUST_TEST_THREADS", "1")];
            let filters: Vec<_> = row.filters.iter().map(String::as_str).collect();
            let done = tester.run_test(target, name, program, &filters, &more)?;
            return Ok(Some((done.status, done.output)));
        }
        // rustc refuses some of them. Only its own errors in the crate say that, and not a build that couldn't run.
        Ok(built.errors.get(*name).map(|it| (101, it.clone())))
    })?;
    // Another group needs the room.
    let _ = fs::remove_dir_all(into);
    let mut ended = ended.into_iter();
    let mut rows = Vec::new();
    for it in &group.rows {
        // All of its own, or the next row would get the rest.
        let own: Vec<_> = ended.by_ref().take(it.crates.len()).collect();
        let outcomes: Option<Vec<_>> = own.into_iter().collect();
        let pass = || {
            let path = passes.path(it.key).into_os_string().into_string();
            path.map_err(|it| anyhow!("{} isn't UTF-8", it.display()))
        };
        let mut failed = outcomes.iter().flatten().filter(|it| it.0 != 0);
        let unrun = failed.find(|it| is_out_of_room(&it.1));
        let unrun = unrun.map(|it| tail(&it.1).to_owned());
        let answered = match (unrun, outcomes) {
            (Some(said), _) => Answered::Unrun(said),
            (None, Some(outcomes)) => Answered::Tried {
                pass: (!passes.is_off()).then(pass).transpose()?,
                outcomes,
            },
            (None, None) => Answered::Unbuilt(tail(&built.printed).to_owned()),
        };
        rows.push((it.row.name.clone(), answered));
    }
    Ok(rows)
}
