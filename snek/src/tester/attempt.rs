//! Builds and tests crates for a target.

use super::checkout::{Checkout, Written, in_folder};
use super::miri;
use super::process::{Done, Processes, each, of_signal, which};
use super::scratch::Scratch;
use anyhow::{Context, Result, ensure};
use snek::testing::cargo::{Built, Message};
use snek::testing::targets::{Target, Tool};
use snek::testing::verdict::{Ended, is_out_of_room, is_refusal, judge, passed_in, skip_reason};
use snek::testing::workspace::{RUNTIME, TRANSLATOR};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

/// What is tried on a target.
#[derive(Debug, Default)]
pub struct Tried {
    pub crates: BTreeSet<String>,
    /// The crates that only have to build.
    pub only_built: BTreeSet<String>,
    /// The runtime's own tests, whose crate is `mir2rs`.
    pub has_runtime: bool,
    /// The crates that the target has to refuse.
    pub refused: Vec<&'static str>,
}

/// What came of that.
#[derive(Debug, Default)]
pub struct Outcome {
    /// The crates that passed, with `mir2rs` for the runtime.
    pub passed: Vec<String>,
    /// The crates that built, of those that only have to.
    pub built: BTreeSet<String>,
    /// Crates refused for the expected reason.
    pub refused: Vec<&'static str>,
    /// How many tests ran.
    pub count: u64,
    /// What is wrong with the others.
    pub problems: Vec<String>,
}

/// What tests the crates of a checkout.
pub struct Tester<'a> {
    pub checkout: &'a Checkout,
    pub processes: &'a Processes,
    pub scratch: &'a Scratch,
    pub is_arm_linux: bool,
    /// Tests that run at once on a target. Most have threads of their own.
    pub lanes: usize,
    /// Miri's interpreters that run at once on a target. Only one target of Miri runs at a time.
    pub interpreters: usize,
}

/// How Cargo builds, besides what the target says.
#[derive(Default)]
pub struct Building<'a> {
    pub select: &'a [&'a str],
    /// Without any test.
    pub is_only_crates: bool,
}

/// The end of a long text.
pub fn tail(text: &str) -> &str {
    let start = text.len().saturating_sub(20_000);
    text.get(text.ceil_char_boundary(start)..).unwrap_or(text)
}

impl Tester<'_> {
    /// What runs Cargo for a target, in the root of the checkout.
    pub fn cargo(&self, target: &Target) -> Result<Command> {
        let command = match target.tool {
            Tool::Cargo => {
                let mut environment = target.environment.clone();
                if let Some(flags) = environment.get_mut("RUSTFLAGS")
                    && let Some(inherited) = self
                        .processes
                        .environment
                        .get(std::ffi::OsStr::new("RUSTFLAGS"))
                {
                    let mut combined = inherited.to_string_lossy().into_owned();
                    combined.push(' ');
                    combined.push_str(flags);
                    *flags = combined;
                }
                self.processes.command("cargo", &environment)
            }
            Tool::Miri => miri::cargo(&self.processes.environment, &self.checkout.root, target)?,
        };
        Ok(in_folder(command, &self.checkout.root))
    }

    /// Has Cargo build these crates' tests, or only the crates.
    pub fn build(
        &self,
        target: &Target,
        into: &Path,
        names: &BTreeSet<String>,
        how: &Building,
    ) -> Result<Built> {
        let mut command = self.cargo(target)?;
        match target.is_only_built || how.is_only_crates {
            true => command.arg("build"),
            false => command.args(["test", "--no-run"]).args(how.select),
        };
        command
            .args(&target.arguments)
            .arg("--message-format=json")
            .arg("--target-dir")
            .arg(into);
        self.choose(&mut command, target, names)?;
        let done = self.processes.run(command, true)?;
        let mut built = Built::default();
        built.is_whole = done.status == 0;
        built.printed = done.errors;
        for line in done.output.lines().filter(|it| it.starts_with('{')) {
            let message: Message = serde_json::from_str(line)
                .with_context(|| format!("Cargo's message isn't as expected: {line}"))?;
            built.add(&self.checkout.workspace, message);
        }
        ensure!(
            built.is_whole || !is_out_of_room(&built.printed),
            "Cargo couldn't build:\n{}",
            tail(&built.printed)
        );
        Ok(built)
    }

    pub fn choose(
        &self,
        command: &mut Command,
        target: &Target,
        names: &BTreeSet<String>,
    ) -> Result<()> {
        for it in names {
            command.arg("-p").arg(self.checkout.workspace.spec(it)?);
        }
        if let Some(triple) = &target.triple {
            command.args(["--target", triple]);
        }
        Ok(())
    }

    /// Runs a test as `cargo test` does.
    pub fn run_test(
        &self,
        target: &Target,
        name: &str,
        program: &str,
        arguments: &[&str],
    ) -> Result<Done> {
        let folder = self
            .checkout
            .root
            .join(self.checkout.workspace.folder(name)?);
        let cargo = which(&self.processes.environment, "cargo").context("there is no cargo")?;
        let first = target.emulator.unwrap_or(program);
        let mut command = self.processes.limited(first, &BTreeMap::new());
        if let Some(it) = target.emulator {
            command.arg(program).env("SNEK_EMULATOR", it);
        }
        if let Some(it) = target.cpu {
            command.env("QEMU_CPU", it);
        }
        command
            .args(arguments)
            .env("CARGO_MANIFEST_DIR", &folder)
            .env("CARGO", cargo)
            .current_dir(folder);
        let mut done = self.processes.run(command, false)?;
        if done.status < 0 {
            done.output.push_str(&of_signal(done.status));
        }
        Ok(done)
    }

    /// Builds and tests these for a target.
    pub fn attempt(&self, target: &Target, tried: &Tried, written: &Written) -> Result<Outcome> {
        let cargo_dir = self.scratch.target(target.cargo_dir_name())?;
        let into = cargo_dir.folder.as_path();
        let mut outcome = Outcome::default();
        let (mut names, mut ended) = (BTreeSet::new(), Ended::default());
        let mut jobs = Vec::new();
        let is_miri = target.tool == Tool::Miri;
        let mut wanted = tried.crates.clone();
        if is_miri && tried.has_runtime {
            // nextest builds all that it runs at once, and with others Cargo may choose other features.
            wanted.insert(RUNTIME.to_owned());
        }
        if !wanted.is_empty() {
            let how = Building {
                select: &target.select,
                ..Building::default()
            };
            let built = self.build(target, into, &wanted, &how)?;
            if built.is_whole {
                names = wanted;
            } else {
                outcome.problems.push(said(&built));
            }
            jobs.extend(self.jobs(target, &names, &built, None));
            if is_miri && !names.is_empty() {
                let output;
                (ended, output) = miri::interpret(self, target, into, &names)?;
                outcome.problems.extend(output);
                jobs.clear();
            }
            self.run_all(target, &jobs, &mut ended, &mut outcome)?;
            // Miri's rustc reads a test only when that runs.
            for name in tried.crates.iter().filter(|_| built.is_whole) {
                if target.is_only_built {
                    // This leaves Cargo's own lists, which also have what build scripts read. `debug` checks those crates.
                    let own = self.checkout.workspace.below(name)?;
                    self.checkout.check_written(&own, &built, written)?;
                } else {
                    self.checkout.check_read(name, &built, written)?;
                }
            }
        }
        if let (Some(only), true, false) = (target.runtime, tried.has_runtime, is_miri) {
            let one = BTreeSet::from([RUNTIME.to_owned()]);
            let how = Building {
                select: &["--lib"],
                ..Building::default()
            };
            let built = self.build(target, into, &one, &how)?;
            if built.is_whole {
                let jobs = self.jobs(target, &one, &built, Some(only));
                self.run_all(target, &jobs, &mut ended, &mut outcome)?;
                names.extend(one);
            } else {
                outcome.problems.push(said(&built));
            }
        }
        if target.has_docs {
            self.document(target, into, &names, written, &mut ended, &mut outcome)?;
        }
        let (passed, problems) = judge(&names, &ended, target.is_only_built);
        outcome.passed = passed
            .into_iter()
            .map(|it| {
                if it == RUNTIME {
                    TRANSLATOR.to_owned()
                } else {
                    it
                }
            })
            .collect();
        outcome.problems.extend(problems);
        outcome.count = ended.counts.values().sum();
        if !tried.only_built.is_empty() {
            self.only_build(target, into, &tried.only_built, written, &mut outcome)?;
        }
        for &name in &tried.refused {
            self.refuse(target, into, name, written, &mut outcome)?;
        }
        Ok(outcome)
    }

    /// Each test program of these crates.
    fn jobs(
        &self,
        target: &Target,
        names: &BTreeSet<String>,
        built: &Built,
        only: Option<&'static str>,
    ) -> Vec<Job> {
        let mut jobs = Vec::new();
        for name in names {
            for (test, program) in built.tests.get(name).into_iter().flatten() {
                if let Some(reason) = skip_reason(target.name, name, test, self.is_arm_linux) {
                    println!("skipping {}/{}/{}: {reason}", target.name, name, test);
                } else {
                    jobs.push(Job {
                        name: name.clone(),
                        test: test.clone(),
                        program: program.clone(),
                        only,
                    });
                }
            }
        }
        jobs
    }

    fn run_all(
        &self,
        target: &Target,
        jobs: &[Job],
        ended: &mut Ended,
        outcome: &mut Outcome,
    ) -> Result<()> {
        let all = each(jobs, self.lanes, |it| {
            let only: Vec<_> = it.only.into_iter().filter(|it| !it.is_empty()).collect();
            self.run_test(target, &it.name, &it.program, &only)
        })?;
        for (job, done) in jobs.iter().zip(all) {
            let count = ended.counts.entry(job.name.clone()).or_default();
            *count = count.saturating_add(passed_in(&done.output));
            if done.status != 0 {
                ended.failed.insert(job.name.clone());
                outcome.problems.push(format!(
                    "{}'s {} failed with {}:\n{}",
                    job.name,
                    job.test,
                    done.status,
                    tail(&done.output)
                ));
            }
        }
        Ok(())
    }

    /// Runs the examples in the comments of these crates.
    fn document(
        &self,
        target: &Target,
        into: &Path,
        names: &BTreeSet<String>,
        written: &Written,
        ended: &mut Ended,
        outcome: &mut Outcome,
    ) -> Result<()> {
        let mut documented = BTreeSet::new();
        for it in names.iter().filter(|it| *it != TRANSLATOR) {
            if self.checkout.has_docs(it, written)? {
                documented.insert(it.clone());
            }
        }
        if documented.is_empty() {
            return Ok(());
        }
        let mut command = self.processes.limited("cargo", &target.environment);
        command
            .args(["test", "--doc"])
            .args(&target.arguments)
            .arg("--target-dir")
            .arg(into);
        self.choose(&mut command, target, &documented)?;
        let done = self
            .processes
            .run(in_folder(command, &self.checkout.root), false)?;
        if done.status != 0 {
            outcome.problems.push(tail(&done.output).to_owned());
            ended.failed.extend(documented);
        }
        Ok(())
    }

    /// Builds these crates without their tests.
    fn only_build(
        &self,
        target: &Target,
        into: &Path,
        names: &BTreeSet<String>,
        written: &Written,
        outcome: &mut Outcome,
    ) -> Result<()> {
        let how = Building {
            is_only_crates: true,
            ..Building::default()
        };
        let built = self.build(target, into, names, &how)?;
        if !built.is_whole {
            outcome.problems.push(said(&built));
            return Ok(());
        }
        for name in names {
            let own = self.checkout.workspace.below(name)?;
            self.checkout.check_written(&own, &built, written)?;
        }
        outcome.built.clone_from(names);
        Ok(())
    }

    /// Checks that rustc stops at a crate because `mir2rs` wrote that it can't be built there.
    fn refuse(
        &self,
        target: &Target,
        into: &Path,
        name: &'static str,
        written: &Written,
        outcome: &mut Outcome,
    ) -> Result<()> {
        let how = Building {
            // Miri defers compiling test binaries. Build the library as their dependency.
            is_only_crates: target.tool != Tool::Miri,
            select: &["--tests"],
        };
        let built = self.build(target, into, &[name.to_owned()].into(), &how)?;
        let own = self.checkout.workspace.below(name)?;
        self.checkout.check_written(&own, &built, written)?;
        if built.is_whole {
            outcome.problems.push(format!(
                "{name} builds for {}",
                target.triple.as_deref().unwrap_or(target.name)
            ));
        } else if built
            .errors
            .get(name)
            .is_some_and(|it| is_refusal(name, it))
        {
            outcome.refused.push(name);
        } else {
            outcome.problems.push(said(&built));
        }
        Ok(())
    }
}

struct Job {
    name: String,
    test: String,
    program: String,
    /// Only the tests with this in their names.
    only: Option<&'static str>,
}

/// Why something didn't build.
fn said(built: &Built) -> String {
    let errors: String = built.errors.values().map(String::as_str).collect();
    if errors.is_empty() {
        tail(&built.printed).to_owned()
    } else {
        errors
    }
}
