//! What `snek test` starts, all of which ends with it.

use super::environment::{limited, number};
use crate::sandbox::process;
use anyhow::{Context, Result, anyhow, ensure};
use std::collections::BTreeMap;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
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
    _clean: Arc<dyn Fn() + Send + Sync>,
}

/// Keep tests that abort on purpose from leaving core files.
pub fn leave_no_cores() -> Result<()> {
    crate::unix::leave_no_cores().context("can't turn off core files")
}

impl Processes {
    /// Ends them all, and then this process, when it is asked to end. `clean` runs before that.
    pub fn new(
        environment: Environment,
        clean: impl Fn() + Send + Sync + 'static,
    ) -> Result<Arc<Self>> {
        leave_no_cores()?;
        let clean: Arc<dyn Fn() + Send + Sync> = Arc::new(clean);
        process::on_signal(&clean)?;
        Ok(Arc::new(Processes {
            environment,
            _clean: clean,
        }))
    }

    /// Runs a command with its stdout and stderr split or merged in pipe order.
    pub fn run(&self, mut command: Command, is_split: bool) -> Result<Done> {
        command.stdin(Stdio::null());
        let result = if is_split {
            process::output(&mut command)?
        } else {
            let (reader, writer) = std::io::pipe()?;
            command.stderr(writer.try_clone()?).stdout(writer);
            let (child, group) = process::spawn(&mut command)?;
            drop(command); // Release both parent writers before draining.
            process::drain(child, group, reader, std::io::empty(), None)?
        };
        Ok(Done {
            status: number(result.status),
            output: String::from_utf8_lossy(&result.stdout).into_owned(),
            errors: String::from_utf8_lossy(&result.stderr).into_owned(),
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
