//! Runs a plan: starts what the session says, each step on a thread that waits for its sandbox.

use crate::image;
use crate::repo::{Repo, place};
use crate::sandbox::{Done, Sandbox};
use crate::store::{Store, copy};
use anyhow::{Result, bail};
use snek::plan::{Kind, Step, StepId};
use snek::session::{Ended, Found, Order, Outputs, Resolved, Session};
use std::collections::BTreeMap;
use std::fs::File;
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

/// How many steps may run at once, as in `rattle/steps.py`. The largest theorems take 8 GB.
pub const JOBS: usize = 5;

/// What a plan's steps printed.
#[derive(Default)]
pub struct Printed {
    pub texts: BTreeMap<StepId, String>,
}

enum Event {
    Found(StepId, Found),
    Ended(StepId, Ended, String),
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
    thread::scope(|scope| {
        let mut busy = 0_usize;
        loop {
            while let Some(order) = session.next() {
                busy = busy.saturating_add(1);
                let sender = sender.clone();
                scope.spawn(move || {
                    let event = match order {
                        Order::Look(id, resolved) => Event::Found(id, store.look(resolved.key)),
                        Order::Run(id, resolved) => {
                            let (ended, text) = match plan.step(id) {
                                Some(step) => {
                                    execute(step, &resolved, repo, store, sandbox, folders)
                                }
                                None => (Ended::Broken("no such step".to_owned()), String::new()),
                            };
                            Event::Ended(id, ended, text)
                        }
                        _ => return,
                    };
                    // Nobody listens only if the main thread panicked.
                    let _ = sender.send(event);
                });
            }
            if busy == 0 {
                return;
            }
            let Ok(event) = events.recv() else { return };
            busy = busy.saturating_sub(1);
            match event {
                Event::Found(id, found) => session.found(id, found),
                Event::Ended(id, ended, text) => {
                    printed.texts.insert(id, text);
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
) -> (Ended, String) {
    let start = Instant::now();
    let done = try_execute(step, resolved, repo, store, sandbox, folders);
    let (word, ended, text) = match done {
        Ok((0, outputs, text)) => ("passed", Ended::Passed(outputs), text),
        Ok((_, _, text)) => ("FAILED", Ended::Refused, text),
        Err(error) => ("BROKEN", Ended::Broken(format!("{error:#}")), String::new()),
    };
    eprintln!(
        "{word} {:6.1} s  {}",
        start.elapsed().as_secs_f64(),
        step.name()
    );
    (ended, text)
}

fn try_execute(
    step: &Step,
    resolved: &Resolved,
    repo: &Repo,
    store: &Store,
    sandbox: &Sandbox,
    folders: &BTreeMap<String, String>,
) -> Result<(u8, Outputs, String)> {
    // Only a trial has AnTT's cache of an earlier one, and nothing that it makes is kept for anything else.
    let folder = folders.get(&step.crate_name).filter(|it| Repo::is_ours(it));
    let kept_at = folder
        .filter(|_| step.kind == Kind::Trial)
        .map(|it| repo.trial_cache(it, resolved.toolchain));
    let mut before = None;
    if let Some(path) = &kept_at
        && let Ok(packed) = File::open(path)
    {
        let mut file = store.temporary()?;
        // One that was cut off only makes the trial slower.
        if zstd::Decoder::new(packed).is_ok_and(|mut it| copy(&mut it, &mut file).is_ok()) {
            before = Some(file);
        }
    }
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
        place(&path, |file| {
            let mut encoder = zstd::Encoder::new(file, 1)?;
            copy(&mut kept.reopen()?, &mut encoder)?;
            encoder.finish()?;
            Ok(())
        })?;
    }
    if done.status == 0 && step.kind.is_reusable() {
        store.keep(resolved.key, &step.name(), &done.outputs)?;
    }
    Ok((done.status, done.outputs, done.text))
}
