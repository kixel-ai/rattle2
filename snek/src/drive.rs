//! Runs a plan: starts what the session says, each step on a thread that waits for its sandbox.

use crate::heavy::HeavySlots;
#[cfg(feature = "llvm")]
use crate::hosted_llvm;
#[cfg(feature = "llvm")]
use crate::hosted_llvm::Builder;
use crate::repo::{Repo, place};
#[cfg(feature = "llvm")]
use crate::sandbox::Done;
use crate::sandbox::Sandbox;
use crate::store::{Receipt, Store, Trust, copy};
#[cfg(feature = "llvm")]
use anyhow::{Context, ensure};
use anyhow::{Result, bail};
#[cfg(feature = "llvm")]
use mir2llvm::{Lto, hosted::Allocator};
use snek::Digest;
#[cfg(feature = "llvm")]
use snek::plan::{HOSTED_JOINED, HOSTED_PROVEN};
use snek::plan::{Kind, Step, StepId};
use snek::session::{Ended, Found, Order, Outputs, Policy, Resolved, Session};
use std::collections::BTreeMap;
#[cfg(feature = "llvm")]
use std::fs;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread;
use std::time::Instant;
use tempfile::NamedTempFile;

#[cfg(all(test, feature = "llvm"))]
mod test;

/// How many of the heaviest steps may run at once, as in `rattle/steps.py`. The largest theorem takes 8.1 GiB, as [`crate::heavy`]
/// measured.
pub const JOBS: usize = 5;

/// Show the same trust boundary when reusing a cached executable.
pub const HOSTED_NOTE: &str = "tested (mir2llvm)\n";

/// How much of [`BUDGET`] a theorem takes.
pub const HEAVY: usize = 4;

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
    Ended(StepId, Digest, Ended, String, u8),
}

#[derive(Clone)]
struct ExecutionContext<'a> {
    repo: &'a Repo,
    store: &'a Store,
    sandbox: &'a Sandbox,
    folders: &'a BTreeMap<String, String>,
    trials: Digest,
    #[cfg(feature = "llvm")]
    hosted: Option<&'a Builder>,
    #[cfg(feature = "llvm")]
    foreign: Option<&'a hosted_llvm::HostedInputs>,
    heavy: Result<HeavySlots, String>,
}

/// Runs all that the session wants. Each step's progress goes to stderr. If the library isn't the pinned one, nothing starts that
/// others may reuse, and this ends. An isolated run takes the native runner's receipts, and keeps its own where that runner finds none.
pub(super) fn run(
    session: &mut Session<'_>,
    host: &crate::Host,
    folders: &BTreeMap<String, String>,
) -> Result<Printed> {
    let (repo, store, sandbox, library) = (&host.repo, &host.store, &host.sandbox, &host.library);
    let is_isolated = session.plan().needs_hosted_driver();
    #[cfg(feature = "llvm")]
    let hosted = host.hosted.as_ref();
    #[cfg(feature = "llvm")]
    let mut foreign = BTreeMap::new();
    let mut printed = Printed::default();
    let plan = session.plan();
    let (sender, events) = mpsc::channel();
    let trust = match session.policy() {
        Policy::OnlyLook => Trust::Stamps,
        _ => Trust::Bytes,
    };
    // Select the largest required tool set first. If the ThinLTO linker
    // requires a bundle, its clang applies to ordinary builds as well.
    #[cfg(feature = "llvm")]
    let versions = if trust == Trust::Bytes && plan.needs_hosted_driver() {
        let builder = hosted.context("hosted build needs the mir2llvm backend")?;
        let mut versions = BTreeMap::new();
        let builds = || {
            plan.steps().filter(|(_, step)| {
                step.kind == Kind::Build
                    && step.command.first().map(String::as_str) == Some(snek::plan::HOSTED_BUILD)
            })
        };
        for mode in [Lto::Thin, Lto::None] {
            for (id, step) in builds() {
                let thin = step
                    .command
                    .windows(2)
                    .any(|pair| pair == ["--lto", "thin"]);
                if thin == (mode == Lto::Thin) {
                    let version = builder.versions(mode)?;
                    if step.command.iter().any(|arg| arg == "--foreign") {
                        let folder = folders
                            .get(&step.crate_name)
                            .context("missing hosted crate folder")?;
                        let declared = host
                            .manifest
                            .foreign(folder)
                            .and_then(|it| it.hosted.as_ref())
                            .with_context(|| format!("{folder} has no [foreign.hosted] inputs"))?;
                        let inputs = builder.prepare(&repo.root, folder, declared)?;
                        foreign.insert(id, inputs);
                    }
                    versions.insert(id, version);
                }
            }
        }
        versions
    } else {
        BTreeMap::new()
    };
    let receipt = |_id: StepId, key: Digest| Receipt {
        #[cfg(feature = "llvm")]
        key: match foreign.get(&_id) {
            Some(inputs) => Digest::of_parts([key.as_bytes(), inputs.digest.as_bytes()]),
            None => key,
        },
        #[cfg(not(feature = "llvm"))]
        key,
        #[cfg(feature = "llvm")]
        llvm: versions.get(&_id).copied(),
        #[cfg(not(feature = "llvm"))]
        llvm: None,
    };
    let (asker, asked) = mpsc::channel::<(StepId, Digest)>();
    let asked = Mutex::new(asked);

    let context = ExecutionContext {
        repo,
        store,
        sandbox,
        folders,
        trials: session.toolchain().trials(),
        #[cfg(feature = "llvm")]
        hosted,
        #[cfg(feature = "llvm")]
        foreign: None,
        heavy: HeavySlots::new(store.cache_root(), JOBS).map_err(|it| format!("{it:#}")),
    };
    thread::scope(|scope| -> Result<()> {
        // Drop inside the scope, before joining any blocked slot acquirers.
        let _cancel = context.heavy.as_ref().ok().map(HeavySlots::cancel_on_drop);
        let stall = crate::stall::Stall::new();
        let _stall_guard = stall.spawn(scope, "driver", std::process::id(), None);
        // The threads that look steps up end when this does.
        let asker = asker;
        let lookers = crate::store::lookers();
        for _ in 0..lookers {
            let (sender, asked) = (sender.clone(), &asked);
            scope.spawn(move || {
                let next = || asked.lock().unwrap_or_else(PoisonError::into_inner).recv();
                while let Ok((id, key)) = next() {
                    // Nobody listens only if the main thread panicked.
                    let mut found = store.look(receipt(id, key), trust);
                    if is_isolated && !matches!(found, Found::Whole(_)) {
                        let own = store.look(receipt(id, Store::isolated(key)), trust);
                        // Without one of its own, a damaged receipt still says why the step runs again.
                        if own != Found::Nothing {
                            found = own;
                        }
                    }
                    let _ = sender.send(Event::Found(id, found));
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
                    _ => return Ok(()),
                };
                if plan.step(id).is_none_or(|it| it.kind.is_reusable()) {
                    library.confirm()?;
                }
                let sender = sender.clone();
                #[cfg(feature = "llvm")]
                let context = ExecutionContext {
                    foreign: foreign.get(&id),
                    ..context.clone()
                };
                #[cfg(not(feature = "llvm"))]
                let context = context.clone();
                let is_fresh = session.policy() == Policy::Afresh || session.is_forced(id);
                let stall = stall.clone();
                let stall_id = format!("{id:?}");
                stall.start(
                    stall_id.clone(),
                    plan.step(id)
                        .map_or_else(|| "missing step".to_owned(), Step::name),
                );
                scope.spawn(move || {
                    let (ended, text, status) = match plan.step(id) {
                        Some(step) => execute(step, &resolved, is_fresh, &context),
                        None => (
                            Ended::Broken("no such step".to_owned()),
                            String::new(),
                            u8::MAX,
                        ),
                    };
                    stall.end(stall_id);
                    let _ = sender.send(Event::Ended(id, resolved.key, ended, text, status));
                });
            }
            if busy == 0 {
                return Ok(());
            }
            let Ok(event) = events.recv() else {
                return Ok(());
            };
            busy = busy.saturating_sub(1);
            match event {
                Event::Found(id, found) => session.found(id, found),
                Event::Ended(id, key, ended, text, status) => {
                    // Only the coordinator publishes receipts. Once it fails,
                    // no still-running worker can commit a late result.
                    if let Ended::Passed(outputs) = &ended
                        && let Some(step) = plan.step(id)
                        && step.kind.is_reusable()
                    {
                        let key = if is_isolated {
                            Store::isolated(key)
                        } else {
                            key
                        };
                        store.keep(receipt(id, key), &step.name(), outputs)?;
                    }
                    printed.texts.insert(id, text);
                    if matches!(ended, Ended::Refused) {
                        printed.statuses.insert(id, status);
                    }
                    session.ended(id, ended);
                }
            }
        }
    })?;
    Ok(printed)
}

fn execute(
    step: &Step,
    resolved: &Resolved,
    is_fresh: bool,
    context: &ExecutionContext<'_>,
) -> (Ended, String, u8) {
    let start = Instant::now();
    let done = if weight(step) >= HEAVY {
        match context.heavy.as_ref() {
            Err(error) => Err(anyhow::anyhow!(error.clone())),
            Ok(pool) => match pool.acquire() {
                Ok(_slot) => try_execute(step, resolved, is_fresh, context),
                Err(error) => Err(error),
            },
        }
    } else {
        try_execute(step, resolved, is_fresh, context)
    };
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

/// The input whose path ends with this, if there is one. Two could hide that a build compiles other MIR than was proven.
#[cfg(feature = "llvm")]
fn only<'a>(inputs: &'a Outputs, extension: &str) -> Result<Option<&'a Digest>> {
    let mut found = inputs.iter().filter(|it| it.0.ends_with(extension));
    let first = found.next().map(|it| it.1);
    ensure!(
        found.next().is_none(),
        "a hosted build has more than one input that ends with {extension}"
    );
    Ok(first)
}

fn try_execute(
    step: &Step,
    resolved: &Resolved,
    is_fresh: bool,
    context: &ExecutionContext<'_>,
) -> Result<(u8, Outputs, String)> {
    let kept_at = trial_cache(step, context.trials, context.repo, context.folders);
    let before = match &kept_at {
        Some(path) => unpacked(path, context.store)?,
        None => None,
    };
    let done = if step.command.first().map(String::as_str) == Some(snek::plan::HOSTED_BUILD) {
        #[cfg(feature = "llvm")]
        {
            let [_, entry, backend, rest @ ..] = step.command.as_slice() else {
                bail!("a hosted build needs exactly one entry path")
            };
            ensure!(
                backend == hosted_llvm::BACKEND_DIGEST,
                "hosted build was made by a different mir2llvm backend; rerun it"
            );
            let (level, rest) = if rest.first().is_some_and(|it| it == "-O3")
                && rest.get(1).is_some_and(|it| it == "--whole-program")
            {
                (3, rest.get(2..).unwrap_or_default())
            } else {
                (2, rest)
            };
            // Older plans omit the explicit choices. New plans include them so
            // the outer step key changes with every hosted code-generation
            // choice and helper builds cannot inherit a caller's environment.
            let mut proven = true;
            let mut lto = if level >= 2 { Lto::Thin } else { Lto::None };
            let mut lto_explicit = false;
            let mut allocator = Allocator::System;
            let mut count = std::num::NonZeroUsize::MIN;
            let mut allocator_digest = None;
            let mut features = "";
            let mut foreign = None;
            let mut words = rest.iter();
            while let Some(word) = words.next() {
                match word.as_str() {
                    "--unproved" => proven = false,
                    "--lto" => {
                        lto_explicit = true;
                        lto = match words.next().map(String::as_str) {
                            Some("none") => Lto::None,
                            Some("thin") => Lto::Thin,
                            Some(value) => bail!("a hosted build has unknown LTO mode `{value}`"),
                            None => bail!("--lto needs none or thin"),
                        };
                    }
                    "--allocator" => {
                        let value = words.next().context("--allocator needs a value")?;
                        allocator = hosted_llvm::parse_allocator_spec(value)?;
                    }
                    "--cgus" => {
                        let value = words.next().context("--cgus needs a positive integer")?;
                        count = std::num::NonZeroUsize::new(
                            value.parse().context("--cgus needs a positive integer")?,
                        )
                        .context("--cgus needs a positive integer")?;
                    }
                    "--features" => {
                        features = words.next().context("--features needs a list")?;
                    }
                    "--allocator-digest" => {
                        allocator_digest = Some(
                            words
                                .next()
                                .context("--allocator-digest needs a value")?
                                .to_owned(),
                        );
                    }
                    "--foreign" => {
                        foreign = Some(
                            context
                                .foreign
                                .context("hosted link has no prepared foreign inputs")?,
                        );
                    }
                    _ => bail!("a hosted build has an unknown option `{word}`"),
                }
            }
            if lto == Lto::Thin && (level < 2 || count.get() <= 1) {
                if lto_explicit {
                    bail!("ThinLTO requires an optimized build with more than one codegen unit");
                }
                lto = Lto::None;
            }
            if let Some(expected) = allocator_digest {
                let object = allocator
                    .object_path()
                    .context("--allocator-digest requires a custom allocator")?;
                let bytes = fs::read(object)?;
                let actual = Digest::of_parts([bytes.as_slice()]).to_string();
                ensure!(
                    actual == expected,
                    "hosted allocator object changed; rebuild the plan"
                );
            }
            let hosted = context.hosted.context(
                "this snek binary has no mir2llvm hosted backend; rebuild it with the `llvm` feature",
            )?;
            let is_compared = |path: &str| {
                [HOSTED_JOINED, HOSTED_PROVEN]
                    .iter()
                    .any(|it| path.ends_with(it))
            };
            let read =
                |digest: &Digest| Ok::<_, anyhow::Error>(fs::read(context.store.file(*digest)?)?);
            let compared =
                |extension: &str| only(&resolved.inputs, extension)?.map(read).transpose();
            let proof = hosted_llvm::check_proven(
                entry,
                compared(HOSTED_JOINED)?.as_deref(),
                compared(HOSTED_PROVEN)?.as_deref(),
                proven,
            )?;
            let mut packages = resolved.inputs.iter().filter(|it| !is_compared(it.0));
            let (Some((_, package)), None) = (packages.next(), packages.next()) else {
                bail!("a hosted build needs exactly one MIR package to compile")
            };
            let package = read(package)?;
            let executable = hosted.build_with(
                &package,
                entry,
                level,
                is_fresh,
                proof,
                lto,
                allocator,
                count,
                hosted.machine(features)?,
                foreign,
            )?;
            let bytes = fs::read(executable)?;
            let digest = context.store.add_bytes(&bytes)?;
            let output = step
                .outputs
                .first()
                .cloned()
                .context("a hosted build needs one executable output")?;
            let mut outputs = Outputs::from([(output, digest)]);
            if let Some(inputs) = foreign {
                let list = step
                    .outputs
                    .get(1)
                    .context("missing hosted axioms output")?;
                outputs.insert(
                    list.clone(),
                    context.store.add_bytes(inputs.axioms.as_bytes())?,
                );
            }
            Done {
                status: 0,
                outputs,
                text: HOSTED_NOTE.to_owned(),
                kept: None,
            }
        }
        #[cfg(not(feature = "llvm"))]
        {
            bail!("hosted mir2llvm build requested, but snek was built without the `llvm` feature")
        }
    } else {
        context.sandbox.run(
            step,
            resolved,
            context.store,
            before.as_ref().map(|it| it.path()),
        )?
    };
    if let (Some(path), Some(kept)) = (kept_at, done.kept) {
        pack(&path, &mut kept.reopen()?)?;
    }

    Ok((done.status, done.outputs, done.text))
}
