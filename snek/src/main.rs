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
mod c;
mod chains;
mod cores;
mod drive;
mod external;
mod ffi;
mod image;
mod js;
mod lines;
mod lookup;
mod measure;
mod mir;
mod misses;
mod older;
mod oracle;
mod repo;
mod report;
mod rs;
mod sandbox;
mod seen;
mod store;
#[cfg(test)]
mod test;
#[cfg(unix)]
mod tester;
mod upstream;
mod wide;

use anyhow::{Context, Result, bail, ensure};
use chains::{Chain, Crates, Folders};
use clap::builder::NonEmptyStringValueParser;
use clap::{Args, Parser, Subcommand};
use external::Externals;
use mir::{Mirs, Named, Releases};
use older::Older;
use rattle_ir::pkg::{self, Package};
use repo::{Reader, Repo};
use report::{Failure, Line, Note, Outcome};
use sandbox::Sandbox;
use seen::Seen;
use serde::Serialize;
use snek::cases::{self, Case};
use snek::explain::{self, Record, Was};
use snek::ledger::{self, Standing, Target};
use snek::manifest::{Manifest, name_of};
use snek::modules::needs_image;
use snek::plan::{Aim, Claim, Crate, Kind, Level, Logic, Mode, Plan, Printing, StepId, Tools};
use snek::session::{Policy, Session, State, Toolchain};
use snek::{answers, goals};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};
use store::{Limits, Store};

/// Checks and proves crates of Rattle.
///
/// A CRATE is the name of one with a snek.toml in rattle/, which brings the crates that it uses. Or it is a folder with a `/`
/// in it. Folders that all have a snek.toml each bring their own crates too. If one has none, or if the command is only about the
/// last crate, as `prove --tests` is, then each can use those before it, and the last is what they are for.
///
/// `proven` is only ever Rattle's proof of its own MIR, never a trial, a translation or a benchmark. Exits with 0 if all that
/// was asked for holds, with 1 if not, and with 2 if it can't tell.
#[derive(Parser)]
#[command(version, max_term_width = 120)]
struct Cli {
    #[command(flatten)]
    keep: Keep,
    #[command(subcommand)]
    command: Task,
}

/// What the cache keeps, which every run that adds to it tidies at its end.
#[derive(Args)]
struct Keep {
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

impl Keep {
    fn limits(&self) -> Limits {
        Limits {
            age: Duration::from_secs(u64::from(self.cache_days).saturating_mul(24 * 60 * 60)),
            size: u64::from(self.cache_gb).saturating_mul(1_000_000_000),
        }
    }
}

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
    /// Without a CRATE, proves all. A program's MIR goes to .tmp/proofs/NAME.mir.
    Prove {
        #[command(flatten)]
        chosen: Chosen,
        /// Run every step again, and replace what the cache has
        #[arg(long)]
        no_cache: bool,
        /// Also keep the MIR of each program that we translate, and write its hash and the interpreter's answers to its folder
        #[arg(long, group = "mode")]
        write: bool,
        /// Take any crate, and also each program that we translate which uses one of these and whose folder has the MIR of
        /// other sources
        #[arg(long, requires = "write")]
        affected: bool,
        /// Then upload the MIR of those programs, as `upload` does
        #[arg(long, requires = "write", conflicts_with_all = ["json", "raw"])]
        upload: bool,
        /// The same, but write nothing there, and fail if that isn't what the folder has
        #[arg(long, group = "mode")]
        check: bool,
        /// Also compile the last crate, a program, to .tmp/proofs/NAME
        #[arg(long, group = "mode")]
        executable: bool,
        /// The same, and as fast as Rattle can make it
        #[arg(long, group = "mode")]
        o3: bool,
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
    /// Say what each crate is proven, tested or tried as, without running anything
    Status {
        #[command(flatten)]
        chosen: Chosen,
        /// Only for mir, x86_64-linux or trial
        #[arg(long)]
        target: Option<Target>,
    },
    /// Say why the steps of the last run here ran or were reused, and which inputs had changed
    Explain {
        #[command(flatten)]
        chosen: Chosen,
        /// Only for mir, x86_64-linux or trial
        #[arg(long)]
        target: Option<Target>,
    },
    /// Get the MIR that this host lacks from GitHub, so that it can build and test the Rust. This proves nothing
    ///
    /// Fails if Git has it of other sources than these, or if no release has it. Without a CRATE, gets that of all programs
    /// that we translate.
    Fetch {
        #[arg(value_name = "CRATE")]
        crates: Vec<String>,
    },
    /// Upload the MIR that this host proved to GitHub, for others to fetch
    ///
    /// Never replaces any. Without a CRATE, uploads that of all programs that we translate.
    Upload {
        #[arg(value_name = "CRATE")]
        crates: Vec<String>,
        /// Only fail if a release lacks some
        #[arg(long)]
        check: bool,
    },
    /// Find where each statement of a program is written, for `snek c --debug`, and write the hash of that to its lines.sha256. This proves nothing
    ///
    /// Needs its MIR as `just mir` wrote it. From then on `prove` with --write or --check does the same for it.
    Lines {
        #[arg(value_name = "CRATE", required = true)]
        crates: Vec<String>,
    },
    /// Look into the package of a program that we translate, which has the hash that Git has
    #[command(subcommand)]
    Inspect(Inspect),
    /// List the programs that we translate, or the folders of the crates that this one is proved with, its own last
    List {
        #[arg(value_name = "CRATE")]
        program: Option<String>,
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
    #[cfg(unix)]
    Test(tester::Words),
    /// Measure how fast programs that we translate are, as Rattle's own x86-64 binaries
    ///
    /// Runs each function that the interpreter runs, over its recorded inputs, and fails unless it gives the interpreter's
    /// answers. Counts instructions in Valgrind, the same on each host. A speed is measured, and never proven.
    Bench(measure::Bench),
    /// Bootstrap through Rust and LLVM, beside Rattle's own compiler: what writes, measures or inspects the Rust that
    /// `mir2rs` makes of MIR
    ///
    /// That Rust is tested, and no proof covers it.
    Rs {
        #[command(subcommand)]
        task: rs::Task,
    },
    /// Write the TypeScript that `mir2js` makes of a program's MIR
    ///
    /// It is tested, and no proof covers it. Its exports are for wrappers to call: they may change, and check nothing that a
    /// caller gives.
    Js(js::Emit),
    /// Write bindings that call the Rust that `mir2rs` makes of a proven crate from another language
    ///
    /// They are tested, and no proof covers them.
    Ffi(ffi::Task),
    /// Make a shared and a static library that C calls, of the MIR of proven crates, by LLVM and with no Rust
    ///
    /// Needs the shell that `just c` opens. It is tested, and no proof covers it.
    C(c::Task),
    /// Tidy the cache that all checkouts of this host share
    #[command(subcommand)]
    Cache(Cache),
}

#[derive(Subcommand)]
enum Inspect {
    /// Print its MIR as text, which the package only has as JSON
    ///
    /// That is all of it, or these functions and the types that they name.
    Mir {
        #[arg(value_name = "CRATE")]
        program: String,
        #[arg(value_name = "FUNCTION")]
        functions: Vec<String>,
    },
    /// List the functions in the MIR of these crates, or of all, that Rattle has proved only for pointers of 64 bits
    ///
    /// Those are the ones with a `usize` or `isize` constant that a word of 32 bits can't hold as it stands, or with an atomic of
    /// 64 bits. It fails if those of the standard library aren't the ones that the catalog lists for it, which only a new Rattle
    /// changes. It writes no file.
    Wide {
        /// What `just stdlib32` found of the library
        #[arg(long, value_name = "FILE")]
        catalog: Option<PathBuf>,
        #[arg(value_name = "CRATE")]
        programs: Vec<String>,
    },
}

#[derive(Subcommand)]
enum Cache {
    /// Delete what is older than --cache-days or over --cache-gb, but nothing that a run uses right now
    ///
    /// A deleted step runs again when something needs it. Runs that add to the cache do the same at their end.
    Prune {
        /// Only say what it would delete
        #[arg(long)]
        dry_run: bool,
        /// Print everything as JSON
        #[arg(long)]
        json: bool,
    },
    /// Read all that the cache has, and fail if some of it isn't what a step wrote
    ///
    /// `status` believes that a file which nothing wrote to since a run read it is still whole, and this doesn't. What is damaged
    /// proves nothing: the next run that needs it makes it again.
    Verify {
        /// Print everything as JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args)]
struct Chosen {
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
    /// Compare them with what is there.
    Check,
}

/// What came before a program was proved, for the files beside it.
struct Before {
    folder: String,
    sources: String,
    cases: Vec<Case>,
}

/// All that a command needs of this checkout and host.
struct Host {
    repo: Repo,
    /// Where programs and MIR go.
    out: PathBuf,
    manifest: Manifest,
    externals: Externals,
    mirs: Mirs,
    lines: Mirs,
    store: Store,
    /// The hashes of this checkout's files, for looks.
    seen: Seen,
    sandbox: Sandbox,
    toolchain: Toolchain,
    logic: Logic,
    tools: Tools,
}

impl Host {
    fn open() -> Result<Self> {
        Host::at(Repo::find()?)
    }

    /// The same for this checkout, or for a commit's files.
    fn at(repo: Repo) -> Result<Self> {
        Host::with(repo, Policy::Reuse)
    }

    /// The same for steps with this policy. With `OnlyLook`, none can run.
    fn with(repo: Repo, policy: Policy) -> Result<Self> {
        ensure!(
            cfg!(all(target_os = "linux", target_arch = "x86_64")),
            "Rattle runs only on x86-64 Linux, so nothing can be proven here"
        );
        let manifest = repo.manifest()?;
        let caches = caches()?;
        let pins = Repo::pins(manifest.root(), &caches)?;
        ensure!(
            pins.stdlib.exists() && pins.checkout.exists(),
            "the pinned Rattle isn't here; run `just toolchain`"
        );
        let (manifest, externals) = external::resolve(manifest, &caches.join("snek"), &[])?;
        let store = Store::open(&caches.join("snek"), SystemTime::now())?;
        let sandbox = Sandbox::new(&repo.root, &caches, &pins, &store)?;
        let (seen, compiler) = (repo.seen(), pins.stdlib.join("rattle"));
        let compiler = match policy {
            Policy::OnlyLook => repo::looked(&compiler, &seen)?,
            _ => hash(&compiler)?,
        };
        ensure!(
            compiler == pins.compiler,
            "the compiler in {} isn't the pinned one",
            pins.stdlib.display()
        );
        let toolchain = Toolchain {
            compiler,
            stdlib: pins.stdlib_hash.clone(),
            checkout: pins.commit.clone(),
            sandbox: sandbox.digest(),
        };
        Ok(Host {
            manifest,
            externals,
            mirs: Mirs::new(&caches.join("snek"), mir::Kind::Mir),
            lines: Mirs::new(&caches.join("snek"), mir::Kind::Lines),
            logic: repo::logic(&pins)?,
            tools: repo::tools(&repo, &pins, &store)?,
            out: repo.root.join(".tmp/proofs"),
            repo,
            store,
            seen,
            sandbox,
            toolchain,
        })
    }

    fn crates(&self) -> Crates<'_> {
        Crates {
            repo: &self.repo,
            manifest: &self.manifest,
            externals: &self.externals,
        }
    }

    /// A host-local key for the complete unchanged-tree prove pass. Every file is
    /// hashed by bytes so a stamp can never be shared as a proof result.
    fn checked_digest(&self) -> Result<snek::Digest> {
        let mut files = Vec::new();
        let root = &self.repo.root;
        stamp_files(root, &root.join("snek.toml"), &mut files, &self.seen)?;
        stamp_files(root, &root.join("rattle"), &mut files, &self.seen)?;
        files.sort_by(|a, b| a.0.cmp(&b.0));
        let mut parts = vec![
            b"snek checked 1".to_vec(),
            fs::read("/proc/self/exe").context("can't read the running snek binary")?,
            self.toolchain.compiler.as_bytes().to_vec(),
            self.toolchain.stdlib.as_bytes().to_vec(),
            self.toolchain.checkout.as_bytes().to_vec(),
            self.toolchain.sandbox.as_bytes().to_vec(),
        ];
        for (path, digest) in files {
            parts.push(path.into_bytes());
            parts.push(digest.as_bytes().to_vec());
        }
        Ok(snek::Digest::of_parts(parts.iter().map(Vec::as_slice)))
    }

    fn checked_marker(&self, digest: snek::Digest) -> Result<PathBuf> {
        Ok(caches()?
            .join("snek")
            .join("checked")
            .join(digest.to_string()))
    }

    /// A marker is usable only after the cheap host checks that protect the
    /// sandbox and the pinned zlib adaptation have passed.
    fn checked_hit(&self) -> Result<bool> {
        let digest = self.checked_digest()?;
        let marker = self.checked_marker(digest)?;
        if !marker.exists() {
            let _ = self.seen.save(|_| true);
            return Ok(false);
        }
        let hit = (|| -> Result<bool> {
            for script in ["rattle/toolchain.sh", "rattle/zlib/check.sh"] {
                let status = std::process::Command::new("bash")
                    .arg(script)
                    .current_dir(&self.repo.root)
                    .status()
                    .with_context(|| format!("can't run {script}"))?;
                ensure!(status.success(), "{script} failed");
            }
            Ok(true)
        })()?;
        let _ = self.seen.save(|_| true);
        Ok(hit)
    }

    fn mark_checked(&self) -> Result<()> {
        let marker = self.checked_marker(self.checked_digest()?)?;
        repo::write(&marker, b"passed\n")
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

    /// How to prove these crates, which is with that foreign code, and what of that isn't there.
    fn proving(
        &self,
        chain: &Chain,
        executable: Option<Level>,
        reader: Reader<'_>,
    ) -> Result<(Mode, Vec<String>)> {
        let Some((folder, it)) = self.declared(chain) else {
            return Ok((Mode::Prove { executable }, Vec::new()));
        };
        let (foreign, missing) = self.repo.foreign(folder, it, &self.store, reader)?;
        Ok((Mode::Linked(foreign), missing))
    }

    /// The same standing of this folder with the names of its axioms, if it has a list of them, or if C has functions in the place of
    /// proven bodies. `keep_answers` compares the contracts of those with their list.
    fn named(&self, folder: &str, standing: Standing) -> Result<Standing> {
        let ours = folder.strip_prefix("rattle/");
        let c = ours.and_then(|it| self.manifest.c(it));
        if let (Standing::Proven(it), Some(c)) = (&standing, c)
            && it.mir().is_some()
            && !c.imports.is_empty()
        {
            // Without one, the comparison says what belongs there.
            let path = self.repo.root.join(folder).join(mir2llvm::AXIOMS);
            let list = if path.exists() {
                fs::read(path)?
            } else {
                Vec::new()
            };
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

    /// Leaves out the programs that call foreign code and don't say which, each with a note. They get no verdict.
    fn without_images(&self, chains: Vec<Chain>) -> Result<(Vec<Chain>, Vec<Note>)> {
        let (mut known, mut kept, mut notes) = (BTreeMap::new(), Vec::new(), Vec::new());
        for chain in chains {
            let crates = self.read(&chain, &mut known)?;
            let is_program = crates
                .last()
                .is_some_and(|it| it.files.contains_key("src/main.rt"));
            match crates.last() {
                Some(last)
                    if is_program
                        && self.declared(&chain).is_none()
                        && self.need_image(&crates)? =>
                {
                    notes.push(Note {
                        step: last.name().to_owned(),
                        text: "not proved: it calls foreign code, and its snek.toml has no [foreign]\n".to_owned(),
                    });
                }
                _ => kept.push(chain),
            }
        }
        Ok((kept, notes))
    }

    /// Whether any of these may call C or Rust. One that only declares functions of Rattle's own needs no image, as the verdict of a
    /// program refuses each that no crate has a body for.
    fn need_image(&self, crates: &[Crate]) -> Result<bool> {
        for it in crates.iter().filter(|it| it.is_foreign) {
            for (_, digest) in it.files.iter().filter(|it| it.0.starts_with("src/")) {
                if needs_image(&fs::read(self.store.file(*digest)?)?) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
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
            .collect();
        let chains = if chosen.is_empty() {
            self.all()?
        } else {
            self.crates().chains(chosen, Folders::Each)?
        };
        let (mut plan, mut wanted) = (Plan::new(), Vec::new());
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
                let mode = match target {
                    Target::Mir => self.proving(chain, None, reader)?.0,
                    Target::Linux if last.files.contains_key("src/lib.rt") => Mode::Tests,
                    Target::Trial => match self.repo.record(&last.folder, *target)? {
                        Some(record) => Mode::Trial { only: record.only },
                        None => continue,
                    },
                    _ => continue,
                };
                plan.add(&crates, &mode, &self.logic, &self.tools, None)?;
                wanted.push((last.folder.clone(), *target, plan.newest()));
            }
        }
        let toolchain = self.toolchain.clone();
        let mut session = Session::new(&plan, toolchain, Policy::OnlyLook, drive::JOBS);
        drive::run(
            &mut session,
            &self.repo,
            &self.store,
            &self.sandbox,
            &folders,
        );
        // Without it, the next look reads those files again.
        let _ = self.seen.save(|_| true);
        let mut lines = Vec::new();
        for (folder, target, aim) in wanted {
            let aim = plan.aims().get(aim).context("every plan has an aim")?;
            let mut standing = ledger::standing(&session, aim, None);
            // What the last run showed says nothing more of one that holds, and takes a while to read.
            if !standing.is_good()
                && let Some(record) = self.repo.record(&folder, target)?
            {
                standing = ledger::standing(&session, aim, Some(&record));
            }
            let standing = self.named(&folder, standing)?;
            // Nobody tested most crates.
            if standing != Standing::Unknown || target == Target::Mir {
                lines.push(Line {
                    folder,
                    target: Some(target),
                    standing,
                });
            }
        }
        Ok((lines, folders))
    }

    fn run(
        &self,
        chains: &[Chain],
        mode: &Mode,
        policy: Policy,
        answers: Answers,
    ) -> Result<(Outcome, BTreeMap<String, String>)> {
        let (mut known, mut plan, mut folders) = (BTreeMap::new(), Plan::new(), BTreeMap::new());
        let (mut sources, mut befores) = (self.repo.sources()?, Vec::new());
        for chain in chains {
            // Before the crates are read, so that an edit after this shows below.
            let printing = match &chain.program {
                Some(folder) if answers != Answers::Skip => {
                    let wanted = repo::wanted(&self.manifest, folder)?;
                    let cases = self.repo.cases(folder)?;
                    let mut inputs = BTreeMap::new();
                    for (function, short) in
                        wanted.interpreted.iter().zip(cases::functions(&wanted))
                    {
                        let own = cases::inputs(&cases, short);
                        // Before a crate's first MIR, nothing can pick any.
                        ensure!(
                            !own.is_empty() || answers == Answers::Write,
                            "rattle/{folder}/{} has no input of {function}. Run `just record {}`",
                            cases::PATH,
                            name_of(folder)
                        );
                        inputs.insert(function.clone(), self.store.add_bytes(own.as_bytes())?);
                    }
                    let printing = Printing {
                        wanted,
                        cases: inputs,
                    };
                    befores.push(Before {
                        folder: folder.clone(),
                        sources: sources.of(&self.manifest, folder)?,
                        cases,
                    });
                    Some(printing)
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
            let own = match mode {
                Mode::Prove { executable } => {
                    let (own, missing) =
                        self.proving(chain, *executable, Reader::Run(&self.store))?;
                    let named = crates.last().map_or("", |it| &it.folder);
                    ensure!(
                        missing.is_empty(),
                        "{named}/snek.toml names what isn't there: {}",
                        missing.join(", ")
                    );
                    own
                }
                _ => mode.clone(),
            };
            plan.add(&crates, &own, &self.logic, &self.tools, printing.as_ref())?;
        }
        // What fails leaves no older result behind, not even an executable that this run wouldn't make.
        let mut older = Older::default();
        for export in plan.exports() {
            let program = export.name.trim_end_matches(".mir");
            for name in [program, &format!("{program}.mir")] {
                older.take(&self.out.join(name))?;
            }
        }

        let toolchain = self.toolchain.clone();
        let mut session = Session::weighted(&plan, toolchain, policy, drive::BUDGET, drive::weight);
        let printed = drive::run(
            &mut session,
            &self.repo,
            &self.store,
            &self.sandbox,
            &folders,
        );
        let mut outcome = Outcome {
            ok: true,
            is_narrow: matches!(mode, Mode::Trial { only } if !only.is_empty()),
            ran: Vec::new(),
            reused: 0,
            crates: Vec::new(),
            failures: Vec::new(),
            notes: Vec::new(),
            wrote: Vec::new(),
            deleted: Vec::new(),
            differs: Vec::new(),
            outdated: BTreeSet::new(),
        };
        for (id, step) in plan.steps() {
            let text = printed.texts.get(&id).cloned().unwrap_or_default();
            let broken = match session.state(id) {
                State::Reused(_) => {
                    outcome.reused = outcome.reused.saturating_add(1);
                    continue;
                }
                State::Passed(_) => {
                    outcome.ran.push(step.name());
                    // A build always notes that it proves nothing, which its result says too, and Cargo what it compiles.
                    let is_known = matches!(
                        step.kind,
                        Kind::Build | Kind::Object | Kind::Link | Kind::Image
                    );
                    // And what it says of its axioms is in their list.
                    let is_known =
                        is_known || step.outputs.iter().any(|it| it.ends_with(".axioms"));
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
            if broken.is_none() && report.problems.is_empty() && report.unparsed.is_empty() {
                report
                    .unparsed
                    .push("it failed and printed nothing".to_owned());
            }
            report::move_outside(&mut report, &folders);
            let log = report::log(&self.repo, &step.name(), &text)?;
            outcome.failures.push(Failure {
                step: step.name(),
                broken,
                report,
                log,
                text,
            });
        }
        // Of the aims that are about one crate, the record is of the one that `status` would ask about.
        let mut recorded = BTreeMap::new();
        for aim in plan.aims() {
            let target = ledger::target_of(&aim.claim);
            let standing = self.named(&aim.folder, ledger::settle(&session, aim))?;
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
                let is_library = matches!(
                    aim.claim,
                    Claim::Proven { mir: None } | Claim::Conditional { axioms: None, .. }
                );
                if !(is_program && is_library) {
                    let rank = self.is_usual(&plan, aim);
                    let best = recorded
                        .entry((aim.folder.as_str(), target))
                        .or_insert((rank, aim, was));
                    if rank && !best.0 {
                        *best = (rank, aim, was);
                    }
                }
            }
            outcome.ok &= standing.is_good();
            outcome.crates.push(Line {
                folder: aim.folder.clone(),
                target,
                standing,
            });
        }
        for ((_, target), (_, aim, was)) in recorded {
            self.remember(&session, aim, target, was, policy == Policy::Afresh)?;
        }
        for export in plan.exports() {
            if let Some(digest) = session
                .outputs(export.step)
                .and_then(|it| it.get(&export.path))
            {
                let to = self.out.join(&export.name);
                self.copy_out(&older, *digest, &to, !export.name.contains('.'))?;
            }
        }
        let mut sources = self.repo.sources()?;
        let mut checked = Vec::with_capacity(befores.len());
        for before in befores {
            let after = sources.of(&self.manifest, &before.folder)?;
            checked.push((before, after));
        }
        let slots: Vec<_> = (0..checked.len()).map(|_| Mutex::new(None)).collect();
        let session_ref = &session;
        std::thread::scope(|scope| {
            for ((before, after), slot) in checked.iter().zip(&slots) {
                scope.spawn(move || {
                    let mut partial = Outcome {
                        ok: true,
                        is_narrow: false,
                        ran: Vec::new(),
                        reused: 0,
                        crates: Vec::new(),
                        failures: Vec::new(),
                        notes: Vec::new(),
                        wrote: Vec::new(),
                        deleted: Vec::new(),
                        differs: Vec::new(),
                        outdated: BTreeSet::new(),
                    };
                    let result = self
                        .keep_answers(session_ref, before, after, answers, &mut partial)
                        .map(|()| partial);
                    *slot
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(result);
                });
            }
        });
        for slot in slots {
            let result = slot
                .into_inner()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .context("keep_answers worker didn't report")?;
            let result = result?;
            outcome.wrote.extend(result.wrote);
            outcome.deleted.extend(result.deleted);
            outcome.differs.extend(result.differs);
            outcome.outdated.extend(result.outdated);
        }
        outcome.ok &= outcome.differs.is_empty();
        // They are of the MIR that Git has now.
        if outcome.ok && answers != Answers::Skip {
            let kept = chains.iter().filter_map(|it| it.program.as_deref());
            for folder in kept.filter(|it| lines::path(&self.repo, it).exists()) {
                lines::keep(self, folder, answers, &mut outcome)?;
            }
        }
        Ok((outcome, folders))
    }

    /// Whether an aim's crate is proved with just those that its name brings.
    fn is_usual(&self, plan: &Plan, aim: &Aim) -> bool {
        let folder = aim.folder.strip_prefix("rattle/").unwrap_or(&aim.folder);
        let Some(below) = self.manifest.below(folder) else {
            return false;
        };
        let steps = aim.needs.iter().filter_map(|it| plan.step(*it));
        let bodies = steps.filter(|it| it.kind == Kind::Bodies);
        let used: BTreeSet<_> = bodies.map(|it| it.crate_name.as_str()).collect();
        let usual = below.iter().map(String::as_str).chain([name_of(folder)]);
        usual.collect::<BTreeSet<_>>() == used
    }

    /// Records what the run did for a crate, with why, from what the last run here had.
    fn remember(
        &self,
        session: &Session<'_>,
        aim: &Aim,
        target: Target,
        was: Was,
        is_afresh: bool,
    ) -> Result<()> {
        let last = self.repo.record(&aim.folder, target)?;
        let only = match &aim.claim {
            Claim::Trial { only } => only.clone(),
            _ => Vec::new(),
        };
        let record = explain::record(session, aim, was, only, last.as_ref(), is_afresh);
        self.repo.set_record(&aim.folder, target, &record)
    }

    fn copy_out(
        &self,
        older: &Older,
        digest: snek::Digest,
        to: &Path,
        is_executable: bool,
    ) -> Result<()> {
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
        outcome: &mut Outcome,
    ) -> Result<()> {
        let folder = format!("rattle/{}", before.folder);
        let aims = session
            .plan()
            .aims()
            .iter()
            .filter(|it| it.folder == folder);
        let mut printed = aims.filter_map(|it| match &it.claim {
            Claim::Answered { printed, ran } => {
                (ledger::settle(session, it) == Standing::Answered).then_some((printed, ran))
            }
            _ => None,
        });
        let Some((printed, ran)) = printed.next() else {
            return Ok(());
        };
        let wanted = repo::wanted(&self.manifest, &before.folder)?;
        let read = |(step, path): &(StepId, String)| -> Result<String> {
            let outputs = session.outputs(*step).and_then(|it| it.get(path));
            let digest = outputs.with_context(|| format!("{path} is gone"))?;
            Ok(fs::read_to_string(self.store.file(*digest)?)?)
        };

        // Most unchanged programs can be checked against the files already beside their
        // committed MIR. This avoids parsing the package and re-materializing every
        // output. C interfaces and custom shown/calls outputs still take the complete
        // path because their contracts need the package contents.
        if answers == Answers::Check
            && sources_after == before.sources
            && self.manifest.c(&before.folder).is_none()
            && wanted.shown.is_empty()
            && wanted.calls.is_none()
        {
            let place = self.repo.root.join(&folder).join("mir");
            let package = session
                .outputs(printed.0)
                .and_then(|it| it.get(&printed.1))
                .copied();
            let valid = package.is_some_and(|package| {
                self.mirs.renew(package)
                    && mir::committed(&place).ok() == Some(package)
                    && fs::read(place.join(repo::SOURCES_FILE)).ok().as_deref()
                        == Some(before.sources.as_bytes())
            });
            if valid {
                let mut answered = BTreeMap::new();
                let mut valid = true;
                for ((function, name), ran) in wanted.ran().zip(ran) {
                    let Ok(text) = read(ran) else {
                        valid = false;
                        break;
                    };
                    if session
                        .outputs(ran.0)
                        .and_then(|it| it.get(&ran.1))
                        .is_none()
                    {
                        valid = false;
                        break;
                    }
                    if wanted.calls.as_ref() != Some(function) {
                        let short = answers::short(function);
                        if answered.insert(short.to_owned(), text).is_some() {
                            valid = false;
                            break;
                        }
                    }
                }
                if valid {
                    let mut cases = before.cases.clone();
                    valid = cases::answer(&mut cases, &answered).is_ok();
                    let path = place.join(cases::FILE);
                    valid &= if cases.is_empty() {
                        !path.exists()
                    } else {
                        fs::read(&path).ok().as_deref() == Some(cases::write(&cases).as_bytes())
                    };
                }
                if valid {
                    return Ok(());
                }
            }
        }

        let json = read(printed)?.into_bytes();
        let package = Package::read(&json).map_err(|it| anyhow::anyhow!("print.sh gave {it}"))?;
        ensure!(
            sources_after == before.sources,
            "a source of {folder} changed while it was proved, so prove it again"
        );
        let mut beside = Vec::new();
        if let Some(c) = self.manifest.c(&before.folder) {
            c::check(&self.repo.root.join(&folder), c, &package.interface)?;
        }
        if !wanted.shown.is_empty() {
            let text = pkg::text(&json, &wanted.shown).map_err(|it| anyhow::anyhow!(it))?;
            beside.push(("shown.mir".to_owned(), text));
        }
        let program = self.mirs.add(&json)?;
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
        let place = self.repo.root.join(&folder).join("mir");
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
                outcome.deleted.push(shown);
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
                outcome.wrote.push(shown);
            }
        }
        if !differs.is_empty() {
            let name = self.manifest.kept_in(&before.folder);
            outcome.outdated.extend(name.map(str::to_owned));
            outcome.differs.extend(differs);
        }
        Ok(())
    }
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

/// Those of the programs whose MIR we keep, for Rust, LLVM or TypeScript.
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
            mir::Kind::Mir => mir::committed(&repo.root.join("rattle").join(folder))?,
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
    let folders = kept(&manifest, words)?;
    let (mut sources, mut stale) = (repo.sources()?, Vec::new());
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
    for folder in &folders {
        if affected::is_stale(&repo, &manifest, &mut sources, folder)? {
            stale.extend(manifest.kept_in(folder));
        }
    }
    let stale = stale.join(" ");
    ensure!(
        stale.is_empty(),
        "the MIR that Git has of {stale} is of other sources than these. On x86-64 Linux, `just mir {stale}` proves them, and `just upload {stale}` uploads it"
    );
    let releases = Releases::of(&manifest.root().repository);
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
    Ok(())
}

fn upload(words: &[String], is_check: bool) -> Result<ExitCode> {
    if is_check {
        let repo = Repo::find()?;
        let manifest = repo.manifest()?;
        let releases = Releases::of(&manifest.root().repository);
        let folders = kept(&manifest, words)?;
        for kind in mir::Kind::ALL {
            let named = committed(&repo, &manifest, &folders, kind)?;
            releases.check(&named, kind)?;
            println!(
                "the releases have the {} of all {}",
                kind.shown(),
                named.len()
            );
        }
        return Ok(ExitCode::SUCCESS);
    }
    let host = Host::open()?;
    let folders = kept(&host.manifest, words)?;
    let chains = folders.iter().map(|it| host.chain(it));
    let chains = chains.collect::<Result<Vec<_>>>()?;
    let mode = Mode::Prove { executable: None };
    let ran = host.run(&chains, &mode, Policy::Reuse, Answers::Check)?;
    if !ran.0.ok {
        return finish(ran, false, false);
    }
    release(&host, &folders)?;
    Ok(ExitCode::SUCCESS)
}

/// Uploads what Git has the hashes of for these programs, which a run here just proved.
fn release(host: &Host, folders: &[String]) -> Result<()> {
    let releases = Releases::of(&host.manifest.root().repository);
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
            println!("the releases have the {shown} of all {}", named.len());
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
    if !store.has_grown() {
        return;
    }
    let done = cache().and_then(|it| store::collect(&it, limits, SystemTime::now(), false));
    // It says nothing about what was proven, and the next run tries again.
    if let Err(error) = done {
        eprintln!("snek didn't tidy its cache: {error:#}");
    }
}

fn stamp_files(
    root: &Path,
    path: &Path,
    files: &mut Vec<(String, snek::Digest)>,
    seen: &Seen,
) -> Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.is_dir() {
        let mut children: Vec<_> = fs::read_dir(path)?.collect::<std::io::Result<Vec<_>>>()?;
        children.sort_by_key(|it| it.file_name());
        for child in children {
            stamp_files(root, &child.path(), files, seen)?;
        }
    } else if meta.is_file() {
        let shown = path
            .strip_prefix(root)
            .with_context(|| format!("{} isn't below the checkout", path.display()))?
            .to_str()
            .with_context(|| format!("{} isn't UTF-8", path.display()))?
            .to_owned();
        files.push((shown, repo::looked(path, seen)?));
    }
    Ok(())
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
        for failure in &outcome.failures {
            print!(
                "{}{}",
                failure.text,
                failure.broken.as_deref().unwrap_or_default()
            );
            println!("error: {} failed", failure.step);
        }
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

/// Has Rattle's interpreter run what the tests compare with, as `prove --check` does.
#[cfg(unix)]
fn interpret(words: &tester::Words, limits: Limits) -> Result<ExitCode> {
    ensure!(words.cargo.is_empty(), "Rattle's interpreter runs no Cargo");
    let host = Host::open()?;
    let names = if words.crates.is_empty() {
        host.manifest.kept().map(|it| it.0.to_owned()).collect()
    } else {
        words.crates.clone()
    };
    let chains = host.crates().chains(&names, Folders::Each)?;
    for (name, chain) in names.iter().zip(&chains) {
        ensure!(
            chain.program.is_some(),
            "`{name}` has no {} in its snek.toml, so no answers",
            repo::TRANSLATED
        );
    }
    let policy = if words.no_cache {
        Policy::Afresh
    } else {
        Policy::Reuse
    };
    let mode = Mode::Prove { executable: None };
    let ran = host.run(&chains, &mode, policy, Answers::Check);
    tidy(&host.store, limits);
    finish(ran?, false, false)
}

fn run(cli: Cli) -> Result<ExitCode> {
    let limits = cli.keep.limits();
    match cli.command {
        Task::Check { chosen, only, raw } => {
            let host = Host::open()?;
            let chains = if chosen.crates.is_empty() {
                let (lines, _) = host.standings(&[], Some(Target::Mir))?;
                let proven = |it: &Chain| {
                    let folder = it
                        .folders
                        .last()
                        .and_then(|it| it.strip_prefix(&host.repo.root).ok());
                    lines.iter().any(|line| {
                        line.standing.is_good() && folder == Some(Path::new(&line.folder))
                    })
                };
                host.all()?.into_iter().filter(|it| !proven(it)).collect()
            } else {
                host.crates().chains(&chosen.crates, Folders::Each)?
            };
            let mut ran = host.run(&chains, &Mode::Trial { only }, Policy::Reuse, Answers::Skip);
            if let Ok((outcome, _)) = &mut ran {
                misses::explain(&host, &chains, outcome);
            }
            tidy(&host.store, limits);
            finish(ran?, chosen.json, raw)
        }
        Task::Prove {
            chosen,
            no_cache,
            write,
            affected,
            upload,
            check,
            executable,
            o3,
            tests,
            unproved,
            foreign,
            image,
            axiom,
            out,
            raw,
        } => {
            let mut host = Host::open()?;
            if let Some(out) = out {
                host.out = out;
            }
            let level = match o3 {
                true => Some(Level::O3),
                false => executable.then_some(Level::Default),
            };
            let mode = match (tests, unproved, image) {
                (_, _, Some(image)) => {
                    let image = fs::read(&image)
                        .with_context(|| format!("can't read {}", image.display()))?;
                    Mode::Joined {
                        image: host.store.add_bytes(&image)?,
                        axioms: (!unproved).then_some(axiom),
                    }
                }
                (true, ..) => Mode::Tests,
                (_, true, _) => Mode::Unproved,
                _ if foreign => Mode::Foreign,
                _ => Mode::Prove { executable: level },
            };
            let answers = match (write, check) {
                (true, _) => Answers::Write,
                (_, true) => Answers::Check,
                _ => Answers::Skip,
            };
            let use_checked = chosen.crates.is_empty()
                && !no_cache
                && std::env::var_os("RATTLE2_NO_CACHE").is_none()
                && answers == Answers::Check
                && matches!(mode, Mode::Prove { executable: None });
            if use_checked && host.checked_hit()? {
                let outcome = Outcome {
                    ok: true,
                    is_narrow: false,
                    ran: Vec::new(),
                    reused: 0,
                    crates: Vec::new(),
                    failures: Vec::new(),
                    notes: Vec::new(),
                    wrote: Vec::new(),
                    deleted: Vec::new(),
                    differs: Vec::new(),
                    outdated: BTreeSet::new(),
                };
                return finish((outcome, BTreeMap::new()), chosen.json, raw);
            }
            let mut left_out = Vec::new();
            let chains = if chosen.crates.is_empty() {
                ensure!(mode == Mode::Prove { executable: None }, "say which crate");
                let (chains, foreign) = host.without_images(host.all()?)?;
                left_out = foreign;
                chains
            } else if affected {
                let folders = affected::folders(&host.repo, &host.manifest, &chosen.crates)?;
                let chains = folders.iter().map(|it| host.chain(it));
                chains.collect::<Result<_>>()?
            } else {
                // Every other mode is about the last crate alone.
                let folders = match mode {
                    Mode::Prove { executable: None } => Folders::Each,
                    _ => Folders::Chain,
                };
                let chains = host.crates().chains(&chosen.crates, folders)?;
                ensure!(
                    answers == Answers::Skip || chains.iter().all(|it| it.program.is_some()),
                    "--write and --check need programs that we translate, and one of these has no {} in its snek.toml",
                    repo::TRANSLATED
                );
                chains
            };
            let policy = if no_cache {
                Policy::Afresh
            } else {
                Policy::Reuse
            };
            let mut ran = host.run(&chains, &mode, policy, answers);
            tidy(&host.store, limits);
            if let Ok((outcome, _)) = &mut ran {
                outcome.notes.extend(left_out);
            }
            let done = finish(ran?, chosen.json, raw)?;
            if use_checked && done == ExitCode::SUCCESS {
                host.mark_checked()?;
            }
            if upload && done == ExitCode::SUCCESS {
                let programs: Vec<_> = chains.into_iter().filter_map(|it| it.program).collect();
                release(&host, &programs)?;
            }
            Ok(done)
        }
        Task::Lookup(it) => lookup::run(&it),
        Task::Status { chosen, target } => {
            let host = Host::with(Repo::find()?, Policy::OnlyLook)?;
            let (lines, folders) = host.standings(&chosen.crates, target)?;
            let text = if chosen.json {
                json(&lines)?
            } else {
                report::ledger(&lines, &folders)
            };
            println!("{}", text.trim_end());
            Ok(ExitCode::SUCCESS)
        }
        Task::Cache(Cache::Prune {
            dry_run,
            json: is_json,
        }) => {
            let now = SystemTime::now();
            let mut done = store::collect(&cache()?, limits, now, dry_run)?;
            let rust = rs::cache::Cache::new(&cache()?).collect(limits, now, dry_run)?;
            done.copies = done.copies.saturating_add(rust.files);
            done.freed = done.freed.saturating_add(rust.freed);
            done.left = done.left.saturating_add(rust.left);
            if is_json {
                println!("{}", json(&done)?);
            } else {
                let megabytes = |it: u64| it.div_ceil(1_000_000);
                println!(
                    "{} {} steps and {} files with {} MB, and {} MB are left",
                    if dry_run { "would delete" } else { "deleted" },
                    done.entries,
                    done.objects.saturating_add(done.copies),
                    megabytes(done.freed),
                    megabytes(done.left)
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Task::Cache(Cache::Verify { json: is_json }) => {
            let done = Store::open(&cache()?, SystemTime::now())?.verify()?;
            if is_json {
                println!("{}", json(&done)?);
            } else {
                for it in &done.damaged {
                    println!("damaged {it}");
                }
                let files = done.objects.saturating_add(done.copies);
                println!("read {} steps and {files} files", done.entries);
            }
            Ok(ExitCode::from(u8::from(!done.damaged.is_empty())))
        }
        Task::Explain { chosen, target } => {
            let repo = Repo::find()?;
            let manifest = repo.manifest()?;
            let folders = manifest.crates().map(|it| format!("rattle/{it}"));
            let folders: BTreeMap<_, _> = folders.map(|it| (name_of(&it).to_owned(), it)).collect();
            let mut asked = Vec::new();
            for word in &chosen.crates {
                asked.push(if word.contains('/') {
                    let folder =
                        fs::canonicalize(word).with_context(|| format!("no folder {word}"))?;
                    let folder = folder
                        .strip_prefix(fs::canonicalize(&repo.root)?)
                        .context("only crates of this checkout have records")?;
                    folder.display().to_string()
                } else {
                    format!("rattle/{}", manifest.folder(word)?)
                });
            }
            let is_all = asked.is_empty();
            if is_all {
                asked.extend(folders.values().cloned());
            }
            let mut found = Vec::new();
            for folder in asked {
                let before = found.len();
                for it in Target::ALL
                    .into_iter()
                    .filter(|it| target.is_none_or(|only| *it == only))
                {
                    if let Some(record) = repo.record(&folder, it)? {
                        found.push(Explained {
                            folder: folder.clone(),
                            target: it,
                            record,
                        });
                    }
                }
                ensure!(
                    is_all || found.len() > before,
                    "nothing ran here for {folder}"
                );
            }
            if chosen.json {
                println!("{}", json(&found)?);
            } else {
                for it in &found {
                    print!(
                        "{}",
                        report::explain(&it.folder, it.target, &it.record, &folders)
                    );
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Task::Fetch { crates } => fetch(&crates).map(|()| ExitCode::SUCCESS),
        Task::Upload { crates, check } => upload(&crates, check),
        Task::Lines { crates } => lines::write(&crates).map(|()| ExitCode::SUCCESS),
        Task::Inspect(Inspect::Mir { program, functions }) => {
            let repo = Repo::find()?;
            let manifest = repo.manifest()?;
            let bytes = mir_of(&repo, &manifest, &program)?;
            let text = pkg::text(&bytes, &functions).map_err(|it| anyhow::anyhow!(it))?;
            std::io::stdout().write_all(text.as_bytes())?;
            Ok(ExitCode::SUCCESS)
        }
        Task::Inspect(Inspect::Wide { catalog, programs }) => {
            let repo = Repo::find()?;
            let manifest = repo.manifest()?;
            let catalog = catalog.unwrap_or_else(|| repo.root.join(wide::CATALOG));
            let text = fs::read_to_string(&catalog)
                .with_context(|| format!("can't read {}", catalog.display()))?;
            let catalog = wide::Catalog::read(&text)?;
            let programs = match programs.is_empty() {
                true => manifest.programs().map(|it| it.0.to_owned()).collect(),
                false => programs,
            };
            for name in programs {
                let bytes = mir_of(&repo, &manifest, &name)?;
                let program = pkg::program(&bytes).map_err(|it| anyhow::anyhow!(it))?;
                let found = catalog.check(&program);
                print!(
                    "{}",
                    found.with_context(|| format!("in {name}"))?.text(&name)
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Task::List { program } => {
            let manifest = Repo::find()?.manifest()?;
            let lines: Vec<_> = match program {
                Some(it) => manifest
                    .chain(manifest.folder(&it)?)
                    .context("it is a crate")?,
                None => manifest.programs().map(|it| it.0.to_owned()).collect(),
            };
            println!("{}", lines.join("\n"));
            Ok(ExitCode::SUCCESS)
        }
        Task::Pins { name } => {
            let manifest = Repo::find()?.manifest()?;
            match name {
                Some(it) => println!("{}", manifest.root().pin(&it)?),
                None => print!("{}", Repo::pins(manifest.root(), &caches()?)?.shell),
            }
            Ok(ExitCode::SUCCESS)
        }
        #[cfg(unix)]
        Task::Test(words) => {
            words.check()?;
            let interpreted = if words.is_interpreted() {
                interpret(&words, limits)?
            } else {
                ExitCode::SUCCESS
            };
            if words.is_only_interpreted() {
                return Ok(interpreted);
            }
            let tested = tester::run(&words, &caches()?)?;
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
        Task::Upstream { harness } => {
            let repo = Repo::find()?;
            let manifest = repo.manifest()?;
            let is_known = manifest.sources(&harness)?.is_some();
            anyhow::ensure!(is_known, "no snek.toml says what {harness} builds");
            upstream::prepare(&repo.root, &manifest, &harness)?;
            Ok(ExitCode::SUCCESS)
        }
        Task::Bench(words) => {
            let host = Host::open()?;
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
        Task::Rs { task } => rs::run(task, limits).map(|()| ExitCode::SUCCESS),
        Task::C(task) => c::run(task).map(|()| ExitCode::SUCCESS),
        Task::Js(it) => js::run(it).map(|()| ExitCode::SUCCESS),
        Task::Ffi(task) => ffi::run(task).map(|()| ExitCode::SUCCESS),
    }
}

/// The JSON of a crate's MIR, which this host has to have.
fn mir_of(repo: &Repo, manifest: &Manifest, name: &str) -> Result<Vec<u8>> {
    let folder = repo.root.join("rattle").join(manifest.folder(name)?);
    let bytes = Mirs::new(&cache()?, mir::Kind::Mir).read(mir::committed(&folder)?);
    bytes.with_context(|| {
        format!("this host lacks the MIR of {name}, which `snek fetch {name}` gets")
    })
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(2)
        }
    }
}
