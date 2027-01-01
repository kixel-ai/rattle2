//! Plans and bumps the next release of the Cargo crates in a workspace, against what its registry has.
//!
//! [`Command`] is what `snek release` runs. Its configuration is the `[release]` table of the repository's root `snek.toml`.
//! All of this is tested, and no proof covers it: Rattle proves only its MIR.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

mod api;
mod archive;
mod bump;
mod detect;
mod external;
mod git;
mod grouping;
mod index;
mod order;
mod plan;
mod publish;
mod rattle;
mod rustdoc;
mod scope;
mod solve;
mod surface;
mod toolchain;
mod workspace;

use anyhow::Result;
use clap::{Args, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

pub use api::Checks;
pub use rustdoc::wrap_rustc;

/// Plan and bump the next release of a Cargo workspace
#[derive(Subcommand)]
pub enum Command {
    /// Plan each crate's next version from its changes since its latest release, and check it against its ceiling
    ///
    /// Exits with 1 if a crate's level exceeds its `[release.policy]` in the root snek.toml.
    Plan {
        #[command(flatten)]
        at: At,
        /// Ignore `[release.policy]`, but still enforce --max
        #[arg(long)]
        no_check: bool,
        /// Lower every ceiling to this level: fix, additive, or breaking. It never raises one
        #[arg(long, value_name = "LEVEL")]
        max: Option<workspace::Ceiling>,
        /// Plan a trial merge of this revision into HEAD, with the ceilings of this checkout
        #[arg(long, value_name = "REV")]
        candidate: Option<String>,
        /// Plan only this crate and what its release can move: its dependents, and who shares a version line with them.
        /// Takes more than one with commas between, or again
        #[arg(long, value_name = "NAME", value_delimiter = ',')]
        package: Vec<String>,
        /// The same for each crate that differs from the merge base with this revision. The others count as unchanged since
        /// their release
        #[arg(long, value_name = "REV", conflicts_with = "package")]
        changed: Option<String>,
        /// Continue to Rust-side checks after a Rattle interface ceiling violation.
        #[arg(long)]
        all_checks: bool,
    },
    /// Apply the plan to the manifests and Cargo.lock, run `post-bump`, and package each crate to publish
    Bump {
        #[command(flatten)]
        at: At,
        /// Bump only this unblocked release unit of the plan
        #[arg(long, value_name = "SLUG")]
        unit: Option<String>,
        /// Ignore [release.policy], while still enforcing --max.
        #[arg(long)]
        no_check: bool,
        /// Lower the release ceiling.
        #[arg(long, value_name = "LEVEL")]
        max: Option<workspace::Ceiling>,
    },
    /// Publish a checked release batch, then tag and create GitHub Releases.
    Publish {
        #[command(flatten)]
        at: At,
        /// Release commit, defaulting to HEAD.
        #[arg(long, value_name = "REV")]
        commit: Option<String>,
        /// Crates to publish as NAME@VERSION. With none, derive the batch from the release plan.
        #[arg(value_name = "NAME@VERSION")]
        batch: Vec<String>,
        /// Upload this prebuilt .crate archive instead of invoking cargo publish.
        #[arg(long, value_name = "FILE")]
        archive: Option<PathBuf>,
        /// Check and print the batch without uploading, tagging, or creating releases.
        #[arg(long)]
        dry_run: bool,
        /// Ignore [release.policy], while still enforcing --max.
        #[arg(long)]
        no_check: bool,
        /// Lower the release ceiling.
        #[arg(long, value_name = "LEVEL")]
        max: Option<workspace::Ceiling>,
    },
}

/// What to plan, and against which releases.
#[derive(Args)]
pub struct At {
    /// Print the plan as JSON
    #[arg(long)]
    json: bool,
    /// The workspace's Cargo.toml, instead of the one around this folder
    #[arg(long, value_name = "PATH")]
    manifest_path: Option<PathBuf>,
    /// The sparse index with the published versions, as a URL or a folder
    #[arg(long, value_name = "URL|DIR", default_value = index::CRATES_IO)]
    index: String,
}

impl At {
    fn print(&self, plan: &plan::Plan) -> Result<()> {
        if self.json {
            println!("{}", serde_json::to_string_pretty(plan)?);
        } else {
            print!("{}", plan.summary());
        }
        Ok(())
    }
}

impl Command {
    /// Does it, and prints the plan. It fails with 1 if that is over a ceiling, and with an error if there is none.
    pub fn run(self, checks: Checks) -> Result<ExitCode> {
        match self {
            Command::Plan {
                at,
                no_check,
                max,
                candidate,
                package,
                changed,
                all_checks,
            } => {
                let scope = match changed {
                    Some(rev) => scope::Scope::Changed(rev),
                    None if package.is_empty() => scope::Scope::Workspace,
                    None => scope::Scope::Packages(package),
                };
                let index = index::Index::new(&at.index)?;
                let manifest = at.manifest_path.as_deref();
                let planned = match &candidate {
                    Some(rev) => plan::candidate(
                        manifest,
                        &index,
                        rev,
                        &scope,
                        checks,
                        plan::PlanOptions {
                            all_checks,
                            policy: !no_check,
                            max,
                            allow_missing_tags: Default::default(),
                        },
                    ),
                    None => plan::with_options(
                        manifest,
                        &index,
                        &scope,
                        checks,
                        all_checks,
                        !no_check,
                        max,
                        Default::default(),
                    ),
                };
                let raw = match planned {
                    Ok(raw) => raw,
                    Err(error) => {
                        let over = error.downcast::<plan::CeilingViolation>()?;
                        eprintln!("error: {over}");
                        return Ok(ExitCode::FAILURE);
                    }
                };
                at.print(raw.unchecked_for_plan_display())?;
                if let Err(over) = raw.enforce(!no_check, max) {
                    eprintln!("error: {over:#}");
                    return Ok(ExitCode::FAILURE);
                }
            }
            Command::Bump {
                at,
                unit,
                no_check,
                max,
            } => {
                let index = index::Index::new(&at.index)?;
                let manifest = at.manifest_path.as_deref();
                let plan = bump::bump_with_options(
                    manifest,
                    &index,
                    unit.as_deref(),
                    checks,
                    !no_check,
                    max,
                )?;
                at.print(&plan)?;
            }
            Command::Publish {
                at,
                commit,
                batch,
                archive,
                dry_run,
                no_check,
                max,
            } => {
                let index = index::Index::new(&at.index)?;
                let manifest = at.manifest_path.as_deref();
                publish::publish(publish::Options {
                    manifest,
                    index: &index,
                    commit: commit.as_deref(),
                    batch: &batch,
                    archive: archive.as_deref(),
                    dry_run,
                    no_check,
                    max,
                })?;
            }
        }
        Ok(ExitCode::SUCCESS)
    }
}

/// What a scoped thread returned, or its panic.
fn join<T>(thread: std::thread::ScopedJoinHandle<T>) -> T {
    thread
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}
