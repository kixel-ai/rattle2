//! Quiet-progress diagnostics for long-running plans.
//!
//! This reports state only. It never cancels a step or changes a verdict.
use std::{
    collections::BTreeMap,
    sync::{Arc, Condvar, Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};

const QUIET: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub(crate) struct Stall {
    inner: Arc<Inner>,
}

#[must_use = "the stall guard closes the reporter when the scope unwinds"]
pub(crate) struct StallGuard {
    stall: Stall,
}

struct Inner {
    state: Mutex<State>,
    wake: Condvar,
}

struct State {
    steps: BTreeMap<String, (String, Instant)>,
    generation: u64,
    closed: bool,
    quiet_since: Instant,
}

impl Stall {
    pub(crate) fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                state: Mutex::new(State {
                    steps: BTreeMap::new(),
                    generation: 0,
                    closed: false,
                    quiet_since: Instant::now(),
                }),
                wake: Condvar::new(),
            }),
        }
    }

    pub(crate) fn start(&self, id: impl Into<String>, name: String) {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let was_empty = state.steps.is_empty();
        state.steps.insert(id.into(), (name, Instant::now()));
        if was_empty {
            state.quiet_since = Instant::now();
        }
        state.generation = state.generation.wrapping_add(1);
        self.inner.wake.notify_all();
    }

    pub(crate) fn end(&self, id: impl AsRef<str>) {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        state.steps.remove(id.as_ref());
        state.quiet_since = Instant::now();
        state.generation = state.generation.wrapping_add(1);
        self.inner.wake.notify_all();
    }

    pub(crate) fn close(&self) {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        state.closed = true;
        self.inner.wake.notify_all();
    }

    pub(crate) fn spawn<'scope, 'env>(
        &self,
        scope: &'scope thread::Scope<'scope, 'env>,
        label: &'static str,
        root_pid: u32,
        runner_pid: Option<u32>,
    ) -> StallGuard {
        let this = self.clone();
        scope.spawn(move || {
            let mut state = this
                .inner
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            loop {
                if state.closed {
                    return;
                }
                let generation = state.generation;
                let (next, timeout) = this
                    .inner
                    .wake
                    .wait_timeout(state, QUIET)
                    .unwrap_or_else(|it| it.into_inner());
                state = next;
                if timeout.timed_out() && state.generation == generation {
                    let elapsed = state.quiet_since.elapsed().as_secs_f64();
                    let steps = state
                        .steps
                        .iter()
                        .map(|(id, (name, started))| {
                            format!("{id}:{name} {:.1}s", started.elapsed().as_secs_f64())
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    drop(state);
                    eprintln!(
                        "stall {label}: no progress for {elapsed:.1}s; in-flight [{steps}]; {}",
                        wait_states(root_pid, runner_pid)
                    );
                    state = this
                        .inner
                        .state
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                }
            }
        });
        StallGuard {
            stall: self.clone(),
        }
    }
}

impl Drop for StallGuard {
    fn drop(&mut self) {
        self.stall.close();
    }
}

#[cfg(target_os = "linux")]
fn wait_states(root: u32, runner: Option<u32>) -> String {
    let mut pids = vec![root as i32];
    let mut at = 0;
    while at < pids.len() {
        let Some(&pid) = pids.get(at) else {
            break;
        };
        at = at.saturating_add(1);
        let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
            continue;
        };
        for task in tasks.flatten() {
            let Ok(children) = std::fs::read_to_string(task.path().join("children")) else {
                continue;
            };
            for child in children
                .split_ascii_whitespace()
                .filter_map(|it| it.parse().ok())
            {
                if !pids.contains(&child) {
                    pids.push(child);
                }
            }
        }
    }
    let mut found = Vec::new();
    for pid in pids {
        let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
            continue;
        };
        let mut waits = BTreeMap::<String, usize>::new();
        for task in tasks.flatten() {
            let wait = std::fs::read_to_string(task.path().join("wchan"))
                .unwrap_or_else(|_| String::from("?"))
                .trim()
                .to_owned();
            let count = waits.entry(wait).or_default();
            *count = count.saturating_add(1);
        }
        if !waits.is_empty() {
            let waits = waits
                .into_iter()
                .map(|(wait, count)| format!("{wait}x{count}"))
                .collect::<Vec<_>>()
                .join(",");
            found.push(format!("pid {pid} [{waits}]"));
        }
    }
    let label = runner.map_or_else(
        || format!("snek pid {root}"),
        |runner| format!("snek pid {root}; runner pid {runner}"),
    );
    if found.is_empty() {
        format!("{label}; wait-state unavailable")
    } else {
        format!("{label}; {}", found.join("; "))
    }
}

#[cfg(not(target_os = "linux"))]
fn wait_states(root: u32, runner: Option<u32>) -> String {
    let label = runner.map_or_else(
        || format!("snek pid {root}"),
        |runner| format!("snek pid {root}; runner pid {runner}"),
    );
    format!("{label}; wait-state unavailable on this host")
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn starts_and_ends_are_reported_without_a_stale_step() {
        let stall = Stall::new();
        stall.start("7", "answers".into());
        {
            let state = stall.inner.state.lock().unwrap();
            assert_eq!(state.steps["7"].0, "answers");
        }
        stall.end("7");
        assert!(stall.inner.state.lock().unwrap().steps.is_empty());
        stall.close();
    }

    #[test]
    fn linux_wait_states_include_a_process_or_explain_why() {
        assert!(wait_states(std::process::id(), None).contains("snek pid"));
    }
}
