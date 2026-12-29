//! Runs a script in Node, Bun and headless Chromium.

use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};

/// V8, JavaScriptCore, and V8 with a page around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Engine {
    Node,
    Bun,
    Chromium,
}

impl Engine {
    pub const ALL: [Engine; 3] = [Engine::Node, Engine::Bun, Engine::Chromium];

    /// What the `main` of a script gives for these. No more than half as many run at once as the host has CPUs, as one may take
    /// half a gigabyte.
    #[track_caller]
    pub fn main(self, script: &Path, arguments: &[String]) -> Value {
        let _room = Room::take();
        let command = match self {
            Engine::Node => ["node", "--disable-warning=ExperimentalWarning"],
            Engine::Bun => ["bun", "run"],
            Engine::Chromium => return Browser::shared().main(script, arguments),
        };
        let runner = super::here().join("tests/run/run.mjs");
        let mut it = Command::new(command[0]);
        it.arg(command[1]).arg(runner).arg(script).args(arguments);
        serde_json::from_str(&succeeds(&mut it)).expect("JSON")
    }
}

/// Runs all of these at once, and gives what each gave, in order. It panics as the first of them that does.
#[track_caller]
pub fn at_once<T: Send>(all: Vec<impl FnOnce() -> T + Send>) -> Vec<T> {
    std::thread::scope(|scope| {
        let all: Vec<_> = all.into_iter().map(|it| scope.spawn(it)).collect();
        all.into_iter()
            .map(|it| {
                it.join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}

#[track_caller]
pub fn succeeds(command: &mut Command) -> String {
    let output = command.output().expect("it starts");
    let [printed, errors] =
        [output.stdout, output.stderr].map(|it| String::from_utf8_lossy(&it).into_owned());
    assert!(output.status.success(), "{command:?}: {printed}{errors}");
    printed
}

/// Goes on after a test that panicked, which leaves all of this as it was.
fn locked<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One of the scripts that run.
struct Room;

static RUNNING: Mutex<usize> = Mutex::new(0);
static ENDED: Condvar = Condvar::new();

impl Room {
    fn take() -> Room {
        static MOST: OnceLock<usize> = OnceLock::new();
        let most = *MOST.get_or_init(|| {
            let default =
                std::thread::available_parallelism().map_or(1, |it| it.get().div_ceil(2).min(16));
            let value = |name: &str| {
                std::env::var(name)
                    .ok()
                    .and_then(|it| it.parse::<usize>().ok())
                    .filter(|it| *it > 0)
            };
            value("SNEK_JOBS")
                .unwrap_or_else(|| {
                    ["QUEST_WORKERS", "CARGO_BUILD_JOBS"]
                        .into_iter()
                        .filter_map(value)
                        .fold(default, usize::min)
                })
                .max(1)
        });
        let running = ENDED.wait_while(locked(&RUNNING), |it| *it >= most);
        *running.unwrap_or_else(PoisonError::into_inner) += 1;
        Room
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        *locked(&RUNNING) -= 1;
        ENDED.notify_one();
    }
}

/// Has this run as the process ends. The tests share some things, and none knows that it is the last one to use them.
pub fn at_exit(run: extern "C" fn()) {
    unsafe extern "C" {
        fn atexit(run: extern "C" fn()) -> i32;
    }
    // SAFETY: this is C's own `atexit`, which Rust's standard library links, and a function lives as long as the process.
    let failed = unsafe { atexit(run) };
    assert_eq!(failed, 0, "no room for what runs at the exit");
}

type Waiting = Arc<Mutex<Option<HashMap<u64, Sender<Value>>>>>;

/// One `browser.mjs`, whose Chromium runs what all tests of this process ask of it. It ends once nothing can ask any more, so also
/// if this process is killed.
struct Browser {
    process: Mutex<Option<(Child, ChildStdin)>>,
    /// Who waits for which answer, until `browser.mjs` ends.
    waiting: Waiting,
}

static BROWSER: OnceLock<Browser> = OnceLock::new();

/// Waits until Chromium has ended and its profile is gone.
extern "C" fn end_browser() {
    let process = BROWSER.get().and_then(|it| locked(&it.process).take());
    if let Some((mut child, input)) = process {
        drop(input);
        let _ = child.wait();
    }
}

impl Browser {
    fn shared() -> &'static Browser {
        BROWSER.get_or_init(|| {
            let mut child = Command::new("node")
                .arg("--disable-warning=ExperimentalWarning")
                .arg(super::here().join("tests/run/browser.mjs"))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .expect("Node");
            let input = child.stdin.take().expect("its input");
            let output = child.stdout.take().expect("its output");
            at_exit(end_browser);
            let waiting = Waiting::new(Mutex::new(Some(HashMap::new())));
            let all = waiting.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(output).lines().map_while(Result::ok) {
                    let mut it: Value = serde_json::from_str(&line).expect("JSON");
                    let id = it["id"].as_u64().expect("a number");
                    let asked = locked(&all).as_mut().and_then(|it| it.remove(&id));
                    // One that panicked doesn't wait any more.
                    let _ = asked.expect("who asked").send(it["said"].take());
                }
                // Whoever still waits then fails, and so does who asks now.
                *locked(&all) = None;
            });
            Browser {
                process: Mutex::new(Some((child, input))),
                waiting,
            }
        })
    }

    #[track_caller]
    fn main(&self, script: &Path, arguments: &[String]) -> Value {
        let (say, said) = channel();
        {
            let mut process = locked(&self.process);
            let (_, input) = process.as_mut().expect("the process goes on");
            let id = {
                let mut waiting = locked(&self.waiting);
                let waiting = waiting.as_mut().expect("browser.mjs has ended");
                static LAST: Mutex<u64> = Mutex::new(0);
                let mut last = locked(&LAST);
                *last += 1;
                waiting.insert(*last, say);
                *last
            };
            let asked = json!({ "id": id, "script": script, "arguments": arguments });
            writeln!(input, "{asked}").expect("browser.mjs has ended");
        }
        let mut said = said.recv().expect("browser.mjs has ended");
        let failed = said["failed"].as_str();
        assert!(
            failed.is_none(),
            "{} {arguments:?} in Chromium: {}",
            script.display(),
            failed.unwrap_or_default()
        );
        said["gave"].take()
    }
}
