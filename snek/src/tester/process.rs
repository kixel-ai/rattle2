//! What `snek test` starts, all of which ends with it.

use anyhow::{Context, Result, anyhow, ensure};
use rustix::process::{Pid, Resource, Rlimit, Signal, kill_process_group, setrlimit};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

/// What a test program may use, in seconds of CPU. With a mistake in `mir2rs` a loop may never end, and all of them together would
/// keep the host busy until someone looks. The most that one uses is 40, for the runtime on armv7 in QEMU.
const MOST_CPU: u32 = 200;

/// The variables that a process gets.
pub type Environment = BTreeMap<OsString, OsString>;

/// How a process ended.
pub struct Done {
    /// Its status, or the negative number of the signal that ended it.
    pub status: i32,
    /// What it printed, or only its stdout if both were kept apart.
    pub output: String,
    pub errors: String,
}

/// The processes that run now, and what each new one gets.
pub struct Processes {
    pub environment: Environment,
    running: Mutex<Running>,
    /// Whenever one ended.
    ended: Condvar,
}

#[derive(Default)]
struct Running {
    /// Each with the signal that ends it.
    groups: BTreeMap<i32, Signal>,
    is_stopping: bool,
}

/// This process's own variables, without what `cargo run` adds for the program that it runs, which would tell another Cargo and
/// the tests that they are part of `snek`, and without what has tests take few inputs, which only a target says.
pub fn inherited() -> Environment {
    let is_ours = |name: &OsStr| {
        let name = name.to_string_lossy();
        matches!(
            &*name,
            "CARGO"
                | "CARGO_MANIFEST_DIR"
                | "CARGO_MANIFEST_PATH"
                | "CARGO_PRIMARY_PACKAGE"
                | "RUST_RECURSION_COUNT"
                | "SNEK_SMOKE"
        ) || name.starts_with("CARGO_PKG_")
            || name.starts_with("CARGO_BIN_")
    };
    let mut found: Environment = std::env::vars_os().filter(|it| !is_ours(&it.0)).collect();
    let built = std::env::current_exe().ok();
    let built = built.as_deref().and_then(Path::parent);
    for name in LIBRARIES {
        if let Some(folders) = found.remove(OsStr::new(name))
            && let Some(own) = without_cargos(&folders, built)
        {
            found.insert(name.into(), own);
        }
    }
    // On a Mac, AddressSanitizer looks for leaks only when asked to.
    let mut options = OsString::from("detect_leaks=1");
    if let Some(own) = found.get(OsStr::new("ASAN_OPTIONS")) {
        options.push(":");
        options.push(own);
    }
    found.insert("ASAN_OPTIONS".into(), options);
    found
}

/// Where programs look for libraries first.
pub const LIBRARIES: [&str; 2] = ["LD_LIBRARY_PATH", "DYLD_FALLBACK_LIBRARY_PATH"];

/// These folders without those that Cargo adds, which are its own for what it built and rustc's, or nothing if no other is left.
pub fn without_cargos(folders: &OsStr, built: Option<&Path>) -> Option<OsString> {
    let is_cargos = |it: &PathBuf| {
        built.is_some_and(|built| it.starts_with(built))
            || (it.ends_with("lib") && it.to_string_lossy().contains("/lib/rustlib/"))
    };
    let own: Vec<_> = std::env::split_paths(folders)
        .filter(|it| !it.as_os_str().is_empty() && !is_cargos(it))
        .collect();
    // They came from such a list, so they fit into one.
    let own = std::env::join_paths(own).ok()?;
    (!own.is_empty()).then_some(own)
}

/// The program of this name in that PATH.
pub fn which(environment: &Environment, name: &str) -> Option<PathBuf> {
    let folders = environment.get(OsStr::new("PATH"))?;
    let mut programs = std::env::split_paths(folders).map(|it| it.join(name));
    programs.find(|it| {
        use std::os::unix::fs::PermissionsExt;
        it.metadata()
            .is_ok_and(|it| it.is_file() && it.permissions().mode() & 0o111 != 0)
    })
}

/// Some tests abort on purpose, and QEMU would leave a core file of that.
pub fn leave_no_cores() -> Result<()> {
    let none = Rlimit {
        current: Some(0),
        maximum: Some(0),
    };
    setrlimit(Resource::Core, none).context("can't turn off core files")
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
            if let Some(group) = Pid::from_raw(*group) {
                // One that already ended is no error.
                let _ = kill_process_group(group, *signal);
            }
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
    pub fn command(&self, program: impl AsRef<OsStr>, more: &BTreeMap<String, String>) -> Command {
        command(&self.environment, program.as_ref(), more)
    }

    /// The command that runs this program with a limit on the CPU time of each of its processes.
    pub fn limited(&self, program: impl AsRef<OsStr>, more: &BTreeMap<String, String>) -> Command {
        let mut command = self.command("sh", more);
        // Only the soft limit, as the hard one sends SIGKILL, which is also what a host without memory does.
        let script = format!("ulimit -S -t {MOST_CPU} && exec \"$@\"");
        command.args(["-c", &script, "sh"]).arg(program);
        command
    }

    /// What a command prints, or an error with what it says.
    pub fn output_of(&self, command: Command) -> Result<String> {
        let shown = format!("{:?} {:?}", command.get_program(), command.get_args());
        let done = self.run(command, true)?;
        ensure!(done.status == 0, "{shown}: {}", done.errors.trim());
        Ok(done.output)
    }
}

/// A command with only these variables.
pub fn command(
    environment: &Environment,
    name: &OsStr,
    more: &BTreeMap<String, String>,
) -> Command {
    // By the PATH that it gets, and not that of this process, which `Command` would take.
    let found = name
        .to_str()
        .filter(|it| !it.contains('/'))
        .and_then(|it| which(environment, it));
    let mut command = Command::new(found.as_deref().map_or(name, Path::as_os_str));
    command.env_clear().envs(environment).envs(more);
    command
}

fn number(status: ExitStatus) -> i32 {
    let signal = || status.signal().unwrap_or(1).saturating_neg();
    status.code().unwrap_or_else(signal)
}

/// What a signal that ended a test says, as Cargo does.
pub fn of_signal(status: i32) -> String {
    let status = ExitStatus::from_raw(status.saturating_neg());
    let mut text = format!(
        "\n{}\n",
        status.to_string().replace(" (", ", ").replace(')', "")
    );
    if status.signal() == Some(Signal::XCPU.as_raw()) {
        text.push_str(&format!(
            "It used {MOST_CPU} seconds of CPU, so one of its loops may never end\n"
        ));
    }
    text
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
