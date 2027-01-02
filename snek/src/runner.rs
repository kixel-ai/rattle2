//! Has `rattle/snek_runner` run a plan and say what holds then, so that no bug of ours can call a crate proven.
//!
//! It is Rattle's own program, and trusts nothing of the plan: it reads the crates from the disk, starts the sandboxes, and reads and
//! writes the receipts of steps. This keeps the files of the cache for it, each of which it hashes before a step reads it. What it
//! says is then told to a [`Session`], from which `snek` explains, records and exports as it always did, and [`Verdicts::agree`]
//! compares what that shows with what the runner said. So nothing is shown that either of them doesn't.
//!
//! Both sides speak through its standard streams, in messages of numbers of 32 bits, and of texts and lists after how long they are.

use crate::bundle;
use crate::chains::Crates;
use crate::drive::{self, Printed};
use crate::heavy::{Guard as HeavyGuard, HeavySlots};
use crate::repo::{Pins, Repo};
use crate::sandbox::Sandbox;
use crate::store::{Store, Trust};
use crate::toolchain::Check;
use anyhow::{Context, Result, anyhow, bail, ensure};
use snek::Digest;
use snek::explain::{Record, Was, Why};
use snek::ledger::Standing;
use snek::manifest;
use snek::plan::{Aim, Claim, Crate, From, Kind, Mode, Plan, Step, StepId};
use snek::session::{Ended, Found, Order, Outputs, Policy, Session, Toolchain};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread;
use std::time::Instant;
use tempfile::{NamedTempFile, TempPath};

mod setup;
#[cfg(test)]
mod test;

pub(crate) use setup::{install, is_missing, label};

const LOOK: u8 = 1;
const WANT: u8 = 2;
const MADE: u8 = 3;
const FOUND: u8 = 4;
const ENDED: u8 = 5;
const VERDICTS: u8 = 6;
const TOOLCHAIN: u8 = 7;
const RECORDS: u8 = 8;

/// The stack that foreign code of someone else's image gets, as in `snek`'s plan.
const STACK: usize = 1 << 20;

/// What the command may show. The runner takes no other claim from the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Prove,
    Check,
    Status,
    Tests,
    Build,
}

impl Action {
    pub fn of(mode: &Mode) -> Self {
        match mode {
            Mode::Prove { .. }
            | Mode::Linked(_)
            | Mode::HostedLinked { .. }
            | Mode::Joined {
                axioms: Some(_), ..
            } => Action::Prove,
            Mode::Trial { .. } => Action::Check,
            Mode::Tests => Action::Tests,
            _ => Action::Build,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Action::Prove => "prove",
            Action::Check => "check",
            Action::Status => "status",
            Action::Tests => "tests",
            Action::Build => "build",
        }
    }
}

/// A message on its way.
#[derive(Default)]
struct Message(Vec<u8>);

impl Message {
    fn tagged(tag: u8) -> Self {
        Message(vec![tag])
    }

    fn number(&mut self, it: usize) {
        // Nothing here comes near 4 GB, and the runner refuses a message that was cut.
        let it = u32::try_from(it).unwrap_or(u32::MAX);
        self.0.extend(it.to_le_bytes());
    }

    fn flag(&mut self, it: bool) {
        self.0.push(it.into());
    }

    fn text(&mut self, it: impl AsRef<[u8]>) {
        self.number(it.as_ref().len());
        self.0.extend(it.as_ref());
    }

    fn path(&mut self, it: &Path) {
        self.text(it.as_os_str().as_encoded_bytes());
    }

    fn digest(&mut self, it: Digest) {
        self.0.extend(it.as_bytes());
    }

    fn texts(&mut self, them: &[String]) {
        self.number(them.len());
        them.iter().for_each(|it| self.text(it));
    }

    fn maybe<T>(&mut self, it: Option<T>, write: impl FnOnce(&mut Self, T)) {
        self.flag(it.is_some());
        if let Some(it) = it {
            write(self, it);
        }
    }
}

/// What is left of a message.
struct Answer(std::io::Cursor<Vec<u8>>);

impl Answer {
    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut bytes = [0; N];
        let read = self.0.read_exact(&mut bytes);
        read.context("the runner's message ends too early")?;
        Ok(bytes)
    }

    fn byte(&mut self) -> Result<u8> {
        Ok(self.array::<1>()?[0])
    }

    fn flag(&mut self) -> Result<bool> {
        Ok(self.byte()? != 0)
    }

    fn number(&mut self) -> Result<usize> {
        Ok(usize::try_from(u32::from_le_bytes(self.array()?))?)
    }

    fn digest(&mut self) -> Result<Digest> {
        Ok(Digest::from_hash(self.array()?))
    }

    fn bytes(&mut self) -> Result<Vec<u8>> {
        let count = u64::try_from(self.number()?)?;
        let mut bytes = Vec::new();
        let read = Read::by_ref(&mut self.0)
            .take(count)
            .read_to_end(&mut bytes)?;
        ensure!(
            u64::try_from(read)? == count,
            "the runner's message ends too early"
        );
        Ok(bytes)
    }

    fn text(&mut self) -> Result<String> {
        Ok(String::from_utf8(self.bytes()?)?)
    }

    fn list<T>(&mut self, mut one: impl FnMut(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        (0..self.number()?).map(|_| one(self)).collect()
    }

    fn maybe<T>(&mut self, one: impl FnOnce(&mut Self) -> Result<T>) -> Result<Option<T>> {
        if self.flag()? {
            one(self).map(Some)
        } else {
            Ok(None)
        }
    }

    fn outputs(&mut self) -> Result<Outputs> {
        let list = self.list(|it| Ok((it.text()?, it.digest()?)))?;
        Ok(list.into_iter().collect())
    }
}

/// The part that a program has in an image.
enum Part {
    Library,
    Linked(manifest::Foreign),
    Joined { image: Digest, axioms: Vec<String> },
}

/// What a claim is about, from what was asked for.
struct Ask {
    chain: Vec<usize>,
    is_last: bool,
    part: Part,
}

/// What each claim of a plan is about.
#[derive(Default)]
pub struct Asks {
    crates: Vec<(String, Vec<String>)>,
    known: HashMap<(String, Vec<String>), usize>,
    asks: Vec<Ask>,
}

impl Asks {
    /// Notes what the claims are about that a plan just got for these crates in this mode, with the `[foreign]` of the last one.
    pub fn note(
        &mut self,
        plan: &Plan,
        crates: &[Crate],
        mode: &Mode,
        declared: Option<&manifest::Foreign>,
    ) -> Result<()> {
        let last = crates.last().context("a plan for no crate")?;
        ensure!(
            plan.aims().iter().any(|it| it.folder == last.folder),
            "the plan claims nothing of {}",
            last.folder
        );
        for aim in plan.aims().iter().skip(self.asks.len()) {
            let one = crates.iter().find(|it| it.folder == aim.folder);
            let one = one.with_context(|| format!("a claim about {}", aim.folder))?;
            let below = crates
                .iter()
                .filter(|it| one.below.iter().any(|name| name == it.name()));
            let chain = below.chain([one]).map(|it| self.at(it)).collect();
            let is_last = last.folder == aim.folder;
            let part = match (mode, declared) {
                (Mode::Linked(_), Some(it)) if is_last => Part::Linked(it.clone()),
                (
                    Mode::Joined {
                        image,
                        axioms: Some(axioms),
                    },
                    _,
                ) if is_last => Part::Joined {
                    image: *image,
                    axioms: axioms.clone(),
                },
                _ => Part::Library,
            };
            self.asks.push(Ask {
                chain,
                is_last,
                part,
            });
        }
        Ok(())
    }

    fn at(&mut self, it: &Crate) -> usize {
        let one = (it.folder.clone(), it.below.clone());
        *self.known.entry(one.clone()).or_insert_with(|| {
            self.crates.push(one);
            self.crates.len().saturating_sub(1)
        })
    }
}

/// A process of the runner, which only has to be told what to do.
struct Started {
    child: Child,
    group: crate::sandbox::process::Group,
}

impl Drop for Started {
    fn drop(&mut self) {
        crate::sandbox::process::end(&mut self.child, &mut self.group);
    }
}

impl Started {
    /// Waits until it ends by itself. Nothing else may reap it, as its group is killed while its PID is still its own.
    fn wait(&mut self) -> Result<std::process::ExitStatus> {
        crate::sandbox::process::wait(&mut self.child, &mut self.group)
    }
}

/// The runner's program, as it was when this run started.
pub struct Program {
    pub digest: Digest,
    pub printers: BTreeMap<String, Digest>,
    path: PathBuf,
    root: PathBuf,
    host: Message,
    /// One that hashes the compiler, which takes the longest, while `snek` plans.
    first: Mutex<Option<Started>>,
}

impl Program {
    /// Finds and starts it, if there is one.
    #[allow(
        clippy::too_many_arguments,
        reason = "runner startup binds host store, sandbox, pins, selection and optional hosted builder"
    )]
    pub fn open(
        repo: &Repo,
        store: &Store,
        sandbox: &Sandbox,
        pins: &Pins,
        check: Check,
        selection: &crate::Selection,
        publish: bool,
        #[cfg(feature = "llvm")] hosted: Option<&crate::hosted_llvm::Builder>,
    ) -> Result<Option<Self>> {
        // `snek prove snek_runner` replaces its own program.
        let path = store.scratch().join("runner");
        let Some(setup::Installed {
            digest,
            hints,
            printers,
        }) = setup::find(
            store,
            pins,
            sandbox,
            &path,
            selection,
            publish,
            #[cfg(feature = "llvm")]
            hosted,
        )?
        else {
            return Ok(None);
        };
        let mut host = Message::default();
        let [
            stdlib,
            stdlib_hash,
            checkout,
            commit,
            image_tools,
            source,
            executable,
        ] = sandbox.places()
        else {
            bail!("sandbox has the wrong host fields");
        };
        for it in [stdlib, stdlib_hash, checkout, commit] {
            host.text(it.as_encoded_bytes());
        }
        if check == Check::Never {
            host.text(executable.as_encoded_bytes());
        } else {
            // Pin this exact executable for the whole proof. A concurrent
            // build can replace or unlink it between worker invocations.
            let worker = store.scratch().join("worker");
            #[cfg(all(target_os = "linux", not(test)))]
            let executable = "/proc/self/exe";
            std::fs::copy(executable, &worker)?;
            host.path(&worker);
        }
        for it in [image_tools, source] {
            host.text(it.as_encoded_bytes());
        }
        host.digest(crate::toolchain::pinned(pins)?);
        host.0.push(match check {
            Check::First => 0,
            Check::Never => 1,
            Check::BeforeReuse => 2,
        });
        host.number(hints.len() / 32);
        host.0.extend_from_slice(&hints);
        let it = Program {
            digest,
            printers: printers
                .into_iter()
                .map(|(name, bytes)| Ok((name.to_owned(), store.add_bytes(&bytes)?)))
                .collect::<Result<_>>()?,
            path,
            root: repo.root.clone(),
            host,
            first: Mutex::default(),
        };
        if check == Check::Never {
            return Ok(Some(it));
        }
        let first = it.start()?;
        it.first
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(first);
        Ok(Some(it))
    }

    /// A cached whole check still has to verify the compiler. It has no new plan to run.
    pub fn confirm(&self, toolchain: &Toolchain) -> Result<()> {
        let mut child = self.take()?;
        let mut request = Message::default();
        request.text("confirm");
        request.digest(toolchain.compiler);
        write(child.child.stdin.as_mut().context("no stdin")?, &request)?;
        let (tag, mut answer) = receive(child.child.stdout.as_mut().context("no stdout")?)?;
        ensure!(
            tag == TOOLCHAIN && answer.digest()? == toolchain.sandbox && child.wait()?.success(),
            "the runner could not confirm the toolchain"
        );
        Ok(())
    }

    fn start(&self) -> Result<Started> {
        let mut command = Command::new(&self.path);
        command
            .current_dir(&self.root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        let (child, group) = crate::sandbox::process::spawn(&mut command)
            .with_context(|| format!("can't start {}", self.path.display()))?;
        let mut child = Started { child, group };
        write(child.child.stdin.as_mut().context("no stdin")?, &self.host)?;
        Ok(child)
    }

    fn take(&self) -> Result<Started> {
        let first = self
            .first
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        first.map_or_else(|| self.start(), Ok)
    }
}

/// What the runner said of a claim.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
enum Verdict {
    Proven(Option<Digest>),
    Conditional(Vec<String>, Option<Digest>),
    Tested(Digest),
    Trial,
    Unproved,
    Answered,
    Failed(Vec<usize>, Vec<usize>),
    Unknown,
    Wrong,
    Stale(Was, String, Vec<String>),
}

/// What it said of each claim of a plan.
pub struct Verdicts(Vec<Verdict>, Vec<Option<Vec<Why>>>);

impl Verdicts {
    fn read(from: &mut Answer, action: Action) -> Result<Self> {
        let list = from.list(|it| {
            Ok(match it.byte()? {
                0 => Verdict::Proven(it.maybe(Answer::digest)?),
                1 => Verdict::Conditional(it.list(Answer::text)?, it.maybe(Answer::digest)?),
                2 => Verdict::Tested(it.digest()?),
                3 => Verdict::Trial,
                4 => Verdict::Unproved,
                5 => Verdict::Answered,
                6 => Verdict::Failed(it.list(Answer::number)?, it.list(Answer::number)?),
                7 => Verdict::Unknown,
                8 => Verdict::Wrong,
                9 => {
                    let was = match it.byte()? {
                        0 => Was::Proven,
                        1 => Was::Conditional,
                        2 => Was::Tested,
                        3 => Was::Trial,
                        4 => Was::Failed,
                        it => bail!("the runner says a crate was {it}"),
                    };
                    Verdict::Stale(was, it.text()?, it.list(Answer::text)?)
                }
                it => bail!("the runner says a crate is {it}"),
            })
        })?;
        let reasons = if action == Action::Status {
            Vec::new()
        } else {
            from.list(|it| {
                it.maybe(|it| {
                    it.list(|it| {
                        Ok(match it.byte()? {
                            0 => Why::Reused,
                            1 => Why::New,
                            2 => Why::Changed {
                                inputs: it.list(Answer::text)?,
                            },
                            3 => Why::Damaged { reason: it.text()? },
                            4 => Why::Absent,
                            5 => Why::Asked,
                            6 => Why::Trial,
                            it => bail!("the runner gave reason {it}"),
                        })
                    })
                })
            })?
        };
        Ok(Verdicts(list, reasons))
    }

    /// Each reused step was reported by the runner. For any other run it also sends what changed from the previous record.
    pub fn explain(&self, at: usize, record: &mut Record) -> Result<()> {
        if let Some(reasons) = self.1.get(at).context("no explanation from the runner")? {
            ensure!(
                reasons.len() == record.steps.len(),
                "the runner explained a different number of steps"
            );
            for (step, why) in record.steps.iter_mut().zip(reasons) {
                step.why = why.clone();
            }
        } else {
            ensure!(
                record.steps.iter().all(|step| step.why == Why::Reused),
                "the runner left a step unexplained"
            );
        }
        Ok(())
    }

    /// Refuses a plan that the runner calls wrong about any claim, also about one that nobody asked for by itself.
    pub fn refuse_wrong(&self, plan: &Plan) -> Result<()> {
        for (said, aim) in self.0.iter().zip(plan.aims()) {
            ensure!(
                *said != Verdict::Wrong,
                "the plan claims what its steps can't show of {}, or its files changed meanwhile. If they didn't, that is a bug in `snek`",
                aim.folder
            );
        }
        Ok(())
    }

    /// Refuses all that the runner didn't say of this claim too.
    pub fn agree(&self, plan: &Plan, at: usize, standing: &Standing) -> Result<()> {
        let aim = plan.aims().get(at).context("no such claim")?;
        let said = self.0.get(at).context("the runner left out a claim")?;
        let names = |them: &[usize]| -> Vec<String> {
            let steps = them.iter().map(|it| plan.steps().nth(*it));
            steps.flatten().map(|it| it.1.name()).collect()
        };
        let is_same = match (said, standing) {
            (Verdict::Proven(mir), Standing::Proven(it)) => *mir == it.mir(),
            (Verdict::Conditional(foreign, list), Standing::Conditional(it)) => {
                foreign == it.foreign() && *list == it.list()
            }
            (Verdict::Tested(report), Standing::Tested(it)) => *report == it.report(),
            (Verdict::Trial, Standing::Trial(_))
            | (Verdict::Unproved, Standing::Unproved)
            | (Verdict::Answered, Standing::Answered)
            | (Verdict::Unknown, Standing::Unknown) => true,
            (Verdict::Failed(failed, waiting), Standing::Failed { steps, blocked }) => {
                names(failed) == *steps && names(waiting) == *blocked
            }
            (Verdict::Stale(was, step, changed), Standing::Stale(it)) => {
                *was == it.was() && step == it.step() && changed == it.changed()
            }
            _ => false,
        };
        ensure!(
            is_same,
            "the runner says {said:?} of {}, and snek says {standing:?}. That is a bug in one of them",
            aim.folder
        );
        Ok(())
    }
}

/// All that a run needs beside its plan.
pub struct Runner<'a> {
    pub program: &'a Program,
    pub action: Action,
    pub crates: Crates<'a>,
    pub store: &'a Store,
    pub sandbox: &'a Sandbox,
    /// The folder of each crate, by its name.
    pub folders: &'a BTreeMap<String, String>,
}

type Sender<'a> = &'a Mutex<ChildStdin>;

fn write(to: &mut ChildStdin, message: &Message) -> Result<()> {
    let mut whole = u32::try_from(message.0.len())?.to_le_bytes().to_vec();
    whole.extend(&message.0);
    to.write_all(&whole).context("the runner is gone")
}

fn send(to: Sender<'_>, message: &Message) -> Result<()> {
    write(
        &mut to.lock().unwrap_or_else(PoisonError::into_inner),
        message,
    )
}

/// The runner's next message with its tag, or an error once it is gone.
fn receive(from: &mut ChildStdout) -> Result<(u8, Answer)> {
    let mut size = [0; 4];
    from.read_exact(&mut size).context("the runner stopped")?;
    let mut bytes = Vec::new();
    let size = u64::from(u32::from_le_bytes(size));
    from.take(size).read_to_end(&mut bytes)?;
    let mut it = Answer(std::io::Cursor::new(bytes));
    Ok((it.byte()?, it))
}

/// What became of each step.
#[derive(Default)]
struct Told {
    found: HashMap<usize, (Digest, Found)>,
    ended: HashMap<usize, (Digest, Ended, u8)>,
    texts: HashMap<usize, String>,
    history: Message,
}

impl Told {
    fn records(
        &mut self,
        plan: &Plan,
        open: Vec<bool>,
        record: &mut impl FnMut(&Aim) -> Result<Option<Record>>,
    ) -> Result<()> {
        ensure!(
            open.len() == plan.aims().len(),
            "the runner asked about a different number of claims"
        );
        self.history.number(open.len());
        for (aim, &needed) in plan.aims().iter().zip(&open) {
            let last = if needed { record(aim)? } else { None };
            self.history.maybe(last.as_ref(), write_record);
        }
        Ok(())
    }
}

impl Runner<'_> {
    /// Has it run all that the session wants, whose toolchain is this, and tells the session. `record` reads the record of a claim.
    pub fn run(
        &self,
        session: &mut Session<'_>,
        toolchain: &Toolchain,
        asks: &Asks,
        mut record: impl FnMut(&Aim) -> Result<Option<Record>>,
    ) -> Result<(Printed, Verdicts)> {
        let request = self.request(session, toolchain, asks)?;
        let mut child = self.program.take()?;
        // An error drops the child, which may wait for an answer. What it failed for itself, it has printed by then.
        let (mut told, verdicts) =
            self.talk(&mut child.child, session, toolchain, &request, &mut record)?;
        let status = child.wait()?;
        // A wrong plan ends it with 2, and `refuse_wrong` says which claim that is about.
        ensure!(
            status.success() || verdicts.0.contains(&Verdict::Wrong),
            "the runner ended with {status}"
        );
        let printed = replay(session, &mut told)?;
        Ok((printed, verdicts))
    }

    fn talk(
        &self,
        child: &mut Child,
        session: &Session<'_>,
        toolchain: &Toolchain,
        request: &Message,
        record: &mut impl FnMut(&Aim) -> Result<Option<Record>>,
    ) -> Result<(Told, Verdicts)> {
        let plan = session.plan();
        let to = Mutex::new(child.stdin.take().context("no stdin")?);
        let mut from = child.stdout.take().context("no stdout")?;
        send(&to, request)?;

        let steps: Vec<_> = plan.steps().collect();
        let trust = match session.policy() {
            Policy::OnlyLook => Trust::Stamps,
            _ => Trust::Bytes,
        };
        let (asker, asked) = mpsc::channel::<(usize, Digest)>();
        let asked = Mutex::new(asked);
        let failure = Mutex::new(None);
        // What an earlier trial left, until the step that reads it is over.
        let befores = Mutex::new(HashMap::new());
        let heavy = HeavySlots::new(self.store.cache_root(), drive::JOBS)
            .map_err(|it| anyhow!("can't set up heavy-step slots: {it:#}"))?;
        let heavy_guards = Mutex::new(HashMap::<usize, HeavyGuard>::new());
        // Only a failure to write to the runner is an error here, which ends as soon as nothing answers it.
        let note = |done: Result<()>| {
            if let Err(it) = done {
                let mut failure = failure.lock().unwrap_or_else(PoisonError::into_inner);
                failure.get_or_insert(it);
            }
        };
        let done = thread::scope(|scope| {
            let stall = crate::stall::Stall::new();
            let _stall_guard = stall.spawn(scope, "runner", std::process::id(), Some(child.id()));
            struct Cleanup<'a> {
                heavy: &'a HeavySlots,
                guards: &'a Mutex<HashMap<usize, HeavyGuard>>,
            }
            impl Drop for Cleanup<'_> {
                fn drop(&mut self) {
                    self.heavy.cancel();
                    self.guards
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .clear();
                }
            }
            let _cleanup = Cleanup {
                heavy: &heavy,
                guards: &heavy_guards,
            };
            // The threads that look end when this does.
            let asker = asker;
            let count = crate::store::lookers();
            for _ in 0..count.min(steps.len()) {
                scope.spawn(|| {
                    let next = || {
                        let asked = asked.lock().unwrap_or_else(PoisonError::into_inner);
                        asked.recv()
                    };
                    while let Ok((id, key)) = next() {
                        note(send(&to, &self.look(id, key, trust)));
                    }
                });
            }
            let mut told = Told::default();
            let mut starts = HashMap::new();
            // The steps that ran here and whose files are for other runs, by their keys.
            let mut kept = HashMap::new();
            (|| {
                loop {
                    let (tag, mut it) = receive(&mut from)?;
                    match tag {
                        TOOLCHAIN => {
                            ensure!(
                                it.digest()? == toolchain.sandbox,
                                "the runner has another sandbox than snek"
                            );
                        }
                        LOOK => {
                            let _ = asker.send((it.number()?, it.digest()?));
                        }
                        WANT => {
                            let (id, digests) = (it.number()?, it.list(Answer::digest)?);
                            let step = steps.get(id).context("no such step")?.1;
                            starts.insert(id, Instant::now());
                            stall.start(id.to_string(), step.name());
                            let (to, befores, heavy_guards, heavy) =
                                (&to, &befores, &heavy_guards, &heavy);
                            scope.spawn(move || {
                                let done = self.bring(step, &digests, toolchain);
                                let mut out = Message::tagged(WANT);
                                out.number(id);
                                let (error, before) = match done {
                                    Ok(it) if drive::weight(step) >= drive::HEAVY => {
                                        match heavy.acquire() {
                                            Ok(guard) => {
                                                heavy_guards
                                                    .lock()
                                                    .unwrap_or_else(PoisonError::into_inner)
                                                    .insert(id, guard);
                                                (String::new(), it)
                                            }
                                            Err(error) => (format!("{error:#}"), None),
                                        }
                                    }
                                    Ok(it) => (String::new(), it),
                                    Err(it) => (format!("{it:#}"), None),
                                };
                                out.text(error);
                                match &before {
                                    Some(it) => out.path(it.path()),
                                    None => out.text(""),
                                }
                                let mut befores =
                                    befores.lock().unwrap_or_else(PoisonError::into_inner);
                                befores.insert(id, before);
                                drop(befores);
                                note(send(to, &out));
                            });
                        }
                        MADE => {
                            let id = it.number()?;
                            let (is_kept, key) = (it.flag()?, it.digest()?);
                            let files = it.list(|it| Ok((it.digest()?, it.text()?)))?;
                            let trial = it.text()?;
                            if is_kept {
                                kept.insert(id, key);
                            }
                            let step = steps.get(id).context("no such step")?.1;
                            heavy_guards
                                .lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .remove(&id);
                            let to = &to;
                            scope.spawn(move || {
                                let done = self.take(
                                    step,
                                    files,
                                    &trial,
                                    is_kept.then_some(key),
                                    toolchain,
                                );
                                let mut out = Message::tagged(MADE);
                                out.number(id);
                                out.text(done.err().map_or(String::new(), |it| format!("{it:#}")));
                                note(send(to, &out));
                            });
                        }
                        FOUND => {
                            let (id, key, damage) = (it.number()?, it.digest()?, it.text()?);
                            let found = match it.maybe(Answer::outputs)? {
                                Some(it) => Found::Whole(it),
                                None if damage.is_empty() => Found::Nothing,
                                None => Found::Damaged(damage),
                            };
                            told.found.insert(id, (key, found));
                        }
                        ENDED => {
                            let (id, key) = (it.number()?, it.digest()?);
                            let (how, outputs) = (it.byte()?, it.outputs()?);
                            let status = it.byte()?;
                            let text = String::from_utf8_lossy(&it.bytes()?).into_owned();
                            let (word, ended, text) = match how {
                                0 => ("passed", Ended::Passed(outputs), text),
                                1 => ("FAILED", Ended::Refused, text),
                                _ => ("BROKEN", Ended::Broken(text), String::new()),
                            };
                            let step = steps.get(id).context("no such step")?.1;
                            if let Some(ran) = kept.remove(&id)
                                && matches!(ended, Ended::Passed(_))
                            {
                                ensure!(ran == key, "the runner has two keys for {}", step.name());
                                self.store.keep_ran(key)?;
                            }
                            let took = starts
                                .remove(&id)
                                .map_or(0.0, |it| it.elapsed().as_secs_f64());
                            eprintln!("{word} {took:6.1} s  {}", step.name());
                            told.ended.insert(id, (key, ended, status));
                            told.texts.insert(id, text);
                            stall.end(id.to_string());
                            heavy_guards
                                .lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .remove(&id);
                            let mut befores =
                                befores.lock().unwrap_or_else(PoisonError::into_inner);
                            befores.remove(&id);
                        }
                        RECORDS => {
                            told.records(plan, it.list(Answer::flag)?, record)?;
                            send(&to, &told.history)?;
                        }
                        VERDICTS => return Ok((told, Verdicts::read(&mut it, self.action)?)),
                        it => bail!("the runner says {it}, which means nothing"),
                    }
                }
            })()
        });
        let failure = failure.into_inner().unwrap_or_else(PoisonError::into_inner);
        match (done, failure) {
            (Ok(it), _) => Ok(it),
            (Err(it), Some(why)) => Err(it.context(why)),
            (Err(it), None) => Err(it),
        }
    }

    /// Whether the cache has the files of this key's receipt, which the runner reads itself then.
    fn look(&self, id: usize, key: Digest, trust: Trust) -> Message {
        let (is_whole, why) = match self.store.look(key, trust) {
            Found::Whole(_) => (true, String::new()),
            Found::Damaged(why) => (false, why),
            _ => (false, String::new()),
        };
        let mut out = Message::tagged(LOOK);
        out.number(id);
        out.flag(is_whole);
        out.text(why);
        out
    }

    /// Puts what a step reads where it expects that, and returns what an earlier trial left for it.
    fn bring(
        &self,
        step: &Step,
        digests: &[Digest],
        toolchain: &Toolchain,
    ) -> Result<Option<NamedTempFile>> {
        ensure!(digests.len() == step.inputs.len(), "it reads other files");
        for it in digests {
            self.store
                .file(*it)
                .with_context(|| format!("can't provide {it} to {}", step.name()))?;
        }
        let kept = drive::trial_cache(step, toolchain.trials(), self.crates.repo, self.folders);
        match kept {
            Some(path) => drive::unpacked(&path, self.store),
            None => Ok(None),
        }
    }

    /// Takes the files that a step made out of the runner's hands, and keeps them for other runs if there is a key for them.
    fn take(
        &self,
        step: &Step,
        files: Vec<(Digest, String)>,
        kept: &str,
        key: Option<Digest>,
        toolchain: &Toolchain,
    ) -> Result<()> {
        let mut digests = Vec::new();
        for (digest, path) in files {
            let path = TempPath::try_from_path(path)?;
            let file = NamedTempFile::from_parts(File::open(&path)?, path);
            self.store.add(digest, file)?;
            digests.push(digest);
        }
        if !kept.is_empty() {
            let to = drive::trial_cache(step, toolchain.trials(), self.crates.repo, self.folders);
            if let Some(to) = to {
                drive::pack(&to, &mut File::open(kept)?)?;
            }
            std::fs::remove_file(kept)?;
        }
        if let Some(key) = key {
            self.store.pack(key, &digests)?;
        }
        Ok(())
    }

    /// The plan, what each step has to be known of besides, and what is asked of it.
    fn request(
        &self,
        session: &Session<'_>,
        toolchain: &Toolchain,
        asks: &Asks,
    ) -> Result<Message> {
        let plan = session.plan();
        let mut out = Message::default();
        out.text(self.action.word());
        out.0.push(match session.policy() {
            Policy::Reuse => 0,
            Policy::Afresh => 1,
            Policy::OnlyLook => 2,
        });
        out.digest(toolchain.compiler);
        out.number(session.budget());
        out.path(&self.crates.repo.root);
        if self.action == Action::Status {
            out.text("");
        } else {
            out.path(self.store.scratch());
        }
        out.path(&self.store.steps());
        let has_answers = plan.steps().any(|it| it.1.kind == Kind::Answers);
        if has_answers {
            out.path(self.sandbox.cores().path());
        } else {
            out.text("");
        }
        let numbers: BTreeMap<StepId, usize> = plan
            .steps()
            .enumerate()
            .map(|(at, it)| (it.0, at))
            .collect();
        let number = |id: &StepId| numbers.get(id).copied().context("a step that isn't there");
        let mut names = HashMap::new();
        out.number(numbers.len());
        for (id, step) in plan.steps() {
            let next = names.len();
            let about = *names.entry(&step.crate_name).or_insert(next);
            write_step(&mut out, step, about, &number, session.is_reusable(id))?;
        }
        out.number(asks.crates.len());
        for (folder, below) in &asks.crates {
            // The runner reads each crate from disk, even one that only this executable has.
            if let Some(place) = self.crates.externals.place(folder) {
                out.path(place);
            } else if let Some(name) = self.crates.repo.inside(folder)
                && self.crates.manifest.is_brought(name)
            {
                out.path(&bundle::unpack_crate(name, self.store.scratch())?);
            } else if let Some(name) = self.crates.repo.inside(folder)
                && self.crates.repo.written(name).is_some()
            {
                out.path(&self.crates.repo.glue(name));
            } else {
                out.text(folder);
            }
            out.texts(below);
        }
        ensure!(
            asks.asks.len() == plan.aims().len(),
            "nobody noted what a claim is about"
        );
        out.number(asks.asks.len());
        for (ask, aim) in asks.asks.iter().zip(plan.aims()) {
            out.number(ask.chain.len());
            ask.chain.iter().for_each(|it| out.number(*it));
            out.flag(ask.is_last);
            write_part(&mut out, &ask.part)?;
            write_aim(&mut out, aim, &number)?;
        }
        Ok(out)
    }
}

/// Tells a session what the runner did, which has to be all that it wants, and by the same keys.
fn replay(session: &mut Session<'_>, told: &mut Told) -> Result<Printed> {
    let ids: BTreeMap<StepId, usize> = session
        .plan()
        .steps()
        .enumerate()
        .map(|(at, it)| (it.0, at))
        .collect();
    let mut printed = Printed::default();
    while let Some(order) = session.next() {
        let (id, resolved) = match &order {
            Order::Look(id, it) | Order::Run(id, it) => (*id, it),
            _ => bail!("a new order"),
        };
        let at = ids.get(&id).context("no such step")?;
        let differs = || anyhow!("the runner didn't do what snek would of step {at}");
        if matches!(order, Order::Look(..)) {
            let (key, found) = told.found.remove(at).with_context(differs)?;
            ensure!(key == resolved.key, differs());
            session.found(id, found);
        } else {
            let (key, ended, status) = told.ended.remove(at).with_context(differs)?;
            ensure!(key == resolved.key, differs());
            let text = told.texts.remove(at).unwrap_or_default();
            printed.texts.insert(id, text);
            if matches!(ended, Ended::Refused) {
                printed.statuses.insert(id, status);
            }
            session.ended(id, ended);
        }
    }
    ensure!(
        told.found.is_empty() && told.ended.is_empty(),
        "the runner did more than snek would"
    );
    Ok(printed)
}

fn write_step(
    out: &mut Message,
    step: &Step,
    about: usize,
    number: &impl Fn(&StepId) -> Result<usize>,
    reusable: bool,
) -> Result<()> {
    out.text(step.name());
    out.number(about);
    out.texts(&step.command);
    out.number(step.inputs.len());
    for (path, from) in &step.inputs {
        out.text(path);
        match from {
            From::File(digest) => {
                out.flag(false);
                out.digest(*digest);
            }
            From::Step(id) => {
                out.flag(true);
                out.number(number(id)?);
            }
            _ => bail!("a new place for an input"),
        }
    }
    out.texts(&step.outputs);
    out.flag(step.has_checkout);
    out.maybe(step.kept.as_ref(), |out, it| out.text(it));
    out.flag(step.kind.serves_foreign());
    out.flag(step.kind == Kind::Trial);
    out.number(step.kind as usize);
    out.number(drive::weight(step));
    out.flag(reusable);
    out.flag(step.kind == Kind::Answers);
    let links = (step.kind == Kind::Image).then_some(&step.crate_name);
    out.maybe(links, |out, it| out.text(it));
    Ok(())
}

fn write_part(out: &mut Message, part: &Part) -> Result<()> {
    match part {
        Part::Library => out.0.push(0),
        Part::Linked(it) => {
            out.0.push(1);
            out.text(&it.image);
            out.texts(&it.sources);
            out.text(&it.axioms);
            out.number(usize::try_from(it.stack)?);
        }
        Part::Joined { image, axioms } => {
            out.0.push(2);
            out.digest(*image);
            out.number(STACK);
            out.texts(axioms);
        }
    }
    Ok(())
}

fn write_aim(
    out: &mut Message,
    aim: &Aim,
    number: &impl Fn(&StepId) -> Result<usize>,
) -> Result<()> {
    let (tag, place) = match &aim.claim {
        Claim::Proven { mir: None } => (0, None),
        Claim::Proven { mir: Some(it) } => (1, Some(it)),
        Claim::Conditional { axioms: None, .. } => (2, None),
        Claim::Conditional {
            axioms: Some(it), ..
        } => (3, Some(it)),
        Claim::Tested { report, .. } => (4, Some(report)),
        Claim::Trial { .. } => (5, None),
        Claim::Unproved => (6, None),
        Claim::Answered { printed, .. } => (7, Some(printed)),
        _ => bail!("a new claim"),
    };
    out.0.push(tag);
    if let Some((id, path)) = place {
        out.number(number(id)?);
        out.text(path);
    }
    out.number(aim.needs.len());
    for it in &aim.needs {
        out.number(number(it)?);
    }
    Ok(())
}

fn write_record(out: &mut Message, it: &Record) {
    out.0.push(match it.was {
        Was::Proven => 0,
        Was::Conditional => 1,
        Was::Tested => 2,
        Was::Trial => 3,
        // The runner refuses what is no word.
        Was::Failed => 4,
        _ => u8::MAX,
    });
    out.texts(&it.only);
    out.number(it.steps.len());
    for one in &it.steps {
        out.text(&one.name);
        for it in [one.toolchain, one.command, one.key] {
            out.digest(it);
        }
        out.number(one.inputs.len());
        for (path, digest) in &one.inputs {
            out.text(path);
            out.digest(*digest);
        }
        out.flag(one.has_failed);
    }
}
