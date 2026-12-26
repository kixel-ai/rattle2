//! Runs a plan: starts what the session says, each step on a thread that waits for its sandbox.

use crate::image;
use crate::repo::{Repo, place};
use crate::sandbox::{Done, Sandbox};
use crate::store::{Store, Trust, copy};
use anyhow::{Result, bail};
use snek::Digest;
use snek::plan::{Kind, Step, StepId};
use snek::session::{Ended, Found, Order, Outputs, Policy, Resolved, Session};
use std::collections::BTreeMap;
use std::fs::File;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread;
use std::time::Instant;
use tempfile::NamedTempFile;

/// How many of the heaviest steps may run at once, as in `rattle/steps.py`. The largest theorems take 8 GB.
pub const JOBS: usize = 5;

/// How much of [`BUDGET`] a theorem takes.
const HEAVY: usize = 4;

/// What the steps that run at once may weigh together.
pub const BUDGET: usize = JOBS * HEAVY;

/// What a step takes of this host, by its largest among those of `moq_session`, `moq_mux_core` and what they use: a theorem 7
/// cores there, a verdict 4 cores and 3 GB, contracts and types 3 cores and 0.9 GB, and the rest a core and 0.1 GB.
pub fn weight(step: &Step) -> usize {
    match step.kind {
        Kind::Interface | Kind::Bodies | Kind::Expand | Kind::Print | Kind::Answers => 1,
        Kind::Contracts | Kind::Typing => 2,
        Kind::Theorem | Kind::Trial | Kind::Verdict => HEAVY,
        // Nobody measured these, so no more of them run at once than ever did.
        _ => HEAVY,
    }
}

/// What a plan's steps printed.
#[derive(Default)]
pub struct Printed {
    pub texts: BTreeMap<StepId, String>,
    /// Exit status of every step that ran and refused.
    pub statuses: BTreeMap<StepId, u8>,
}

enum Event {
    Found(StepId, Found),
    Ended(StepId, Ended, String, u8),
}

/// Runs all that the session wants. Each step's progress goes to stderr.
pub fn run(
    session: &mut Session<'_>,
    repo: &Repo,
    store: &Store,
    sandbox: &Sandbox,
    folders: &BTreeMap<String, String>,
) -> Printed {
    let mut printed = Printed::default();
    let plan = session.plan();
    let (sender, events) = mpsc::channel();
    let trust = match session.policy() {
        Policy::OnlyLook => Trust::Stamps,
        _ => Trust::Bytes,
    };
    let (asker, asked) = mpsc::channel::<(StepId, Digest)>();
    let asked = Mutex::new(asked);
    thread::scope(|scope| {
        // The threads that look steps up end when this does.
        let asker = asker;
        let lookers = thread::available_parallelism().map_or(1, NonZero::get);
        for _ in 0..lookers {
            let (sender, asked) = (sender.clone(), &asked);
            scope.spawn(move || {
                let next = || asked.lock().unwrap_or_else(PoisonError::into_inner).recv();
                while let Ok((id, key)) = next() {
                    // Nobody listens only if the main thread panicked.
                    let _ = sender.send(Event::Found(id, store.look(key, trust)));
                }
            });
        }
        let mut busy = 0_usize;
        loop {
            while let Some(order) = session.next() {
                busy = busy.saturating_add(1);
                let (id, resolved) = match order {
                    Order::Look(id, resolved) => {
                        let _ = asker.send((id, resolved.key));
                        continue;
                    }
                    Order::Run(id, resolved) => (id, resolved),
                    _ => return,
                };
                let sender = sender.clone();
                scope.spawn(move || {
                    let (ended, text, status) = match plan.step(id) {
                        Some(step) => execute(step, &resolved, repo, store, sandbox, folders),
                        None => (
                            Ended::Broken("no such step".to_owned()),
                            String::new(),
                            u8::MAX,
                        ),
                    };
                    let _ = sender.send(Event::Ended(id, ended, text, status));
                });
            }
            if busy == 0 {
                return;
            }
            let Ok(event) = events.recv() else { return };
            busy = busy.saturating_sub(1);
            match event {
                Event::Found(id, found) => session.found(id, found),
                Event::Ended(id, ended, text, status) => {
                    printed.texts.insert(id, text);
                    if matches!(ended, Ended::Refused) {
                        printed.statuses.insert(id, status);
                    }
                    session.ended(id, ended);
                }
            }
        }
    });
    printed
}

fn execute(
    step: &Step,
    resolved: &Resolved,
    repo: &Repo,
    store: &Store,
    sandbox: &Sandbox,
    folders: &BTreeMap<String, String>,
) -> (Ended, String, u8) {
    let start = Instant::now();
    let done = try_execute(step, resolved, repo, store, sandbox, folders);
    let (word, ended, text, status) = match done {
        Ok((status, outputs, text)) if status == 0 => {
            ("passed", Ended::Passed(outputs), text, status)
        }
        Ok((status, _, text)) => ("FAILED", Ended::Refused, text, status),
        Err(error) => (
            "BROKEN",
            Ended::Broken(format!("{error:#}")),
            String::new(),
            u8::MAX,
        ),
    };
    eprintln!(
        "{word} {:6.1} s  {}",
        start.elapsed().as_secs_f64(),
        step.name()
    );
    (ended, text, status)
}

/// Where a trial has AnTT's cache of an earlier one. No other step has any, and nothing that a trial makes is kept for anything else.
pub fn trial_cache(
    step: &Step,
    toolchain: Digest,
    repo: &Repo,
    folders: &BTreeMap<String, String>,
) -> Option<PathBuf> {
    let folder = folders.get(&step.crate_name).filter(|it| repo.is_ours(it));
    let folder = folder.filter(|_| step.kind == Kind::Trial)?;
    Some(repo.trial_cache(folder, toolchain))
}

/// What that has, if there is any.
pub fn unpacked(path: &Path, store: &Store) -> Result<Option<NamedTempFile>> {
    let Ok(packed) = File::open(path) else {
        return Ok(None);
    };
    let mut file = store.temporary()?;
    // One that was cut off only makes the trial slower.
    let is_whole = zstd::Decoder::new(packed).is_ok_and(|mut it| copy(&mut it, &mut file).is_ok());
    Ok(is_whole.then_some(file))
}

/// Replaces it.
pub fn pack(path: &Path, kept: &mut File) -> Result<()> {
    place(path, |file| {
        let mut encoder = zstd::Encoder::new(file, 1)?;
        copy(kept, &mut encoder)?;
        encoder.finish()?;
        Ok(())
    })
}

fn try_execute(
    step: &Step,
    resolved: &Resolved,
    repo: &Repo,
    store: &Store,
    sandbox: &Sandbox,
    folders: &BTreeMap<String, String>,
) -> Result<(u8, Outputs, String)> {
    let kept_at = trial_cache(step, resolved.toolchain, repo, folders);
    let before = match &kept_at {
        Some(path) => unpacked(path, store)?,
        None => None,
    };
    let done = match step.kind {
        Kind::Image => {
            let ([script], [output]) = (&step.command[..], &step.outputs[..]) else {
                bail!("it takes one script and makes one image");
            };
            let (image, text) =
                image::link(&step.crate_name, script, &resolved.inputs, repo, store)?;
            Done {
                status: 0,
                outputs: [(output.clone(), image)].into(),
                text,
                kept: None,
            }
        }
        _ => sandbox.run(step, resolved, store, before.as_ref().map(|it| it.path()))?,
    };
    if let (Some(path), Some(kept)) = (kept_at, done.kept) {
        pack(&path, &mut kept.reopen()?)?;
    }
    if done.status == 0 && step.kind.is_reusable() {
        store.keep(resolved.key, &step.name(), &done.outputs)?;
    }
    Ok((done.status, done.outputs, done.text))
}
