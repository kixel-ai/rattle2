//! Checks and proves crates of Rattle, and says what is a trial, proven, tested or stale, and why something ran again.

#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )
)]

mod affected;
#[cfg(feature = "ffi")]
mod baseline;
mod bundle;
#[cfg(feature = "llvm")]
mod c;
mod chains;
mod checked;
mod cmd;
mod cores;
mod drive;
mod elsewhere;
mod external;
#[cfg(feature = "ffi")]
mod ffi;
#[cfg(feature = "ffi")]
mod ffi_publish;
mod fmt;
mod glue;
mod heavy;
#[cfg(feature = "llvm")]
mod hosted_llvm;
mod http;
mod image;
mod jobs;
#[cfg(feature = "llvm")]
mod js;
mod lines;
mod lookup;
#[cfg(feature = "rs")]
mod measure;
mod measure_core;
mod mir;
mod misses;
mod older;
mod oracle;
mod repo;
mod report;
#[cfg(feature = "rs")]
mod rs;
#[path = "rs/cache.rs"]
mod rs_cache;
mod runner;
mod sandbox;
mod seen;
mod stall;
mod store;
#[cfg(all(test, unix, any(feature = "ffi", feature = "llvm")))]
mod stub;
#[cfg(test)]
mod test;
#[cfg(all(unix, feature = "rs"))]
mod tester;
mod toolchain;
#[cfg(feature = "llvm")]
mod tools_bundle;
#[cfg(feature = "tv")]
mod tv;
#[cfg(unix)]
mod unix;
mod upstream;
mod wide;

#[cfg(feature = "llvm")]
pub(crate) fn hosted_codegen_config(hosted: bool) -> Result<HostedCodegen> {
    if hosted {
        hosted_llvm::hosted_plan_config()
    } else {
        Ok(HostedCodegen::default())
    }
}

#[cfg(not(feature = "llvm"))]
pub(crate) fn hosted_codegen_config(_hosted: bool) -> Result<HostedCodegen> {
    Ok(HostedCodegen::default())
}

use anyhow::{Context, Result, bail, ensure};
use chains::{Chain, Crates, Folders};
use checked::Tree;
use clap::builder::{FalseyValueParser, NonEmptyStringValueParser};
use clap::{Args, CommandFactory, Parser, Subcommand};
use external::Externals;
use mir::{Mirs, Named, Releases};
use older::Older;
use rattle_ir::modules::needs_image;
use rattle_ir::pkg::{self, Package};
use repo::{Reader, Repo};
use report::{Failure, Line, Note, Outcome};
use runner::{Action, Asks, Program, Runner, Verdicts};
use sandbox::Sandbox;
use seen::Seen;
use serde::Serialize;
use snek::cases::{self, Case};
use snek::explain::{self, Record, Was};
use snek::ledger::{self, Standing, Target};
use snek::manifest::{Manifest, module_name};
use snek::plan::{
    Aim, Claim, Crate, HostedCodegen, HostedExecutable, Kind, Level, Logic, Mode, Plan, Printing,
    StepId, Tools,
};
use snek::session::{Policy, Session, State, Toolchain};
use snek::{answers, goals};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};
use store::{Limits, Store};
use toolchain::{Check, Library};

/// The release, or what Nix built it of.
const VERSION: &str = match option_env!("SNEK_VERSION") {
    Some(it) => it,
    None => env!("CARGO_PKG_VERSION"),
};

/// Checks and proves crates of Rattle.
///
/// A repository has a snek.toml at its root, which names its `repository` on GitHub and its `crates` patterns (default `rattle/*`).
///
/// A CRATE is the name of one with a snek.toml in that folder, which brings the crates that it uses. Or it is a path with a `/`
/// in it. Folders that all have a snek.toml each bring their own crates too. If one has none, or if the command is only about the
/// last crate, as `prove --tests` is, then each can use those before it, and the last is what they are for.
///
/// `proven` is only ever Rattle's proof of its own MIR, never a trial, a translation or a benchmark. Exits with 0 if all that
/// was asked for holds, with 1 if not, and with 2 if it can't tell.
#[derive(Parser)]
#[command(version = VERSION, max_term_width = 120)]
struct Cli {
    #[command(flatten)]
    keep: Keep,
    #[command(subcommand)]
    command: Task,
}

/// What the cache keeps between periodic collections.
#[derive(Args)]
struct Keep {
    /// Bound concurrent proof and translation work. The environment form is SNEK_JOBS.
    #[arg(long, global = true, value_name = "N", env = "SNEK_JOBS")]
    jobs: Option<NonZero<usize>>,
    /// Delete what no run used for this many days from the cache
    #[arg(
        long,
        global = true,
        value_name = "DAYS",
        env = "SNEK_CACHE_DAYS",
        default_value_t = 30
    )]
    cache_days: u32,
    /// Keep the cache below this many gigabytes, and delete what was used longest ago first
    #[arg(
        long,
        global = true,
        value_name = "GB",
        env = "SNEK_CACHE_GB",
        default_value_t = 20
    )]
    cache_gb: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct O3Options {
    pub(crate) notes: bool,
    pub(crate) no_fallback: bool,
}

impl Keep {
    fn limits(&self) -> Limits {
        Limits {
            age: Duration::from_secs(u64::from(self.cache_days).saturating_mul(24 * 60 * 60)),
            size: u64::from(self.cache_gb).saturating_mul(1_000_000_000),
        }
    }
}

/// The other modes of `prove`. With one of these, clap takes an argument that requires `--write` also without that.
const NOT_WRITE: [&str; 7] = [
    "check",
    "executable",
    "o3",
    "tests",
    "unproved",
    "foreign",
    "image",
];

#[derive(Subcommand)]
enum Task {
    /// Try the proofs of a crate, in seconds. This proves nothing
    ///
    /// Without a CRATE, tries each that isn't proven.
    Check {
        #[command(flatten)]
        chosen: Chosen,
        /// Only try the functions whose names start with this, such as `coding-decode`, and not what they call. Takes more
        /// than one with commas between, or again
        #[arg(long, value_name = "PREFIX", value_delimiter = ',', value_parser = NonEmptyStringValueParser::new())]
        only: Vec<String>,
        /// Print just what Rattle prints
        #[arg(long, conflicts_with = "json")]
        raw: bool,
    },
    /// Prove crates, and all below them
    ///
    /// Without a CRATE, proves all. A program's MIR goes to .tmp/proofs/NAME.mir unless --check is given without --out.
    Prove {
        #[command(flatten)]
        chosen: Chosen,
        /// Run every step again, and replace what the cache has
        #[arg(long)]
        no_cache: bool,
        /// Check the cache for each step again, also if `--check` of all crates passed on this host for these same files in the last
        /// day. Without this, that then only says what it said, and .tmp/proofs stays as it was
        #[arg(long, env = "SNEK_NO_CACHE", value_parser = FalseyValueParser::new())]
        recheck: bool,
        /// Also keep the MIR of each program that we translate, and write its hash and the interpreter's answers to its folder
        #[arg(long, group = "mode")]
        write: bool,
        /// Initialize local MIR before picking any interpreter cases. Cannot upload
        #[arg(long, requires_all = ["write", "crates"], conflicts_with_all = ["upload", "affected", "stale"])]
        bootstrap_cases: bool,
        /// Take any crate, and also each program that we translate which uses one of these and whose folder has the MIR of
        /// other sources. Without a CRATE, the same as --stale
        #[arg(long, requires = "write", conflicts_with_all = NOT_WRITE)]
        affected: bool,
        /// Take just the programs that we translate whose folders lack the MIR of these sources, or have files that a merge
        /// left in conflict or of two proofs
        #[arg(long, requires = "write", conflicts_with_all = ["crates", "affected"], conflicts_with_all = NOT_WRITE)]
        stale: bool,
        /// Then upload the MIR of those programs, as `upload` does
        #[arg(long, requires = "write", conflicts_with_all = ["json", "raw"])]
        upload: bool,
        /// The same, but write nothing there, and fail if that isn't what the folder has
        #[arg(long, group = "mode")]
        check: bool,
        /// Lower executables with tested mir2llvm. Rattle's proof ends at MIR
        #[arg(long, requires = "mode", conflicts_with_all = ["foreign", "image"])]
        hosted: bool,
        /// Also compile the last crate, a program, to .tmp/proofs/NAME
        #[arg(long, group = "mode")]
        executable: bool,
        /// The same, and as fast as Rattle can make it
        #[arg(long, group = "mode")]
        o3: bool,
        /// Print functions that Rattle's O3 optimizer declines
        #[arg(long, requires = "o3")]
        notes: bool,
        /// Refuse Rattle's O3 fallback path
        #[arg(long, requires = "o3")]
        no_fallback: bool,
        /// Prove the last crate, a library, with its #[test] functions, and run them
        #[arg(long, group = "mode")]
        tests: bool,
        /// Only compile the last crate, a program, to .tmp/proofs/NAME-unproved. This proves nothing
        #[arg(long, group = "mode")]
        unproved: bool,
        /// Only write what the foreign code of the last crate is linked with, to .tmp/proofs/NAME.foreign. This proves nothing
        #[arg(long, group = "mode")]
        foreign: bool,
        /// Add the last crate to this result of that link, and write .tmp/proofs/NAME, whose proof rests on axioms
        #[arg(long, value_name = "FILE", conflicts_with_all = ["write", "check", "executable", "o3", "tests", "foreign"])]
        image: Option<PathBuf>,
        /// Take the contracts of this crate's or module's foreign functions as axioms, and list them in NAME.axioms
        #[arg(
            long,
            value_name = "PATH",
            requires = "image",
            conflicts_with = "unproved"
        )]
        axiom: Vec<String>,
        /// Put programs and MIR into this folder instead of .tmp/proofs, such as for a run beside others
        #[arg(long, value_name = "FOLDER")]
        out: Option<PathBuf>,
        /// Print just what Rattle prints
        #[arg(long, conflicts_with = "json")]
        raw: bool,
    },
    /// Find lemmas, specs and contracts of the pinned Rattle's libraries by name, each with the line that imports it
    ///
    /// Reads only that checkout, and proves nothing. Exits with 1 if it finds none.
    Lookup(lookup::Lookup),
    /// Format `.rt` files with Rattle's own formatter and `.antt` files with AnTT's. This proves nothing
    ///
    /// Without a PATH, formats the files that this branch changed. Leaves alone what `snek ffi` writes. If a formatter refuses a file,
    /// this names it, writes nothing and exits with 1.
    Fmt(fmt::Fmt),
    /// Say what each crate is proven, tested or tried as, without running anything
    Status {
        #[command(flatten)]
        chosen: Chosen,
        /// Only for mir, x86_64-linux, mir2llvm-hosted or trial
        #[arg(long)]
        target: Option<Target>,
    },
    /// Say why the steps of the last run here ran or were reused, and which inputs had changed
    Explain {
        #[command(flatten)]
        chosen: Chosen,
        /// Only for mir, x86_64-linux, mir2llvm-hosted or trial
        #[arg(long)]
        target: Option<Target>,
    },
    /// Get the MIR that this host lacks over HTTPS, so that it can build and test the Rust. This proves nothing
    ///
    /// Fails if Git has it of other sources than these, or if the store lacks it. Without a CRATE, gets that of all programs
    /// that we translate.
    Fetch {
        #[arg(value_name = "CRATE")]
        crates: Vec<String>,
        /// Also get each commit that the root's `snek.toml` pins as `[external]`, for what reads the sources behind the MIR
        #[arg(long)]
        sources: bool,
    },
    /// Upload the MIR that this host proved, for others to fetch
    ///
    /// Never replaces any. Without a CRATE, uploads that of all programs that we translate.
    Upload {
        #[arg(value_name = "CRATE")]
        crates: Vec<String>,
        /// Check public availability without credentials
        #[arg(long)]
        check: bool,
    },
    /// Find where each statement of a program is written, for `snek c --debug`, and write the hash of that to its lines.sha256. This proves nothing
    ///
    /// Needs its MIR as `snek prove --write` wrote it. From then on `prove` with --write or --check does the same for it.
    Lines {
        #[arg(value_name = "CRATE", required = true)]
        crates: Vec<String>,
    },
    /// Look into the package of a program that we translate, which has the hash that Git has
    #[command(subcommand)]
    Inspect(cmd::inspect::Inspect),
    /// List the programs that we translate, or the folders of the crates that this one is proved with, its own last
    List {
        #[arg(value_name = "CRATE")]
        program: Option<String>,
        /// Only the programs that `prove --write --stale` would prove. Writes nothing to their folders
        ///
        /// Fails if this host lacks the MIR that `snek ffi` writes one of them from.
        #[arg(long, conflicts_with = "program")]
        stale: bool,
    },
    /// Compare ports with what they were ported from, on random inputs. This proves nothing
    ///
    /// Gets each original from its pinned commit. Exits with 1 if any differs.
    Parity(oracle::Parity),
    /// Pick the cases in `mir/cases.txt` again, and record what the originals answer to them
    ///
    /// Those reach all the code that random inputs do. The interpreter answers the others in `prove --write`, which fails if it
    /// answers one of an original's otherwise. Without a CRATE, does so for all. This needs x86-64 Linux.
    Record {
        #[arg(value_name = "CRATE")]
        crates: Vec<String>,
    },
    /// List the files that changed in their repositories since we ported them, or are gone
    ///
    /// Exits with 1 if there are any, or if it can't tell. Without a CRATE, checks those of all.
    Drift {
        #[arg(value_name = "CRATE")]
        crates: Vec<String>,
    },
    /// Get the original that a folder in parity/ builds, such as parity/wire, into .tmp/, for what else runs there
    Upstream {
        #[arg(value_name = "FOLDER")]
        harness: String,
    },
    /// Start a repository with a small crate for Rattle to prove
    ///
    /// Writes a snek.toml, the crate in rattle/, and what .gitignore and .gitattributes need, and runs `git init` where no
    /// repository of Git's is. It replaces no file of a project.
    Init(cmd::init::Init),
    /// Get the pinned Rattle and its proven standard library, and bootstrap the runner on each proving host
    ///
    /// That is 450 MB over public HTTPS. x86-64 Linux, ARM64 Linux and ARM64 macOS prove with them. Outside a repository, the
    /// pins are those that this `snek` has.
    Toolchain {
        #[command(flatten)]
        selection: Selection,
        /// Get nothing, and exit with 0 if this `snek` proves on this host, or with 1 if not. This needs no repository
        #[arg(long)]
        can_prove: bool,
        /// Get LLVM 23 and Binaryen 133 instead, which `c`, `js`, `ffi pack` and hosted executables otherwise get when PATH lacks them
        #[cfg(feature = "llvm")]
        #[arg(long, conflicts_with_all = ["can_prove", "unsafe_rust_runner", "runner"])]
        llvm: bool,
        /// Get both
        #[cfg(feature = "llvm")]
        #[arg(long, conflicts_with_all = ["can_prove", "llvm"])]
        all: bool,
    },
    /// Print the pins of Rattle for a shell to evaluate, or the commit of one, such as moq.wire
    Pins { name: Option<String> },
    /// Test the Rust of our crates, and those that use it, on this host, on others that it can be, and with sanitizers
    ///
    /// A crate that passed before with the same Rust, tests, tools and flags isn't tested again. Without a CRATE, tests all, and
    /// without a TARGET, on each but miri, which takes minutes, and interp, which `just ci` does with `prove --check`. A Rust
    /// crate that passes is tested, and no proof covers it.
    ///
    /// host is the tests in debug and in release, and those of each set of vector registers. asan finds overflows and leaks,
    /// tsan data races, and miri undefined behavior and leaks. wasm32 and armv7 have 32 bits. interp has Rattle's own interpreter
    /// give again the answers that all of these compare with, and needs the toolchain.
    #[cfg(all(unix, feature = "rs"))]
    Test(tester::Words),
    /// Measure programs that we translate, using the selected executable backend
    ///
    /// Runs each function that the interpreter runs, over its recorded inputs, and fails unless it gives the interpreter's
    /// answers. Counts instructions in Valgrind, the same on each host. A speed is measured, and never proven.
    #[cfg(feature = "rs")]
    Bench(measure::Bench),
    /// Bootstrap through Rust and LLVM, beside Rattle's own compiler: what writes, measures or inspects the Rust that
    /// `mir2rs` makes of MIR
    ///
    /// That Rust is tested, and no proof covers it.
    #[cfg(feature = "rs")]
    Rs {
        #[command(subcommand)]
        task: rs::Task,
    },
    /// Compile proven crates into one wasm32 web package. The translation and glue are only tested.
    #[cfg(feature = "llvm")]
    Js(js::Task),
    /// Write bindings and the Rattle functions that C or CPython calls
    ///
    /// Prove the generated MIR with `snek prove`. The translation and foreign bindings are tested.
    #[cfg(feature = "ffi")]
    Ffi(ffi::Task),
    /// Make a shared and a static library that C calls, of the MIR of proven crates, by LLVM and with no Rust
    ///
    /// Needs the shell that `just c` opens. It is tested, and no proof covers it.
    #[cfg(feature = "llvm")]
    C(c::Task),
    /// Validate LLVM IR against the MIR of [rs] exports with Z3 and Bitwuzla, before optimization
    #[cfg(feature = "tv")]
    Tv(tv::Task),
    /// Plan and bump the next release of a Cargo workspace
    ///
    /// The `[release]` of the snek.toml at the repository's root has its ceilings, groups and hooks. All of this is tested, and no
    /// proof covers it.
    #[cfg(feature = "release")]
    #[command(subcommand)]
    Release(snek_release::Command),
    /// Tidy the cache that all checkouts of this host share
    #[command(subcommand)]
    Cache(cmd::cache::Cache),
}

#[derive(Args, Default)]
struct Selection {
    /// Bootstrap with Rust. This isolates receipts and forbids publication.
    #[arg(long, conflicts_with = "runner")]
    unsafe_rust_runner: bool,
    /// Use this host's runner executable. Publication requires the installed digest.
    #[arg(long, value_name = "PATH")]
    runner: Option<PathBuf>,
}

impl Selection {
    fn unverified(&self) -> Option<&'static str> {
        self.unsafe_rust_runner.then_some(if is_native() {
            "unverified (x86-64 rust override)"
        } else {
            "unverified (ARM64 rust override)"
        })
    }

    fn root(&self, cache: &Path, publish: bool) -> Result<PathBuf> {
        if self.unverified().is_some() {
            ensure!(
                !publish,
                "--unsafe-rust-runner refuses --write and --upload"
            );
            return Ok(cache.join("unsafe-rust-runner"));
        }
        if self.runner.is_some() && !publish {
            return Ok(cache.join("custom-runner"));
        }
        Ok(cache.to_owned())
    }
}

#[derive(Args)]
struct Chosen {
    #[command(flatten)]
    selection: Selection,
    #[arg(value_name = "CRATE")]
    crates: Vec<String>,
    /// Print everything as JSON
    #[arg(long)]
    json: bool,
}

/// What to do with the MIR and the answers of the programs that we translate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answers {
    Skip,
    /// Write the MIR's hash and the rest beside the program.
    Write,
    /// Write local MIR before any inputs exist for the case picker.
    Bootstrap,
    /// Compare them with what is there.
    Check,
}

/// What came before a program was proved, for the files beside it.
struct Before {
    folder: String,
    sources: String,
    cases: Vec<Case>,
}

/// What became of the files beside a program.
#[derive(Default)]
struct Kept {
    wrote: Vec<String>,
    deleted: Vec<String>,
    differs: Vec<String>,
    outdated: BTreeSet<String>,
}

#[derive(Debug)]
struct Undeclared(String);

impl std::fmt::Display for Undeclared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Undeclared {}

/// Keep the previous exports hidden throughout both passes. The hosted build can then
/// restore an identical executable, while a failed proof still retires stale files.
#[derive(Default)]
struct HostedProof {
    keys: BTreeSet<snek::Digest>,
    older: Older,
    /// Issued by the runner. The link may name its checked assumptions but cannot change a verdict.
    lines: Vec<Line>,
}

/// Which crates a plan is about, by what runs it.
enum Group<'a> {
    /// The runner of this host drives it, if it has one.
    Native,
    /// The same for the proofs of the hosted ones, with no executable. It notes the keys of the steps that prove.
    ProofOfHosted(&'a mut HostedProof),
    /// Their hosted steps. Given those keys, the Rust drives them and proves nothing itself.
    Hosted(Option<HostedProof>),
}

/// The keys of the steps that proved something in this session.
fn proof_keys(session: &Session<'_>) -> BTreeSet<snek::Digest> {
    let proofs = session.plan().steps().filter(|it| {
        it.1.kind.proof().is_some()
            && matches!(session.state(it.0), State::Passed(_) | State::Reused(_))
    });
    let keys = proofs.filter_map(|it| session.resolved(it.0));
    keys.map(|it| it.key).collect()
}

/// Refuses a session that proved anything itself, or that rests on a proof with none of these keys.
fn only_reuses(session: &Session<'_>, proved: &BTreeSet<snek::Digest>) -> Result<()> {
    for (id, step) in session.plan().steps() {
        let key = session.resolved(id).map(|it| it.key);
        ensure!(
            step.kind.proof().is_none()
                || matches!(session.state(id), State::Reused(_))
                    && key.is_some_and(|it| proved.contains(&it)),
            "the runner didn't prove {} as the hosted steps got it. If no file changed meanwhile, that is a bug in `snek`",
            step.name()
        );
    }
    Ok(())
}

/// All that a command needs of this checkout and host.
struct Host {
    repo: Repo,
    /// An explicit --out also requests MIR copies during a check.
    out: Option<PathBuf>,
    manifest: Manifest,
    externals: Externals,
    mirs: Mirs,
    lines: Mirs,
    store: Store,
    /// The hashes of this checkout's files, for looks.
    seen: Seen,
    sandbox: Sandbox,
    library: Library,
    /// What decides instead of this, if it is there.
    runner: Option<Program>,
    toolchain: Toolchain,
    budget: usize,
    logic: Logic,
    tools: Tools,
    #[cfg(feature = "llvm")]
    hosted: Option<hosted_llvm::Builder>,
    /// Command-line override for the selected crates, independent of the host's proof backend.
    hosted_requested: bool,
}

/// The root passed to the crate's own bodies step distinguishes a program
/// from a library even when its foreign contracts preclude a verdict.
fn proof_program<'a>(plan: &'a Plan, aim: &'a Aim) -> Option<&'a str> {
    if !matches!(aim.claim, Claim::Proven { .. } | Claim::Conditional { .. }) {
        return None;
    }
    let bodies = aim
        .needs
        .iter()
        .filter_map(|id| plan.step(*id))
        .find(|step| step.kind == Kind::Bodies && step.crate_name == module_name(&aim.folder))?;
    bodies
        .command
        .last()?
        .ends_with("/src/main.rt")
        .then_some(bodies.crate_name.as_str())
}

/// Retire the executable, MIR and axiom list together. Even a failed run
/// or a replacement without assumptions must leave no old claims beside it.
fn take_outputs(plan: &Plan, out: &Path, group: &Group<'_>) -> Result<Older> {
    let exports = plan
        .exports()
        .iter()
        .map(|it| it.name.trim_end_matches(".mir").trim_end_matches(".axioms"));
    let programs = plan
        .aims()
        .iter()
        .filter_map(|aim| proof_program(plan, aim));
    let mut older = Older::default();
    for program in exports.chain(programs).collect::<BTreeSet<_>>() {
        older.take(&out.join(program))?;
        if !program.contains('.') {
            older.take(&out.join(format!("{program}.mir")))?;
            older.take(&out.join(format!("{program}.axioms")))?;
        }
    }
    // The proof pass must also retire the hosted pair before it can fail.
    // A native image verdict has its own list even when it precedes a hosted build.
    for aim in plan.aims() {
        if let Claim::Conditional { axioms, .. } = &aim.claim
            && (axioms.is_none() || matches!(group, Group::ProofOfHosted(_)))
            && let Some(program) = proof_program(plan, aim)
        {
            older.take(&out.join(format!("{program}-unproved")))?;
            older.take(&out.join(format!("{program}-unproved.axioms")))?;
        }
    }
    Ok(older)
}

impl Host {
    fn open() -> Result<Self> {
        Host::at(Repo::find()?)
    }

    /// The same for this checkout, or for a commit's files.
    fn at(repo: Repo) -> Result<Self> {
        Host::with(repo, Policy::Reuse, &Selection::default(), false, false)
    }

    /// The same for steps with this policy. With `OnlyLook`, none can run. One that publishes checks the whole library first.
    fn with(
        repo: Repo,
        policy: Policy,
        selection: &Selection,
        publish: bool,
        hosted_requested: bool,
    ) -> Result<Self> {
        ensure!(
            can_prove(),
            "this `snek` can't run the pinned Rattle on this host. x86-64 Linux, ARM64 Linux and ARM64 macOS can with the `llvm` feature"
        );
        let manifest = repo.manifest()?;
        let caches = caches()?;
        let pins = Repo::pins(manifest.root(), &caches)?;
        let root = selection.root(&caches.join("snek"), publish)?;
        if publish {
            ensure!(
                std::env::var_os("SNEK_SEED_CACHE").is_none_or(|it| it.is_empty()),
                "SNEK_SEED_CACHE refuses --write and --upload"
            );
        }
        let store = Store::open(&root, SystemTime::now())?;
        store.toolchain(&pins.commit)?;
        // A run with a cache of its own still uses the toolchain in this one, which a cleanup would else take from it.
        let shared = caches.join("snek");
        if root != shared {
            Store::open(&shared, SystemTime::now())?.toolchain(&pins.commit)?;
        }
        ensure!(
            toolchain::is_here(&pins),
            "the pinned Rattle isn't here; run `snek toolchain`"
        );
        ensure_host_compiler_arch(&pins.stdlib.join("rattle"))?;
        let (manifest, externals) = external::resolve(manifest, &caches.join("snek"), &[])?;
        #[cfg(feature = "llvm")]
        let hosted = (hosted_requested
            || hosted_llvm::use_hosted()
            || manifest.crates().any(|folder| manifest.hosted(folder)))
        .then(|| {
            hosted_llvm::Builder::new(
                caches.join("snek").join("hosted"),
                tools_bundle::ToolsBundle::of(Some(manifest.root()), caches.join("snek")),
            )
        })
        .transpose()?;
        let need_image_tools = manifest
            .crates()
            .any(|folder| manifest.foreign(folder).is_some());
        let budget = jobs::proof_budget(drive::HEAVY, drive::BUDGET)?;
        let sandbox =
            Sandbox::new_with_images(&caches, &pins, need_image_tools, jobs::interpreter_cores()?)?;
        let check = match policy {
            Policy::OnlyLook => Check::Never,
            Policy::Reuse if !publish => Check::BeforeReuse,
            _ => Check::First,
        };
        let runner = Program::open(&repo, &store, &sandbox, &pins, check, selection, publish)?;
        let seen = repo.seen();
        let library = Library::new(pins);
        let pins = &library.pins;
        match (check, &runner) {
            // It reads all of it itself, before it does anything. Of a hosted plan, `drive` does before the first step.
            (Check::First, Some(_)) => {}
            (Check::First, None) => library.confirm()?,
            // Each file with the same stamp counts as read. Before a step that others may reuse, the runner or `drive` reads the bytes.
            _ => {
                library.look(&seen)?;
                // Without it, the next run reads those files again.
                let _ = seen.save(|_| true);
            }
        }
        let toolchain = Toolchain {
            compiler: pins.compiler,
            stdlib: pins.stdlib_hash.clone(),
            checkout: pins.commit.clone(),
            worker: sandbox.worker_digest(),
            image_tools: sandbox.image_tools_digest(),
            sandbox: sandbox.digest(),
        };
        Ok(Host {
            manifest,
            externals,
            mirs: Mirs::new(&root, mir::Kind::Mir),
            lines: Mirs::new(&root, mir::Kind::Lines),
            logic: repo::logic(pins)?,
            tools: repo::tools(pins, &store)?,
            out: None,
            repo,
            store,
            seen,
            sandbox,
            library,
            runner,
            toolchain,
            budget,
            #[cfg(feature = "llvm")]
            hosted,
            hosted_requested,
        })
    }

    fn budget(&self) -> usize {
        self.budget
    }

    fn crates(&self) -> Crates<'_> {
        Crates {
            repo: &self.repo,
            manifest: &self.manifest,
            externals: &self.externals,
        }
    }

    /// Only hosts that cannot link native images may omit the foreign verdict.
    fn hosted_by_default(&self) -> bool {
        !self.tools.native_x64
    }

    fn hosted_for(&self, folder: &str) -> bool {
        self.hosted_requested || self.hosted_by_default() || self.manifest.hosted(folder)
    }

    fn hosted_chain(&self, chain: &Chain) -> bool {
        let folder = chain.folders.last().and_then(|it| self.crates().ours(it));
        self.hosted_for(folder.unwrap_or_default())
    }

    /// Whether this host still has the MIR and the lines that Git has the hashes of, which a whole run would leave here.
    fn has_kept(&self) -> bool {
        let folders: Vec<_> = self.manifest.kept().map(|it| it.1.to_owned()).collect();
        let kinds = [
            (mir::Kind::Mir, &self.mirs),
            (mir::Kind::Lines, &self.lines),
        ];
        kinds.into_iter().all(|(kind, mirs)| {
            committed(&self.repo, &self.manifest, &folders, kind)
                .is_ok_and(|it| it.values().all(|it| mirs.renew(*it)))
        })
    }

    /// This folder in rattle/, after those that it uses.
    fn chain(&self, folder: &str) -> Result<Chain> {
        self.crates().chain(folder)
    }

    /// Each crate that there is.
    fn all(&self) -> Result<Vec<Chain>> {
        self.manifest.crates().map(|it| self.chain(it)).collect()
    }

    /// The folder in rattle/ of the last of these crates, with its foreign code, if its `snek.toml` has any.
    fn declared<'a>(&'a self, chain: &'a Chain) -> Option<(&'a str, &'a snek::manifest::Foreign)> {
        let folder = self.crates().ours(chain.folders.last()?)?;
        Some((folder, self.manifest.foreign(folder)?))
    }

    /// Only standalone executable requests change a foreign proof's backend on
    /// x86. The native runner still checks images for status, MIR and bootstrap.
    fn use_hosted(&self, chain: &Chain, mode: &Mode, answers: Answers) -> bool {
        if self.hosted_by_default() {
            return true;
        }
        if !self.hosted_chain(chain) {
            return false;
        }
        match mode {
            Mode::Prove { executable: None } => {
                self.declared(chain).is_none()
                    && chain.program.as_ref().is_some_and(|folder| {
                        answers != Answers::Skip || self.has_contracts(folder)
                    })
            }
            Mode::Foreign | Mode::Joined { .. } => false,
            _ => true,
        }
    }

    /// Resolve the requested operation once, against the backend of this batch.
    /// A [foreign.hosted] declaration only supplies inputs to an explicit build.
    fn mode_for(
        &self,
        chain: &Chain,
        request: &Mode,
        hosted: bool,
        reader: Reader<'_>,
    ) -> Result<Mode> {
        let Some((folder, foreign)) = self.declared(chain) else {
            return Ok(request.clone());
        };
        match request {
            Mode::Prove { .. } if !hosted => {
                let (image, missing) = self.repo.foreign(folder, foreign, &self.store, reader)?;
                ensure!(
                    matches!(reader, Reader::Look(_)) || missing.is_empty(),
                    "{folder}/snek.toml names what isn't there: {}",
                    missing.join(", ")
                );
                Ok(Mode::Linked(image))
            }
            Mode::Prove { executable: None } => Ok(Mode::HostedLinked { executable: None }),
            Mode::Prove {
                executable: Some(_),
            }
            | Mode::Unproved
                if hosted =>
            {
                let declared = foreign.hosted.as_ref().with_context(|| format!(
                    "{folder}/snek.toml: --hosted needs [foreign.hosted] to link a [foreign] program"
                ))?;
                let build = |level| HostedExecutable {
                    entry: declared.entry.as_deref().unwrap_or("main").to_owned(),
                    level,
                };
                Ok(match request {
                    Mode::Prove { executable } => Mode::HostedLinked {
                        executable: executable.map(build),
                    },
                    _ => Mode::HostedUnproved(build(Level::Default)),
                })
            }
            Mode::Entry { .. } if hosted => {
                bail!("{folder}: hosted foreign entry builds require the full main package")
            }
            _ => Ok(request.clone()),
        }
    }

    /// The same standing of this folder with the names of its axioms, if it has a list of them, or if C has functions in the place of
    /// proven bodies. `keep_answers` compares the contracts of those with their list.
    fn named(&self, folder: &str, standing: Standing) -> Result<Standing> {
        let ours = self.repo.inside(folder);
        let c = ours.and_then(|it| self.manifest.c(it));
        if let (Standing::Proven(it), Some(c)) = (&standing, c)
            && it.mir().is_some()
            && !c.imports.is_empty()
        {
            let path = self
                .repo
                .root
                .join(folder)
                .join(rattle_lower::binding::AXIOMS);
            // A proof of it says what belongs there.
            if !path.exists() {
                return Ok(Standing::rejected());
            }
            let list = fs::read(path)?;
            let axioms = c.imports.keys().cloned().collect();
            return Ok(standing.with_imports(axioms, snek::Digest::of(&list)));
        }
        let list = match &standing {
            Standing::Conditional(it) => it.list(),
            _ => None,
        };
        let Some(list) = list else {
            return Ok(standing);
        };
        let list = fs::read_to_string(self.store.file(list)?)?;
        Ok(standing.named(&list)?)
    }

    /// What is known of a crate, with what its Rust is worth beside its MIR.
    fn line(
        &self,
        folder: String,
        target: Option<Target>,
        settled: Result<Standing, ledger::LedgerRejection>,
    ) -> Line {
        let ours = self.repo.inside(&folder);
        let rs = ours.and_then(|it| self.manifest.rs(it));
        let has_stand_ins = rs.is_some_and(|it| !it.stand_ins.is_empty());
        let unchecked = self.hosted_by_default()
            && target == Some(Target::Mir)
            && ours.is_some_and(|it| self.manifest.foreign(it).is_some());
        let mut line = Line::new(folder, target, settled).with_rust(has_stand_ins);
        line.foreign_image_unchecked = unchecked;
        line
    }

    /// Whether the translation of this folder's program takes contracts as given that its proof doesn't show, or could run what is only
    /// for proofs.
    fn has_contracts(&self, folder: &str) -> bool {
        let own = self.repo.folder(folder);
        let chain = self.manifest.chain(folder).unwrap_or_default();
        self.manifest.c(folder).is_some_and(|it| {
            !it.imports.is_empty() || own.join(rattle_lower::binding::AXIOMS).exists()
        }) || self.manifest.rs(folder).is_some_and(|it| {
            !it.stand_ins.is_empty() || own.join(rattle_lower::stand_ins::AXIOMS).exists()
        }) || chain.iter().any(|it| self.manifest.is_model_only(it))
    }

    /// Compares those contracts with the files of axioms beside the program, whose package was just printed.
    fn check_contracts(&self, folder: &str, package: Package) -> Result<()> {
        let own = self.repo.folder(folder);
        let models = self.manifest.model_only();
        let checked = if let Some(c) = self.manifest.c(folder) {
            let binding = rattle_lower::binding::Binding::from(c);
            // The facade declares the complete driver boundary. Host glue also declares functions used only by its models.
            let complete = match self.manifest.facade(folder) {
                Some(_) => binding.check_facade(&package.interface),
                None => Ok(()),
            };
            complete
                .and_then(|()| binding.verify(&own, &package.program, &package.interface))
                .and_then(|binding| {
                    let exports = self.manifest.wanted(folder).unwrap_or_default().exports;
                    rattle_lower::stand_ins::check_models(
                        &package,
                        Some(&binding),
                        &exports,
                        &models,
                    )
                })
        } else if self.manifest.rs(folder).is_some() {
            rattle_lower::library::Library::check(&own, package, models)
        } else {
            let js = self.manifest.js(folder).map(|it| &it.exports);
            let exports: Vec<_> = js.into_iter().flat_map(|it| it.keys().cloned()).collect();
            rattle_lower::stand_ins::check_models(&package, None, &exports, &models)
        };
        checked.map_err(|it| anyhow::anyhow!("{}: {it}", self.repo.path(folder)))
    }

    /// The same for a run that keeps nothing else of the program.
    fn check_printed(&self, session: &Session<'_>, folder: &str) -> Result<()> {
        let path = self.repo.path(folder);
        let printed = session.plan().aims().iter().find_map(|it| match &it.claim {
            Claim::Answered { printed, .. } if it.folder == path => Some((it, printed)),
            _ => None,
        });
        let (aim, (step, name)) = printed.with_context(|| {
            format!("{path} takes contracts as given, and nothing here prints its MIR to compare them with")
        })?;
        // What failed is in the outcome.
        if ledger::settle(session, aim)? != Standing::Answered {
            return Ok(());
        }
        let outputs = session.outputs(*step).and_then(|it| it.get(name));
        let digest = outputs.with_context(|| format!("{name} is gone"))?;
        let package = Package::read(&fs::read(self.store.file(*digest)?)?)
            .map_err(|it| anyhow::anyhow!("the print step gave {it}"))?;
        self.check_contracts(folder, package)
    }

    /// The crates of these chains that Git doesn't have whole.
    fn generated<'a>(&'a self, chains: impl IntoIterator<Item = &'a Chain>) -> BTreeSet<&'a str> {
        let folders = chains.into_iter().flat_map(|it| &it.folders);
        let ours = folders.filter_map(|it| self.crates().ours(it));
        glue::among(&self.manifest, ours)
    }

    /// Check the same snapshot the planner reads, including generated crates. A dependency's
    /// program-only sources are absent when it is used as a library.
    fn undeclared(&self, crates: &[Crate]) -> Result<Option<String>> {
        let Some((last, libraries)) = crates.split_last() else {
            return Ok(None);
        };
        if !last.files.contains_key("src/main.rt") {
            return Ok(None);
        }
        for one in libraries.iter().chain([last]).filter(|it| it.is_foreign) {
            for (path, digest) in &one.files {
                if path.starts_with("src/")
                    && (one.folder == last.folder || !one.of_program.contains(path))
                    && needs_image(&fs::read(self.store.file(*digest)?)?)
                {
                    return Ok(Some(format!(
                        "{} calls foreign code in {}/{path}, but its snek.toml has no [foreign] image",
                        last.name(),
                        one.folder
                    )));
                }
            }
        }
        Ok(None)
    }

    /// Reads a chain for steps that may run.
    fn read(&self, chain: &Chain, known: &mut BTreeMap<PathBuf, Crate>) -> Result<Vec<Crate>> {
        self.crates().read(chain, known, Reader::Run(&self.store))
    }

    /// Plans this for each crate that has a record of it, or for all if it is about proofs, without running it.
    fn standings(
        &self,
        chosen: &[String],
        target: Option<Target>,
    ) -> Result<(Vec<Line>, BTreeMap<String, String>)> {
        let targets: Vec<_> = Target::ALL
            .into_iter()
            .filter(|it| target.is_none_or(|only| *it == only))
            .filter(|it| *it != Target::Linux || !self.hosted_by_default())
            .collect();
        let chains = if chosen.is_empty() {
            self.all()?
        } else {
            self.crates().chains(chosen, Folders::Each)?
        };
        // What this host can't write again, as it lacks the MIR for that, is unknown here.
        let failed = glue::try_write(&self.repo, &self.manifest, &self.generated(&chains));
        for why in failed.values().collect::<BTreeSet<_>>() {
            eprintln!("{why}");
        }
        let (chains, unknown): (Vec<_>, Vec<_>) = chains.into_iter().partition(|it| {
            let mut own = self.generated([it]).into_iter();
            own.all(|it| !failed.contains_key(it))
        });
        // Hosted test records live under isolated keys. Keep them out of the MIR plan.
        let mut regular = (
            Plan::new().for_hosted(self.hosted_by_default()),
            Asks::default(),
            Vec::new(),
        );
        let mut hosted = (Plan::new().for_hosted(true), Asks::default(), Vec::new());
        let (mut folders, reader) = (BTreeMap::new(), Reader::Look(&self.seen));
        let mut known = self.crates().read_all(&chains, reader)?;
        for chain in &chains {
            let crates = self.crates().read(chain, &mut known, reader)?;
            let Some(last) = crates.last() else { continue };
            folders.extend(
                crates
                    .iter()
                    .map(|it| (it.name().to_owned(), it.folder.clone())),
            );
            for target in &targets {
                // Most crates have no hosted tests. Keep native status on its normal path.
                if *target == Target::Hosted
                    && !self.hosted_chain(chain)
                    && self.repo.record(&last.folder, *target)?.is_none()
                {
                    continue;
                }
                let mode = match target {
                    Target::Mir => self.mode_for(
                        chain,
                        &Mode::Prove { executable: None },
                        self.hosted_by_default(),
                        reader,
                    )?,
                    Target::Linux | Target::Hosted if last.files.contains_key("src/lib.rt") => {
                        Mode::Tests
                    }
                    Target::Trial => match self.repo.record(&last.folder, *target)? {
                        Some(record) => Mode::Trial { only: record.only },
                        None => continue,
                    },
                    _ => continue,
                };
                let tests;
                let inputs = if mode == Mode::Tests
                    && let Some(folder) = chain.folders.last().and_then(|it| self.crates().ours(it))
                    && last.files.contains_key("src/main.rt")
                {
                    let library = self.crates().library_chain(folder)?;
                    tests = self.crates().read(&library, &mut known, reader)?;
                    &tests
                } else {
                    &crates
                };
                let (plan, asks, wanted) = if *target == Target::Hosted {
                    &mut hosted
                } else {
                    &mut regular
                };
                plan.add(inputs, &mode, &self.logic, &self.tools, None)?;
                asks.note(plan, inputs, &mode, self.declared(chain).map(|it| it.1))?;
                wanted.push((last.folder.clone(), *target, plan.newest()));
            }
        }
        let mut lines = Vec::new();
        for (plan, asks, wanted) in [regular, hosted] {
            if wanted.is_empty() {
                continue;
            }
            let session = Session::new(
                &plan,
                self.toolchain.clone(),
                Policy::OnlyLook,
                self.budget(),
            );
            let record = |aim: &Aim| {
                let target = ledger::target_of(&aim.claim);
                target.map_or(Ok(None), |it| self.repo.record(&aim.folder, it))
            };
            let (session, _, verdicts) =
                self.drive(session, Action::Status, &asks, &folders, record)?;
            if let Some(it) = &verdicts {
                it.refuse_wrong(&plan)?;
            }
            for (folder, target, at) in wanted {
                let aim = plan.aims().get(at).context("every plan has an aim")?;
                let mut settled = ledger::standing(&session, aim, None);
                // What the last run showed says nothing more of one that holds, and takes a while to read.
                if settled.as_ref().is_ok_and(|it| !it.is_good())
                    && let Some(record) = self.repo.record(&folder, target)?
                {
                    settled = ledger::standing(&session, aim, Some(&record));
                }
                // Compare the MIR verdict before adding the conditions of a C library's imports.
                if let (Some(it), Ok(standing)) = (&verdicts, &settled) {
                    it.agree(&plan, at, standing)?;
                }
                let settled = match settled {
                    Ok(it) => Ok(self.named(&folder, it)?),
                    Err(why) => Err(why),
                };
                // Nobody tested most crates.
                if settled != Ok(Standing::Unknown) || target == Target::Mir {
                    lines.push(self.line(folder, Some(target), settled));
                }
            }
        }
        // Without it, the next look reads those files again.
        let _ = self.seen.save(|_| true);
        if targets.contains(&Target::Mir) {
            let unknown = unknown.iter().filter_map(|it| it.folders.last());
            let unknown = unknown.filter_map(|it| Some(self.repo.path(self.crates().ours(it)?)));
            lines.extend(unknown.map(|it| self.line(it, Some(Target::Mir), Ok(Standing::Unknown))));
        }
        Ok((lines, folders))
    }

    /// Runs what this session wants: with the runner, which also says what it shows of each claim, if there is one for this host.
    fn drive<'p>(
        &self,
        mut session: Session<'p>,
        action: Action,
        asks: &Asks,
        folders: &BTreeMap<String, String>,
        record: impl FnMut(&Aim) -> Result<Option<Record>>,
    ) -> Result<(Session<'p>, drive::Printed, Option<Verdicts>)> {
        let (store, sandbox) = (&self.store, &self.sandbox);
        // Only the Rust driver can invoke the hosted LLVM builder.
        let is_isolated = session.plan().needs_hosted_driver();
        let Some(program) = self.runner.as_ref().filter(|_| !is_isolated) else {
            let printed = self.drive_here(&mut session, folders)?;
            return Ok((session, printed, None));
        };
        let runner = Runner {
            program,
            action,
            crates: self.crates(),
            store,
            sandbox,
            folders,
        };
        let (printed, verdicts) = runner.run(&mut session, &self.toolchain, asks, record)?;
        Ok((session, printed, Some(verdicts)))
    }

    /// Runs a hosted plan or auxiliary steps with the Rust driver.
    fn drive_here(
        &self,
        session: &mut Session<'_>,
        folders: &BTreeMap<String, String>,
    ) -> Result<drive::Printed> {
        drive::run(session, self, folders)
    }

    /// Runs these, and writes the crates among them that Git doesn't have whole.
    ///
    /// If the MIR that those are written from is what this run makes, they are proved after the rest.
    fn run(
        &self,
        chains: &[Chain],
        mode: &Mode,
        policy: Policy,
        answers: Answers,
        o3: O3Options,
    ) -> Result<(Outcome, BTreeMap<String, String>)> {
        let generated = self.generated(chains);
        let (after, first): (Vec<_>, Vec<_>) =
            (chains.iter().cloned()).partition(|it| !self.generated([it]).is_empty());
        let can_write = || glue::can_write(&self.repo, &self.manifest, &generated, &self.mirs);
        let is_one = first.is_empty()
            || match answers {
                // The check fails if the run makes other MIR than Git has the hashes of. Without the MIR, the rest runs still.
                Answers::Skip | Answers::Check => can_write()?,
                Answers::Write | Answers::Bootstrap => generated.is_empty(),
            };
        if is_one {
            glue::write_all(&self.repo, &self.manifest, &generated)?;
            return self.run_at_once(chains, mode, policy, answers, o3);
        }
        let (mut outcome, mut folders) = self.run_at_once(&first, mode, policy, answers, o3)?;
        let written = match outcome.ok {
            true => glue::write_all(&self.repo, &self.manifest, &generated),
            false => Err(anyhow::anyhow!("they may depend on what failed")),
        };
        if let Err(why) = written {
            outcome.ok = false;
            outcome.notes.push(Note {
                step: "snek ffi".to_owned(),
                text: format!(
                    "{} not proved: {why:#}\n",
                    Vec::from_iter(generated).join(", ")
                ),
            });
            return Ok((outcome, folders));
        }
        let (then, own) = self.run_at_once(&after, mode, policy, answers, o3)?;
        outcome.extend(then);
        folders.extend(own);
        Ok((outcome, folders))
    }

    fn run_at_once(
        &self,
        chains: &[Chain],
        mode: &Mode,
        policy: Policy,
        answers: Answers,
        o3: O3Options,
    ) -> Result<(Outcome, BTreeMap<String, String>)> {
        // Keep generated sources in dependency order, then partition this batch.
        // In particular, even an explicit --hosted --check must leave [foreign]
        // images and their axiom lists with the native runner.
        let mut native = Vec::new();
        let mut hosted = Vec::new();
        for chain in chains {
            if self.use_hosted(chain, mode, answers) {
                hosted.push(chain);
            } else {
                native.push(chain);
            }
        }
        ensure!(
            hosted.is_empty() || !(o3.notes || o3.no_fallback),
            "--notes and --no-fallback apply only to Rattle's x86-64 -O3 backend, not hosted mir2llvm"
        );
        let (mut outcome, mut folders) = (Outcome::new(), BTreeMap::new());
        let mut add = |(then, own): (Outcome, BTreeMap<String, String>)| {
            outcome.extend(then);
            folders.extend(own);
        };
        if !native.is_empty() || hosted.is_empty() {
            add(self.run_group(&native, mode, policy, answers, o3, Group::Native)?);
        }
        if hosted.is_empty() {
            return Ok((outcome, folders));
        }
        // The Rust drives hosted builds, which the native runner doesn't know, and may not decide what is proven. So that
        // runner proves these first, and the hosted plan takes those very steps from it. It runs a plan without a build itself.
        let mut proved = None;
        if matches!(
            mode,
            Mode::Prove {
                executable: Some(_)
            }
        ) {
            // The proofs can take long, so what the build would refuse anyway ends this first.
            for chain in &hosted {
                self.mode_for(chain, mode, true, Reader::Run(&self.store))?;
                let folder = chain.folders.last().context("a chain has no program")?;
                ensure!(
                    self.repo.root.join(folder).join("src/main.rt").is_file(),
                    "{} is not a program",
                    folder
                        .strip_prefix(&self.repo.root)
                        .unwrap_or(folder)
                        .display()
                );
            }
            hosted_codegen_config(true)?;
            let mut checked = HostedProof::default();
            let proof = Mode::Prove { executable: None };
            let group = Group::ProofOfHosted(&mut checked);
            let done = self.run_group(&hosted, &proof, policy, Answers::Skip, o3, group)?;
            let is_proven = done.0.ok;
            add(done);
            if !is_proven {
                return Ok((outcome, folders));
            }
            proved = Some(checked);
        }
        add(self.run_group(&hosted, mode, policy, answers, o3, Group::Hosted(proved))?);
        Ok((outcome, folders))
    }

    /// The runner can copy helpers by digest but cannot invoke LLVM. A
    /// stale helper must never move the proofs into the Rust driver.
    fn printing_tools(&self, policy: Policy) -> Result<Tools> {
        let mut tools = self.tools.clone();
        let mut plan = Plan::new().for_hosted(true);
        let helpers = plan.printing_helpers(&tools);
        if !helpers.is_empty() {
            let made =
                measure_core::go(self, &plan, policy, self.budget(), &BTreeMap::new(), false)?;
            for (name, step) in helpers {
                let digest = made
                    .get(&step)
                    .and_then(|files| files.get(&format!("proofs/{name}")))
                    .with_context(|| format!("hosted build produced no {name} helper"))?;
                tools.hosted_helpers.insert(name.to_owned(), *digest);
            }
        }
        Ok(tools)
    }

    fn run_group(
        &self,
        chains: &[&Chain],
        mode: &Mode,
        policy: Policy,
        answers: Answers,
        o3: O3Options,
        mut group: Group<'_>,
    ) -> Result<(Outcome, BTreeMap<String, String>)> {
        let is_hosted = self.hosted_by_default() || matches!(group, Group::Hosted(_));
        let has_proof = matches!(group, Group::Hosted(Some(_)));
        let codegen = hosted_codegen_config(is_hosted)?;
        let (mut known, mut folders) = (BTreeMap::new(), BTreeMap::new());
        // Only a run that checks or publishes translated MIR needs Git's full file listing.
        let mut sources = (answers != Answers::Skip)
            .then(|| self.repo.sources())
            .transpose()?;
        let (mut befores, mut contracts) = (Vec::new(), Vec::new());
        let mut notes = Vec::new();
        let mut foreign_image_unchecked = false;
        let mut inputs = Vec::new();
        for chain in chains {
            // Before the crates are read, so that an edit after this shows below.
            let printing = match (&chain.program, &mut sources) {
                (Some(folder), Some(sources)) => {
                    let wanted = repo::wanted(&self.manifest, folder)?;
                    let cases = if answers == Answers::Bootstrap {
                        let cases = self.repo.cases(folder)?;
                        ensure!(
                            cases.is_empty(),
                            "{} already has cases; omit --bootstrap-cases",
                            self.repo.path(folder)
                        );
                        cases
                    } else {
                        self.repo.whole_cases(folder, &wanted)?
                    };
                    let mut inputs = BTreeMap::new();
                    for (function, short) in
                        wanted.interpreted.iter().zip(cases::functions(&wanted))
                    {
                        let own = cases::inputs(&cases, short);
                        inputs.insert(function.clone(), self.store.add_bytes(own.as_bytes())?);
                    }
                    let printing = Printing {
                        wanted,
                        cases: Some(inputs),
                    };
                    befores.push(Before {
                        folder: folder.clone(),
                        sources: sources.of(&self.manifest, folder)?,
                        cases,
                    });
                    Some(printing)
                }
                // One that keeps nothing still has to know what the translation takes as given.
                (Some(folder), None)
                    if matches!(mode, Mode::Prove { .. })
                        && !matches!(group, Group::ProofOfHosted(_))
                        && self.has_contracts(folder) =>
                {
                    contracts.push(folder.clone());
                    Some(Printing {
                        wanted: repo::wanted(&self.manifest, folder)?,
                        cases: None,
                    })
                }
                _ => None,
            };
            let crates = self.read(chain, &mut known)?;
            for it in &crates {
                let before = folders.insert(it.name().to_owned(), it.folder.clone());
                ensure!(
                    before.is_none_or(|before| before == it.folder),
                    "two crates are named {}",
                    it.name()
                );
            }
            let own = self.mode_for(chain, mode, is_hosted, Reader::Run(&self.store))?;
            if matches!(own, Mode::HostedLinked { .. }) && !has_proof {
                foreign_image_unchecked = true;
                if let Some(last) = crates.last() {
                    notes.push(Note {
                        step: last.name().to_owned(),
                        text: "its native image axioms require a verdict on x86-64 Linux\n"
                            .to_owned(),
                    });
                }
            }
            if matches!(own, Mode::Prove { .. })
                && self.declared(chain).is_none()
                && let Some(why) = self.undeclared(&crates)?
            {
                return Err(Undeclared(why).into());
            }
            inputs.push((crates, own, printing, self.declared(chain).map(|it| it.1)));
        }
        let prepare = |tools: &Tools| -> Result<_> {
            let mut plan = Plan::new()
                .for_hosted(is_hosted)
                .hosted_codegen(codegen.clone())
                .o3_options(o3.notes, o3.no_fallback);
            let mut asks = Asks::default();
            for (crates, own, printing, foreign) in &inputs {
                plan.add(crates, own, &self.logic, tools, printing.as_ref())?;
                asks.note(&plan, crates, own, *foreign)?;
            }
            Ok((plan, asks))
        };
        let (mut plan, mut asks) = prepare(&self.tools)?;
        let out = self
            .out
            .clone()
            .unwrap_or_else(|| self.repo.root.join(".tmp/proofs"));
        let older = take_outputs(&plan, &out, &group)?;
        // Retire every program's outputs before running even the first helper.
        // Replan from the same inputs with the built tools pinned by digest.
        if is_hosted && plan.needs_hosted_driver() && inputs.iter().any(|it| it.2.is_some()) {
            (plan, asks) = prepare(&self.printing_tools(policy)?)?;
        }
        drop(inputs);

        let toolchain = self.toolchain.clone();
        // A fresh run has made the proof afresh by now.
        let is_fresh = policy == Policy::Afresh && has_proof;
        let policy = if is_fresh { Policy::Reuse } else { policy };
        let mut session = Session::weighted(&plan, toolchain, policy, self.budget(), drive::weight);
        if is_fresh {
            for (id, step) in plan.steps() {
                if step.kind.proof().is_none() {
                    session.rerun(id);
                }
            }
        }
        if o3.notes {
            for (id, step) in plan.steps() {
                if step.command.iter().any(|word| word == "--notes") {
                    session.rerun(id);
                }
            }
        }
        let is_isolated = plan.needs_hosted_driver();
        ensure!(
            !is_isolated || !matches!(mode, Mode::Prove { .. }) || has_proof,
            "a hosted build cannot decide a proof without the runner's keys"
        );
        let action = Action::of(mode);
        let record = |aim: &Aim| {
            let target = ledger::target_of(&aim.claim);
            target.map_or(Ok(None), |it| self.repo.record(&aim.folder, it))
        };
        let (session, printed, verdicts) = self.drive(session, action, &asks, &folders, record)?;
        if let Some(it) = &verdicts {
            it.refuse_wrong(&plan)?;
        }
        let mut outcome = Outcome {
            foreign_image_unchecked,
            is_narrow: matches!(mode, Mode::Trial { only } if !only.is_empty()),
            notes,
            ..Outcome::new()
        };
        if let Group::Hosted(Some(proof)) = &mut group {
            only_reuses(&session, &proof.keys)?;
            outcome.crates.append(&mut proof.lines);
        }
        for (id, step) in plan.steps() {
            // Both the Rust driver and native replay record the final keys and outputs here.
            if answers == Answers::Check
                && step.kind.is_reusable()
                && let Some(outputs) = session.outputs(id)
            {
                let key = session
                    .resolved(id)
                    .context("a passing step has inputs")?
                    .key;
                outcome.dependencies.steps.insert(key);
                outcome.dependencies.objects.extend(outputs.values());
            }
            if step.command.first().map(String::as_str) == Some(snek::plan::HOSTED_BUILD)
                && let Some(list) = step.outputs.get(1)
                && let Some(digest) = session.outputs(id).and_then(|it| it.get(list))
            {
                let folder = folders
                    .get(&step.crate_name)
                    .context("missing hosted crate folder")?;
                let declaration = self
                    .manifest
                    .foreign(folder)
                    .and_then(|it| it.hosted.as_ref())
                    .context("missing [foreign.hosted] declaration")?;
                let names: Vec<_> = declaration.imports.keys().cloned().collect();
                outcome.notes.push(Note {
                    step: step.name(),
                    text: format!(
                        "verified {folder}/{} ({digest}), conditional on {}\n",
                        declaration.axioms,
                        names.join(", ")
                    ),
                });
                // A passing link (fresh or reused) checked exactly the exported list.
                // Only name an existing conditional result from the runner, without replacing a native verdict.
                if let Some(line) = outcome
                    .crates
                    .iter_mut()
                    .find(|it| it.folder == *folder && it.target == Some(Target::Mir))
                {
                    line.standing.name_hosted(names, *digest);
                }
            }
            let text = printed.texts.get(&id).cloned().unwrap_or_default();
            let broken = match session.state(id) {
                // The run before this one counted them.
                State::Reused(_) if has_proof && step.kind.proof().is_some() => continue,
                State::Reused(_) => {
                    outcome.reused = outcome.reused.saturating_add(1);
                    if step.command.first().map(String::as_str) == Some(snek::plan::HOSTED_BUILD) {
                        outcome.notes.push(Note {
                            step: step.name(),
                            text: drive::HOSTED_NOTE.to_owned(),
                        });
                    }
                    continue;
                }
                State::Passed(_) => {
                    outcome.ran.push(step.name());
                    // A build always notes that it proves nothing, which its result says too, and Cargo what it compiles.
                    let is_diagnostic =
                        o3.notes && step.command.iter().any(|word| word == "--notes");
                    let is_known = !is_diagnostic
                        && matches!(
                            step.kind,
                            Kind::Build | Kind::Object | Kind::Link | Kind::Image
                        );
                    if step.command.first().map(String::as_str) == Some(snek::plan::HOSTED_BUILD)
                        && !text.trim().is_empty()
                    {
                        outcome.notes.push(Note {
                            step: step.name(),
                            text,
                        });
                        continue;
                    }
                    // And what it says of its axioms is in their list.
                    let is_known = is_known
                        || (!is_diagnostic
                            && step.outputs.iter().any(|it| it.ends_with(".axioms")));
                    if !is_known && !text.trim().is_empty() {
                        outcome.notes.push(Note {
                            step: step.name(),
                            text,
                        });
                    }
                    continue;
                }
                State::Refused => None,
                State::Broken(why) => Some(why.clone()),
                _ => continue,
            };
            outcome.ran.push(step.name());
            let mut report = match step.kind {
                Kind::Test => goals::of_tests(&text),
                _ => goals::parse(&text),
            };
            if broken.is_none() && report.problems.is_empty() {
                let status = printed.statuses.get(&id);
                let status = *status.context("a step that refused has a status")?;
                let ended = report::ended(&step.name(), status, &step.command);
                report.unparsed.push(ended);
            }
            // Use the very source that this run saw, even if the checkout changed meanwhile.
            report::attach_sources(&mut report, |file| {
                let (name, path) = file.strip_prefix("crates/")?.split_once('/')?;
                let krate = known.get(&self.repo.root.join(folders.get(name)?))?;
                let source = self.store.file(*krate.files.get(path)?).ok()?;
                fs::read_to_string(source).ok()
            });
            report::move_outside(&mut report, &self.shown(&folders));
            let log = report::log(&self.repo, &step.name(), &text)?;
            // A plan's crate with its tests has its own name.
            let tested = step.crate_name.strip_suffix("-tests");
            outcome.failures.push(Failure {
                step: step.name(),
                crate_name: tested.unwrap_or(&step.crate_name).to_owned(),
                has_tests: tested.is_some(),
                broken,
                report,
                log,
                text,
            });
        }
        // Of the aims that are about one crate, the record is of the one that `status` would ask about.
        let mut recorded = BTreeMap::new();
        for (at, aim) in plan.aims().iter().enumerate() {
            let target = ledger::target_of(&aim.claim);
            // The native runner says this, if anything does, and the Rust has no say in it.
            if is_isolated && target == Some(Target::Mir) {
                continue;
            }
            let settled = ledger::settle(&session, aim);
            if let (Some(it), Ok(standing)) = (&verdicts, &settled) {
                it.agree(&plan, at, standing)?;
            }
            let settled = match settled {
                Ok(it) => Ok(self.named(&aim.folder, it)?),
                Err(why) => Err(why),
            };
            // It only printed the MIR, and `check_printed` says what of that is wrong.
            if answers == Answers::Skip
                && matches!(aim.claim, Claim::Answered { .. })
                && settled == Ok(Standing::Answered)
            {
                continue;
            }
            let line = self.line(aim.folder.clone(), target, settled);
            let standing = &line.standing;
            // A sandbox that didn't work says nothing about the crate.
            let is_clear = !aim
                .needs
                .iter()
                .any(|it| matches!(session.state(*it), State::Broken(_)));
            if let (Some(target), Some(was), true) = (target, standing.was(), is_clear) {
                let is_program = known
                    .get(&self.repo.root.join(&aim.folder))
                    .is_some_and(|it| it.files.contains_key("src/main.rt"));
                // A program that others use as a library is another crate there.
                let is_library =
                    matches!(aim.claim, Claim::Proven { .. } | Claim::Conditional { .. })
                        && proof_program(&plan, aim).is_none();
                if !(is_program && is_library) {
                    let rank = self.is_usual(&plan, aim);
                    let best = recorded
                        .entry((aim.folder.as_str(), target))
                        .or_insert((rank, at, aim, was));
                    if rank && !best.0 {
                        *best = (rank, at, aim, was);
                    }
                }
            }
            outcome.ok &= standing.is_good();
            // A print-only claim settles too, but no interpreter answered.
            if *standing == Standing::Answered
                && let Claim::Answered { ran, .. } = &aim.claim
                && ran.is_empty()
            {
                let why = self
                    .repo
                    .inside(&aim.folder)
                    .and_then(|folder| self.manifest.no_interp_reason(folder));
                outcome.notes.push(Note {
                    step: aim.folder.clone(),
                    text: format!("MIR only, no interpreter runs. {}", why.unwrap_or_default()),
                });
            } else {
                outcome.crates.push(line);
            }
        }
        let recorded: Vec<_> = recorded.into_iter().collect();
        let remembered = parallel(&recorded, |((_, target), (_, at, aim, was))| {
            self.remember(
                &session,
                aim,
                *target,
                *was,
                verdicts.as_ref().map(|it| (it, *at)),
            )
        });
        remembered.into_iter().collect::<Result<()>>()?;
        if let Group::ProofOfHosted(proof) = group {
            proof.keys = proof_keys(&session);
            proof.older = older;
            if outcome.ok {
                proof.lines = std::mem::take(&mut outcome.crates);
            }
            // The second pass owns all exports, including the MIR.
            return Ok((outcome, folders));
        }
        // Two crates of one name go to one place, which the last gets.
        let mut exports = BTreeMap::new();
        for export in plan.exports() {
            // keep_answers reads the store directly. Still invalidate stale exports in take_outputs above.
            if answers == Answers::Check && self.out.is_none() && export.name.ends_with(".mir") {
                continue;
            }
            if let Some(digest) = session
                .outputs(export.step)
                .and_then(|it| it.get(&export.path))
            {
                exports.insert(&export.name, *digest);
            }
        }
        let exports: Vec<_> = exports.into_iter().collect();
        let copied = parallel(&exports, |(name, digest)| {
            self.copy_out(&older, *digest, &out.join(name), !name.contains('.'))
        });
        copied.into_iter().collect::<Result<()>>()?;
        if answers == Answers::Skip {
            for folder in &contracts {
                self.check_printed(&session, folder)?;
            }
            return Ok((outcome, folders));
        }
        let mut sources = self.repo.sources()?;
        let mut programs = Vec::with_capacity(befores.len());
        for before in befores {
            let after = sources.of(&self.manifest, &before.folder)?;
            programs.push((before, after));
        }
        let kept = parallel(&programs, |(before, after)| {
            self.keep_answers(&session, before, after, answers)
        });
        for it in kept {
            let it = it?;
            outcome.wrote.extend(it.wrote);
            outcome.deleted.extend(it.deleted);
            outcome.differs.extend(it.differs);
            outcome.outdated.extend(it.outdated);
        }
        outcome.ok &= outcome.differs.is_empty();
        // They are of the MIR that Git has now.
        if outcome.ok {
            let kept = chains.iter().filter_map(|it| it.program.as_deref());
            for folder in kept.filter(|it| lines::path(&self.repo, it).exists()) {
                lines::keep(self, folder, answers, &mut outcome)?;
            }
        }
        Ok((outcome, folders))
    }

    /// Where the user finds each crate, by its name.
    fn shown(&self, folders: &BTreeMap<String, String>) -> BTreeMap<String, String> {
        let shown = |folder: &String| match self.repo.inside(folder) {
            Some(it) if self.manifest.generated(it).is_some() => format!("{}/{it}", repo::GLUE),
            _ => folder.clone(),
        };
        let folders = folders.iter();
        folders
            .map(|(name, it)| (name.clone(), shown(it)))
            .collect()
    }

    /// Whether an aim's crate is proved with just those that its name brings.
    fn is_usual(&self, plan: &Plan, aim: &Aim) -> bool {
        let folder = self.repo.inside(&aim.folder).unwrap_or(&aim.folder);
        let below = match aim.claim {
            Claim::Tested { .. } => self.manifest.library_below(folder),
            _ => self.manifest.below(folder),
        };
        let Some(below) = below else {
            return false;
        };
        let steps = aim.needs.iter().filter_map(|it| plan.step(*it));
        let bodies = steps.filter(|it| it.kind == Kind::Bodies);
        let used: BTreeSet<_> = bodies.map(|it| it.crate_name.as_str()).collect();
        let name = module_name(folder);
        let usual = below.iter().map(String::as_str).chain([name.as_str()]);
        usual.collect::<BTreeSet<_>>() == used
    }

    /// Records what the run did for a crate, with why, from what the last run here had.
    fn remember(
        &self,
        session: &Session<'_>,
        aim: &Aim,
        target: Target,
        was: Was,
        runner: Option<(&Verdicts, usize)>,
    ) -> Result<()> {
        if scale() {
            return Ok(());
        }
        let last = match runner {
            Some(_) => None,
            None => self.repo.record(&aim.folder, target)?,
        };
        let only = match &aim.claim {
            Claim::Trial { only } => only.clone(),
            _ => Vec::new(),
        };
        let mut record = explain::record(
            session,
            aim,
            was,
            only,
            last.as_ref(),
            session.policy() == Policy::Afresh,
        );
        if let Some((verdicts, at)) = runner {
            verdicts.explain(at, &mut record)?;
            for (step, id) in record.steps.iter_mut().zip(&aim.needs) {
                if session.is_forced(*id) && step.why == snek::explain::Why::Absent {
                    step.why = snek::explain::Why::Asked;
                }
            }
        }
        self.repo.set_record(&aim.folder, target, &record)
    }

    fn copy_out(
        &self,
        older: &Older,
        digest: snek::Digest,
        to: &Path,
        is_executable: bool,
    ) -> Result<()> {
        ensure!(!scale(), "the scale harness cannot write proof outputs");
        let mode = if is_executable { 0o755 } else { 0o644 };
        if older.restore(to, digest, mode)? {
            return Ok(());
        }
        // No link to the cache's copy, as Rattle's own programs can write to these.
        repo::place(to, |file| {
            store::copy(&mut fs::File::open(self.store.file(digest)?)?, file)?;
            Ok(store::set_mode(file.path(), mode)?)
        })
    }

    /// Keeps the MIR of a program if the run proved it and printed that, and writes or compares the files beside it.
    fn keep_answers(
        &self,
        session: &Session<'_>,
        before: &Before,
        sources_after: &str,
        answers: Answers,
    ) -> Result<Kept> {
        let mut kept = Kept::default();
        let folder = self.repo.path(&before.folder);
        let aims = session
            .plan()
            .aims()
            .iter()
            .filter(|it| it.folder == folder);
        let mut found = None;
        for it in aims {
            if let Claim::Answered { printed, ran } = &it.claim
                && ledger::settle(session, it)? == Standing::Answered
            {
                found = Some((printed, ran));
                break;
            }
        }
        let Some((printed, ran)) = found else {
            return Ok(kept);
        };
        let wanted = repo::wanted(&self.manifest, &before.folder)?;
        let read = |(step, path): &(StepId, String)| -> Result<String> {
            let outputs = session.outputs(*step).and_then(|it| it.get(path));
            let digest = outputs.with_context(|| format!("{path} is gone"))?;
            Ok(fs::read_to_string(self.store.file(*digest)?)?)
        };

        ensure!(
            sources_after == before.sources,
            "a source of {folder} changed while it was proved, so prove it again"
        );
        let own = self.repo.root.join(&folder);
        let place = own.join("mir");
        let mut beside = Vec::new();
        let package = session.outputs(printed.0);
        let package = package.and_then(|it| it.get(&printed.1)).copied();
        let c = self.manifest.c(&before.folder);
        // Git has this very package, so an earlier run read it, and nothing below needs what is in it. All that comes from it is
        // still compared.
        let known = package.filter(|it| {
            answers == Answers::Check
                && c.is_none()
                && !self.has_contracts(&before.folder)
                && wanted.shown.is_empty()
                && self.mirs.is_committed(&own, *it)
        });
        let program = match known {
            Some(it) => it,
            None => {
                let json = read(printed)?.into_bytes();
                let package = Package::read(&json)
                    .map_err(|it| anyhow::anyhow!("the print step gave {it}"))?;
                if c.is_some() || self.has_contracts(&before.folder) {
                    self.check_contracts(&before.folder, package)?;
                }
                if !wanted.shown.is_empty() {
                    let text = pkg::text(&json, &wanted.shown).map_err(|it| anyhow::anyhow!(it))?;
                    beside.push(("shown.mir".to_owned(), text));
                }
                self.mirs.add(&json)?
            }
        };
        ensure!(
            wanted.ran().count() == ran.len(),
            "{folder} lacks interpreter results"
        );
        if wanted.calls.is_none()
            && self.manifest.js(&before.folder).is_none()
            && self.manifest.no_interp_reason(&before.folder).is_none()
        {
            let uncovered = wanted.uncalled("");
            ensure!(
                uncovered.is_empty(),
                "{folder} exports {} without calls, interpreted cases or a no-interp-reason",
                uncovered.join(", ")
            );
        }
        let mut answered = BTreeMap::new();
        for ((function, name), ran) in wanted.ran().zip(ran) {
            let text = read(ran)?;
            if wanted.calls.as_ref() == Some(function) {
                check_calls(&wanted, &folder, &text)?;
                beside.push((name, text));
            } else {
                let short = answers::short(function);
                let is_new = answered.insert(short.to_owned(), text).is_none();
                ensure!(
                    is_new,
                    "{folder} has two functions `{short}`, whose cases look the same"
                );
            }
        }
        let mut cases = before.cases.clone();
        cases::answer(&mut cases, &answered)
            .with_context(|| format!("{folder}/{}", cases::PATH))?;
        if !cases.is_empty() {
            beside.push((cases::FILE.to_owned(), cases::write(&cases)));
        }
        beside.push((repo::SOURCES_FILE.to_owned(), before.sources.clone()));
        // This comes last, so that it stands beside no older files if this stops before.
        let hashes = beside
            .iter()
            .map(|(name, text)| (name.clone(), snek::Digest::of(text.as_bytes())));
        let hashes = mir::hash_file(program, &hashes.collect());
        beside.push((mir::HASH_FILE.to_owned(), hashes));
        let mut differs = Vec::new();
        // Such as the answers of a function that has another name now.
        let others = mir::files(&place)?.into_iter();
        for name in others.filter(|it| beside.iter().all(|new| new.0 != *it)) {
            let shown = format!("{folder}/mir/{name}");
            if answers == Answers::Check {
                differs.push(shown);
            } else {
                fs::remove_file(place.join(name))
                    .with_context(|| format!("can't delete {shown}"))?;
                kept.deleted.push(shown);
            }
        }
        for (name, text) in beside {
            let path = place.join(&name);
            if fs::read(&path).ok().as_deref() == Some(text.as_bytes()) {
                continue;
            }
            let shown = format!("{folder}/mir/{name}");
            if answers == Answers::Check {
                differs.push(shown);
            } else {
                repo::write(&path, text.as_bytes())?;
                kept.wrote.push(shown);
            }
        }
        if !differs.is_empty() {
            let name = self.manifest.kept_in(&before.folder);
            kept.outdated.extend(name.map(str::to_owned));
            kept.differs = differs;
        }
        Ok(kept)
    }
}

/// Does this for each, on as many threads as this host has cores, and gives what it did in the same order.
fn parallel<T: Sync, R: Send>(all: &[T], each: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(it) = all.get(at) else { return done };
            done.push((at, each(it)));
        }
    };
    let mut done = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..threads.min(all.len()))
            .map(|_| scope.spawn(work))
            .collect();
        let ended = threads.into_iter().map(std::thread::ScopedJoinHandle::join);
        let mut done = Vec::with_capacity(all.len());
        for it in ended {
            done.extend(it.unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
        }
        done
    });
    done.sort_unstable_by_key(|it| it.0);
    done.into_iter().map(|it| it.1).collect()
}

/// Whether Rattle's own backend makes the executables of this host, and not `mir2llvm`.
const fn is_native() -> bool {
    cfg!(all(target_os = "linux", target_arch = "x86_64"))
}

/// Whether Rattle proves on this host, for which there is a pinned compiler.
const fn can_prove() -> bool {
    is_native()
        || cfg!(all(
            feature = "llvm",
            target_os = "linux",
            target_arch = "aarch64"
        ))
        || cfg!(all(
            feature = "llvm",
            target_os = "macos",
            target_arch = "aarch64"
        ))
}

/// Refuse before planning any proof if the bundle only contains the x86-64 compiler.
pub(crate) fn ensure_host_compiler_arch(path: &std::path::Path) -> Result<()> {
    if is_native() {
        return Ok(());
    }
    repo::ensure_host_arch("pinned Rattle compiler", path)
}

/// The folder of this user's caches, which all checkouts share.
fn caches() -> Result<PathBuf> {
    let set = std::env::var_os("XDG_CACHE_HOME")
        .filter(|it| !it.is_empty())
        .map(PathBuf::from);
    let home = || Some(std::env::home_dir()?.join(".cache"));
    set.or_else(home)
        .context("neither HOME nor XDG_CACHE_HOME is set")
}

/// The folders of the programs that these words name, or of all, of which Rust is made.
fn programs(manifest: &Manifest, words: &[String]) -> Result<Vec<String>> {
    picked(manifest, manifest.programs(), words, "no [rs]")
}

/// Those of the programs whose MIR we keep, for Rust, LLVM or WebAssembly GC.
fn kept(manifest: &Manifest, words: &[String]) -> Result<Vec<String>> {
    let lack = format!("no {}", repo::TRANSLATED);
    picked(manifest, manifest.kept(), words, &lack)
}

fn picked<'m>(
    manifest: &'m Manifest,
    all: impl Iterator<Item = (&'m str, &'m str)>,
    words: &[String],
    lack: &str,
) -> Result<Vec<String>> {
    let all: Vec<&str> = all.map(|it| it.1).collect();
    if words.is_empty() {
        return Ok(all.into_iter().map(ToOwned::to_owned).collect());
    }
    let folder = |it: &String| {
        let folder = manifest.folder(it)?;
        ensure!(
            all.contains(&folder),
            "we translate no crate {it}, whose snek.toml has {lack}"
        );
        Ok(folder.to_owned())
    };
    words.iter().map(folder).collect()
}

/// The hashes that Git has of this for them, by the names that the user has for them. Few programs have lines.
fn committed(
    repo: &Repo,
    manifest: &Manifest,
    folders: &[String],
    kind: mir::Kind,
) -> Result<Named> {
    let hash = |folder: &String| {
        let name = manifest.kept_in(folder).context("it is a program")?;
        let digest = match kind {
            mir::Kind::Mir => mir::committed(&repo.folder(folder))?,
            mir::Kind::Lines => lines::committed(repo, folder)?,
        };
        Ok((name.to_owned(), digest))
    };
    let has = |it: &&String| kind == mir::Kind::Mir || lines::path(repo, it).exists();
    folders.iter().filter(has).map(hash).collect()
}

fn fetch(words: &[String]) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let mut folders = kept(&manifest, words)?;
    // Git doesn't have some of these whole, which are written from the MIR of others.
    let mut given = BTreeSet::new();
    for it in folders.iter().filter_map(|it| manifest.generated(it)) {
        given.extend(glue::given(&repo, &manifest, it)?);
    }
    given.retain(|it| !folders.contains(it));
    folders.extend(given);
    let whole = |it: &&String| manifest.generated(it).is_none();
    for package in folders.iter().filter_map(|it| manifest.program_in(it)) {
        // Cargo would ignore these, or take them for the shared ones.
        for old in ["build.rs", "mir2rs.toml", "src/lib.rs"] {
            let old = format!("generated/{package}/{old}");
            ensure!(
                !repo.root.join(&old).exists(),
                "delete {old}, which an older branch left: generated/build.rs and generated/lib.rs are for all packages, and a snek.toml has the rest"
            );
        }
    }
    ensure_fresh(&repo, &manifest, folders.iter().filter(whole))?;
    let releases = Releases::of(manifest.root());
    for kind in mir::Kind::ALL {
        let named = committed(&repo, &manifest, &folders, kind)?;
        let fetched = releases.fetch(&named, &Mirs::new(&cache()?, kind))?;
        let shown = kind.shown();
        if !fetched.is_empty() {
            let names = fetched.join(" ");
            println!("fetched the {shown} of {names}, which proves nothing here");
        } else if !named.is_empty() {
            println!("this host has the {shown} of all {}", named.len());
        }
    }
    // With the crates that only those have below them.
    let chains = folders.iter().filter_map(|it| manifest.chain(it));
    let chains: Vec<_> = chains.flatten().collect();
    let generated = glue::among(&manifest, chains.iter().map(String::as_str));
    glue::write_all(&repo, &manifest, &generated)?;
    ensure_fresh(&repo, &manifest, folders.iter().filter(|it| !whole(it)))
}

/// Refuses programs of which Git has the MIR of other sources than these.
pub(crate) fn ensure_fresh<'a>(
    repo: &Repo,
    manifest: &Manifest,
    folders: impl Iterator<Item = &'a String>,
) -> Result<()> {
    let (mut sources, mut stale) = (repo.sources()?, Vec::new());
    for folder in folders {
        if affected::is_stale(repo, manifest, &mut sources, folder)
            .with_context(|| format!("while checking freshness of {folder}"))?
        {
            stale.extend(manifest.kept_in(folder));
        }
    }
    let stale = stale.join(" ");
    let endings = if cfg!(windows) {
        ". If nobody edited them, Git may have changed their line endings. Set -text for the configured crate paths in .gitattributes"
    } else {
        ""
    };
    ensure!(
        stale.is_empty(),
        "the MIR that Git has of {stale} is of other sources than these. On x86-64 Linux, ARM64 Linux or ARM64 macOS, `snek prove --write {stale}` proves them, and `snek upload {stale}` uploads it{endings}"
    );
    Ok(())
}

/// Check the named programs before a translator or tester can consume their
/// MIR. Callers may explicitly opt out only for local debugging.
pub(crate) fn ensure_named_fresh(repo: &Repo, manifest: &Manifest, names: &[String]) -> Result<()> {
    let folders: Vec<_> = names
        .iter()
        .map(|name| affected::named(repo, manifest, name))
        .collect::<Result<_>>()?;
    ensure_fresh(repo, manifest, folders.iter())
}

fn upload(words: &[String], is_check: bool) -> Result<ExitCode> {
    if is_check {
        let repo = Repo::find()?;
        let manifest = repo.manifest()?;
        let releases = Releases::of(manifest.root());
        let folders = kept(&manifest, words)?;
        // Generated FFI crates have their Rattle source in the per-run glue
        // staging area. Materialize that view before comparing their source
        // ledgers, just as `fetch` does, so upload checks test the generated
        // bytes instead of treating every generated crate as absent.
        let chains: Vec<_> = folders.iter().filter_map(|it| manifest.chain(it)).collect();
        let generated = glue::among(&manifest, chains.iter().flatten().map(String::as_str));
        glue::write_all(&repo, &manifest, &generated)?;
        ensure_fresh(&repo, &manifest, folders.iter())?;
        for kind in mir::Kind::ALL {
            let named = committed(&repo, &manifest, &folders, kind)?;
            releases.check(&named, kind)?;
            println!("the store has the {} of all {}", kind.shown(), named.len());
        }
        return Ok(ExitCode::SUCCESS);
    }
    let host = Host::with(
        Repo::find()?,
        Policy::Reuse,
        &Selection::default(),
        true,
        false,
    )?;
    let folders = kept(&host.manifest, words)?;
    let chains = folders.iter().map(|it| host.chain(it));
    let chains = chains.collect::<Result<Vec<_>>>()?;
    let mode = Mode::Prove { executable: None };
    let ran = host.run(
        &chains,
        &mode,
        Policy::Reuse,
        Answers::Check,
        O3Options::default(),
    )?;
    if !ran.0.ok {
        return finish(ran, false, false);
    }
    release(&host, &folders)?;
    Ok(ExitCode::SUCCESS)
}

/// Uploads what Git has the hashes of for these programs, which a run here just proved.
fn release(host: &Host, folders: &[String]) -> Result<()> {
    let releases = Releases::of(host.manifest.root());
    for (kind, mirs) in [
        (mir::Kind::Mir, &host.mirs),
        (mir::Kind::Lines, &host.lines),
    ] {
        let named = committed(&host.repo, &host.manifest, folders, kind)?;
        let uploaded = releases.upload(&named, mirs)?;
        let shown = kind.shown();
        if !uploaded.is_empty() {
            println!("uploaded the {shown} of {}", uploaded.join(" "));
        } else if !named.is_empty() {
            println!("the store has the {shown} of all {}", named.len());
        }
    }
    Ok(())
}

/// The folder of `snek` in it.
fn cache() -> Result<PathBuf> {
    Ok(caches()?.join("snek"))
}

/// Keeps the cache in its limits after a run that added to it.
fn tidy(store: &Store, limits: Limits) {
    // It says nothing about what was proven, and the next run tries again.
    if let Err(error) = store.tidy(limits, SystemTime::now()) {
        eprintln!("snek didn't tidy its cache: {error:#}");
    }
}

fn hash(path: &Path) -> Result<snek::Digest> {
    store::hash(&fs::File::open(path).with_context(|| format!("can't read {}", path.display()))?)
}

/// What `explain` says of one crate.
#[derive(Serialize)]
struct Explained {
    #[serde(rename = "crate")]
    folder: String,
    target: Target,
    #[serde(flatten)]
    record: Record,
}

/// Refuses calls that no other language could replay, or that leave out an export.
fn check_calls(wanted: &answers::Wanted, folder: &str, calls: &str) -> Result<()> {
    ensure!(
        !calls.trim().is_empty(),
        "{folder}/mir/calls.txt would be empty"
    );
    if let Some(line) = answers::malformed(calls) {
        bail!(
            "a line for {folder}/mir/calls.txt isn't JSON, so its script has to name each object: {line}"
        );
    }
    let uncalled = wanted.uncalled(calls);
    ensure!(
        uncalled.is_empty(),
        "`{}` calls no {}, so {folder}/mir/calls.txt would lack {}",
        wanted.calls.as_deref().unwrap_or_default(),
        uncalled.join(", "),
        if uncalled.len() == 1 { "it" } else { "them" },
    );
    Ok(())
}

fn json(it: &impl Serialize) -> Result<String> {
    Ok(serde_json::to_string_pretty(it)?)
}

fn finish(
    ran: (Outcome, BTreeMap<String, String>),
    is_json: bool,
    is_raw: bool,
) -> Result<ExitCode> {
    let (outcome, folders) = ran;
    if is_json {
        println!("{}", json(&outcome)?);
    } else if is_raw {
        if let Some(warning) = outcome.runner_warning {
            eprintln!("{warning}");
        }
        print!("{}", raw_text(&outcome));
    } else {
        print!("{}", outcome.text(&folders));
    }
    let is_clear = outcome
        .failures
        .iter()
        .all(|it| it.broken.is_none() && it.report.unparsed.is_empty());
    Ok(ExitCode::from(match (outcome.ok, is_clear) {
        (true, true) => 0,
        (false, true) => 1,
        _ => 2,
    }))
}

fn raw_text(outcome: &Outcome) -> String {
    let mut text = String::new();
    for note in &outcome.notes {
        text.push_str(&note.text);
    }
    for failure in &outcome.failures {
        text.push_str(&failure.text);
        text.push_str(failure.broken.as_deref().unwrap_or_default());
        text.push_str(&format!("error: {} failed\n", failure.step));
    }
    text
}

/// Has Rattle's interpreter run what the tests compare with, as `prove --check` does.
#[cfg(all(unix, feature = "rs"))]
fn interpret(words: &tester::Words, limits: Limits) -> Result<ExitCode> {
    ensure!(words.cargo.is_empty(), "Rattle's interpreter runs no Cargo");
    let policy = if words.no_cache {
        Policy::Afresh
    } else {
        Policy::Reuse
    };
    let host = Host::with(Repo::find()?, policy, &Selection::default(), false, false)?;
    let names = if words.crates.is_empty() {
        host.manifest.kept().map(|it| it.0.to_owned()).collect()
    } else {
        words.crates.clone()
    };
    if !words.allow_stale_mir {
        glue::stage_for_names(&host.repo, &host.manifest, &names)?;
        ensure_named_fresh(&host.repo, &host.manifest, &names)?;
    }
    let chains = host.crates().chains(&names, Folders::Each)?;
    for (name, chain) in names.iter().zip(&chains) {
        ensure!(
            chain.program.is_some(),
            "`{name}` has no {} in its snek.toml, so no answers",
            repo::TRANSLATED
        );
    }
    let mode = Mode::Prove { executable: None };
    let ran = host.run(&chains, &mode, policy, Answers::Check, O3Options::default());
    tidy(&host.store, limits);
    finish(ran?, false, false)
}

fn run(cli: Cli) -> Result<ExitCode> {
    jobs::configure(cli.keep.jobs)?;
    let limits = cli.keep.limits();
    match cli.command {
        Task::Check { chosen, only, raw } => cmd::check::run(chosen, only, raw, limits),
        Task::Prove {
            chosen,
            no_cache,
            recheck,
            write,
            bootstrap_cases,
            affected,
            stale,
            upload,
            check,
            hosted,
            executable,
            o3,
            notes,
            no_fallback,
            tests,
            unproved,
            foreign,
            image,
            axiom,
            out,
            raw,
        } => cmd::prove::run(
            chosen,
            no_cache,
            recheck,
            write,
            bootstrap_cases,
            affected,
            stale,
            upload,
            check,
            hosted,
            executable,
            o3,
            notes,
            no_fallback,
            tests,
            unproved,
            foreign,
            image,
            axiom,
            out,
            raw,
            limits,
        ),
        Task::Lookup(it) => lookup::run(&it),
        Task::Fmt(it) => fmt::run(&it),
        Task::Status { chosen, target } => cmd::status::run(chosen, target),
        #[cfg(feature = "release")]
        Task::Release(command) => command.run(snek_release::Checks::All),
        Task::Cache(command) => cmd::cache::run(command, limits),
        Task::Explain { chosen, target } => cmd::explain::run(chosen, target),
        Task::Fetch { crates, sources } => cmd::fetch::run(crates, sources),
        Task::Upload { crates, check } => cmd::upload::run(crates, check),
        Task::Lines { crates } => lines::write(&crates).map(|()| ExitCode::SUCCESS),
        Task::Inspect(cmd::inspect::Inspect::Mir { program, functions }) => {
            cmd::inspect::mir(program, functions)
        }
        Task::Inspect(cmd::inspect::Inspect::Wide { catalog, programs }) => {
            cmd::inspect::wide(catalog, programs)
        }
        Task::List { program, stale } => cmd::host::list(program, stale),
        Task::Init(it) => cmd::init::run(&it),
        Task::Toolchain {
            can_prove: true, ..
        } => Ok(ExitCode::from(u8::from(!can_prove()))),
        #[cfg(feature = "llvm")]
        Task::Toolchain {
            selection,
            llvm,
            all,
            ..
        } => {
            // Rattle first, which a host can have without a bundle for it.
            let code = if llvm {
                ExitCode::SUCCESS
            } else {
                cmd::host::toolchain(selection)?
            };
            if llvm || all {
                cmd::host::tools()?;
            }
            Ok(code)
        }
        #[cfg(not(feature = "llvm"))]
        Task::Toolchain { selection, .. } => cmd::host::toolchain(selection),
        Task::Pins { name } => cmd::host::pins(name),
        #[cfg(all(unix, feature = "rs"))]
        Task::Test(words) => {
            if words.miri_budget {
                let budget = jobs::miri()?;
                println!("{} {}", budget.interpreters, budget.mib);
                return Ok(ExitCode::SUCCESS);
            }
            let (host, rustc) = words.check()?;
            let interpreted = if words.is_interpreted() {
                interpret(&words, limits)?
            } else {
                ExitCode::SUCCESS
            };
            if words.is_only_interpreted() {
                return Ok(interpreted);
            }
            let tested = tester::run(&words, &caches()?, limits, host, rustc)?;
            Ok(if interpreted == ExitCode::SUCCESS {
                tested
            } else {
                interpreted
            })
        }
        Task::Parity(words) => oracle::parity(&Repo::find()?, &words).map(|()| ExitCode::SUCCESS),
        Task::Record { crates } => {
            oracle::record(&Repo::find()?, &crates).map(|()| ExitCode::SUCCESS)
        }
        Task::Drift { crates } => {
            oracle::drift(&Repo::find()?, &crates).map(|()| ExitCode::SUCCESS)
        }
        Task::Upstream { harness } => cmd::host::upstream(harness),
        #[cfg(feature = "rs")]
        Task::Bench(words) => {
            let host = Host::with(
                Repo::find()?,
                Policy::Reuse,
                &Selection::default(),
                false,
                words.hosted,
            )?;
            let done = measure::run(&host, &words);
            tidy(&host.store, limits);
            let done = done?;
            if words.json {
                println!("{}", json(&done)?);
            } else {
                print!("{}", done.text()?);
            }
            Ok(ExitCode::SUCCESS)
        }
        #[cfg(feature = "rs")]
        Task::Rs { task } => rs::run(task, limits).map(|()| ExitCode::SUCCESS),
        #[cfg(feature = "llvm")]
        Task::Js(task) => js::run(task).map(|()| ExitCode::SUCCESS),
        #[cfg(feature = "llvm")]
        Task::C(task) => c::run(task).map(|()| ExitCode::SUCCESS),
        #[cfg(feature = "tv")]
        Task::Tv(task) => tv::run(task),
        #[cfg(feature = "ffi")]
        Task::Ffi(task) => ffi::run(task).map(|()| ExitCode::SUCCESS),
    }
}

/// The JSON of a crate's MIR, which this host has to have.
fn mir_of(repo: &Repo, manifest: &Manifest, name: &str) -> Result<Vec<u8>> {
    let folder = repo.folder(manifest.folder(name)?);
    let bytes = Mirs::new(&cache()?, mir::Kind::Mir).read(mir::committed(&folder)?);
    bytes.with_context(|| {
        format!("this host lacks the MIR of {name}, which `snek fetch {name}` gets")
    })
}

/// Even on a parse error, only a subcommand that accepts --json may own the flag.
/// Anything after -- belongs to the program that snek starts or is a positional.
fn json_command() -> Option<String> {
    let root = Cli::command();
    let mut command = &root;
    let mut path = Vec::new();
    let mut requested = false;
    for arg in std::env::args_os().skip(1).take_while(|it| it != "--") {
        if arg == "--json" {
            requested = true;
        } else if let Some(sub) = arg.to_str().and_then(|it| command.find_subcommand(it)) {
            path.push(sub.get_name());
            command = sub;
        }
    }
    let supports = command
        .get_arguments()
        .any(|it| it.get_long() == Some("json"));
    (requested && supports).then(|| path.join(" "))
}

fn json_error(error: &str) {
    if let Some(command) = json_command() {
        println!(
            "{}",
            serde_json::json!({"ok": false, "command": command, "error": error})
        );
    }
}

/// The scale harness is a separate invocation. It must never produce a usable proof receipt.
#[cfg(feature = "scale-stub")]
fn scale() -> bool {
    std::env::args_os().nth(1).is_some_and(|it| it == "__scale")
}

#[cfg(not(feature = "scale-stub"))]
fn scale() -> bool {
    false
}

fn main() -> ExitCode {
    #[cfg(feature = "release")]
    snek_release::wrap_rustc();
    if std::env::args_os()
        .nth(1)
        .as_deref()
        .is_some_and(|it| it == "__step")
    {
        return match sandbox::worker::main() {
            Ok(code) => ExitCode::from(code),
            Err(error) => {
                eprintln!("error: snek worker: {error:#}");
                ExitCode::from(2)
            }
        };
    }
    #[cfg(all(unix, feature = "rs"))]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|it| it == heavy::ENTER)
    {
        let Err(error) = heavy::enter(std::env::args_os().skip(2));
        eprintln!("error: snek {}: {error:#}", heavy::ENTER);
        return ExitCode::from(2);
    }
    #[cfg(target_os = "macos")]
    if let Err(error) = checked::open_own() {
        eprintln!("error: {error:#}");
        return ExitCode::from(2);
    }
    let cli = if scale() {
        if std::env::args().nth(3).as_deref() != Some("--unsafe-rust-runner")
            || !matches!(std::env::args().nth(2).as_deref(), Some("prove" | "status"))
            || std::env::args_os().len() != 4
        {
            eprintln!("invalid scale harness invocation");
            return ExitCode::from(2);
        }
        eprintln!("scale simulation only, no proof");
        Cli::try_parse_from(std::env::args_os().skip(1))
    } else {
        Cli::try_parse()
    }
    .unwrap_or_else(|error| {
        if error.use_stderr() {
            json_error(&error.to_string());
        }
        error.exit()
    });
    match run(cli) {
        Ok(code) => code,
        Err(error) => {
            json_error(&format!("{error:#}"));
            eprintln!("error: {error:#}");
            ExitCode::from(if error.is::<Undeclared>() { 1 } else { 2 })
        }
    }
}
