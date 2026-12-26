//! What `snek test` starts, all of which ends with it.

use super::environment::{limited, number};
use crate::unix::{Signal, kill_process_group};
use anyhow::{Context, Result, anyhow, ensure};
use std::collections::BTreeMap;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

#[cfg(test)]
pub use super::environment::without_cargos;
pub use super::environment::{Environment, command, of_signal, which};

/// How a process ended.
pub struct Done {
    pub status: i32,
    pub output: String,
    pub errors: String,
}

/// The processes that run now, and what each new one gets.
pub struct Processes {
    pub environment: Environment,
    running: Mutex<Running>,
    ended: Condvar,
}

#[derive(Default)]
struct Running {
    groups: BTreeMap<i32, Signal>,
    is_stopping: bool,
}

/// Some tests abort on purpose, and QEMU would leave a core file of that.
pub fn leave_no_cores() -> Result<()> {
    crate::unix::leave_no_cores().context("can't turn off core files")
}

impl Processes {
    /// Ends them all, and then this process, when it is asked to end. `clean` runs before that.
    pub fn new(environment: Environment, clean: impl Fn() + Send + 'static) -> Result<Arc<Self>> {
        leave_no_cores()?;
        let ours = Arc::new(Processes {
            environment,
            running: Mutex::default(),
            ended: Condvar::new(),
        });
        let mut signals = signal_hook::iterator::Signals::new([
            signal_hook::consts::SIGHUP,
            signal_hook::consts::SIGINT,
            signal_hook::consts::SIGTERM,
        ])?;
        let these = Arc::clone(&ours);
        thread::spawn(move || {
            if signals.forever().next().is_some() {
                these.stop();
                clean();
                std::process::exit(143);
            }
        });
        Ok(ours)
    }

    fn running(&self) -> MutexGuard<'_, Running> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Never returns once `stop` began, as this process then ends.
    fn unless_stopping<'a>(&self, mut running: MutexGuard<'a, Running>) -> MutexGuard<'a, Running> {
        while running.is_stopping {
            running = self
                .ended
                .wait(running)
                .unwrap_or_else(PoisonError::into_inner);
        }
        running
    }

    /// Ends all, and waits until each did. No other starts after that.
    fn stop(&self) {
        let mut running = self.running();
        running.is_stopping = true;
        for (group, signal) in &running.groups {
            // One that already ended is no error.
            let _ = kill_process_group(*group, *signal);
        }
        while !running.groups.is_empty() {
            running = self
                .ended
                .wait(running)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Runs a command, and gives its status and what it printed, with `is_split` its stdout and stderr apart.
    pub fn run(&self, command: Command, is_split: bool) -> Result<Done> {
        self.run_until(command, is_split, Signal::KILL)
    }

    /// The same for a command that this signal ends, with all that it started.
    pub fn run_until(
        &self,
        mut command: Command,
        is_split: bool,
        ends_with: Signal,
    ) -> Result<Done> {
        // So that `stop` also reaches what it starts.
        command.stdin(Stdio::null()).process_group(0);
        let (mut output, writer) = std::io::pipe()?;
        let mut errors = None;
        if is_split {
            let (reader, writer) = std::io::pipe()?;
            command.stderr(writer);
            errors = Some(reader);
        } else {
            command.stderr(writer.try_clone()?);
        }
        command.stdout(writer);
        let mut child = {
            let mut running = self.unless_stopping(self.running());
            let child = command.spawn();
            let child =
                child.with_context(|| format!("can't start {:?}", command.get_program()))?;
            running.groups.insert(i32::try_from(child.id())?, ends_with);
            child
        };
        let group = i32::try_from(child.id())?;
        // It has our ends of the pipes, which would never close.
        drop(command);
        let (mut printed, mut said) = (Vec::new(), Vec::new());
        let read = thread::scope(|scope| {
            let other = scope.spawn(|| errors.map_or(Ok(0), |mut it| it.read_to_end(&mut said)));
            let own = output.read_to_end(&mut printed);
            let other = other.join().unwrap_or(Ok(0));
            own.and(other)
        });
        let status = child.wait();
        let mut running = self.running();
        running.groups.remove(&group);
        self.ended.notify_all();
        // What `stop` ended has no result, and this process would end with that of its caller.
        drop(self.unless_stopping(running));
        read?;
        Ok(Done {
            status: number(status?),
            output: String::from_utf8_lossy(&printed).into_owned(),
            errors: String::from_utf8_lossy(&said).into_owned(),
        })
    }

    /// A command with our variables and these.
    pub fn command(
        &self,
        program: impl AsRef<std::ffi::OsStr>,
        more: &BTreeMap<String, String>,
    ) -> Command {
        command(&self.environment, program.as_ref(), more)
    }

    /// The command that runs this program with a limit on the CPU time of each of its processes.
    pub fn limited(
        &self,
        program: impl AsRef<std::ffi::OsStr>,
        more: &BTreeMap<String, String>,
    ) -> Command {
        limited(&self.environment, program, more)
    }

    /// What a command prints, or an error with what it says.
    pub fn output_of(&self, command: Command) -> Result<String> {
        let shown = format!("{:?} {:?}", command.get_program(), command.get_args());
        let done = self.run(command, true)?;
        ensure!(done.status == 0, "{shown}: {}", done.errors.trim());
        Ok(done.output)
    }
}

/// Does this for each of these, as many at once as there are lanes, and gives what came of each in the same order.
pub fn each<T: Sync, R: Send>(
    items: &[T],
    lanes: usize,
    act: impl Fn(&T) -> Result<R> + Sync,
) -> Result<Vec<R>> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut found = Vec::new();
        while let index = next.fetch_add(1, Ordering::Relaxed)
            && let Some(it) = items.get(index)
        {
            found.push((index, act(it)));
        }
        found
    };
    let mut found = Vec::with_capacity(items.len());
    thread::scope(|scope| {
        let lanes = (0..lanes.min(items.len())).map(|_| scope.spawn(work));
        for lane in lanes.collect::<Vec<_>>() {
            found.extend(lane.join().map_err(|_| anyhow!("a thread panicked"))?);
        }
        Ok::<_, anyhow::Error>(())
    })?;
    found.sort_by_key(|it| it.0);
    found.into_iter().map(|it| it.1).collect()
}
