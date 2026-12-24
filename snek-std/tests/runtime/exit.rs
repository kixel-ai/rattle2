//! The runtime's thread-local teardown as the process exits: on Windows, `ExitProcess` ends
//! every other thread, wherever it was, before the exiting thread's thread locals drop, so a
//! lock one of them held stays held, and a teardown taking it would hang the exit. Each case
//! runs in a process of this test's binary, which jams a lock as such a thread would and
//! exits, and must end. A thread exiting alone still gives back its nodes.

#[path = "../../src/lib.rs"]
#[allow(
    clippy::all,
    unused_imports,
    reason = "the runtime is linted as a crate of its own, and no test uses all of it"
)]
pub mod rt;

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use rt::Object;

/// The variable naming the case a process of this binary runs, as [`child`] reads it.
const CASE: &str = "SNEK_EXIT_CASE";

/// What a case jams before the process exits.
#[derive(Clone, Copy, Debug)]
enum Case {
    /// The lender nodes' shared pool, which this thread's kept nodes go back to.
    Nodes,
    /// No lock: a thread exits alone, then the process exits.
    Join,
}

impl Case {
    const ALL: [Case; 2] = [Case::Nodes, Case::Join];

    fn name(self) -> &'static str {
        match self {
            Case::Nodes => "nodes",
            Case::Join => "join",
        }
    }
}

/// Each case's process ends, and passes, within a bound no healthy exit nears.
#[test]
fn exits() {
    if let Ok(case) = std::env::var(CASE) {
        child(
            Case::ALL
                .into_iter()
                .find(|c| c.name() == case)
                .expect("a known case"),
        );
    }
    let name = format!(
        "{}::exits",
        module_path!().split_once("::").expect("in a module").1
    );
    for case in Case::ALL {
        // Only Windows ends the other threads as one exits.
        if !cfg!(windows) && !matches!(case, Case::Join) {
            continue;
        }
        let mut process = Command::new(std::env::current_exe().unwrap())
            .args([name.as_str(), "--exact", "--nocapture", "--test-threads=1"])
            .env(CASE, case.name())
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        let bound = Instant::now() + Duration::from_secs(60);
        let status = loop {
            if let Some(status) = process.try_wait().unwrap() {
                break status;
            }
            if Instant::now() > bound {
                let _ = process.kill();
                let _ = process.wait();
                panic!("{case:?}: the process hung as it exited");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(
            status.success(),
            "{case:?}: the process ended with {status}"
        );
    }
}

/// Make and free a value, as a binding does, so that this thread keeps nodes.
fn value() {
    let handle = Object::<u64>::new(0);
    // SAFETY: a live handle, freed once.
    unsafe { Object::<u64>::free(handle) };
}

/// Run `case` in this process, which is its own, and exit.
fn child(case: Case) -> ! {
    value();
    if let Case::Join = case {
        join();
    }
    // Another thread making and freeing values, as a binding's would while the process exits.
    std::thread::spawn(|| {
        loop {
            value();
        }
    });
    match case {
        Case::Nodes => rt::jam_nodes(),
        Case::Join => {}
    }
    std::process::exit(0)
}

/// A thread exiting alone gives back the nodes it kept.
fn join() {
    let pooled = rt::pooled();
    std::thread::spawn(value).join().unwrap();
    assert!(
        rt::pooled() > pooled,
        "its thread gave back its nodes as it exited"
    );
}
