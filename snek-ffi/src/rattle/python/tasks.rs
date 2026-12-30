//! The asynchronous calls of an extension. One is an instance that has what the call takes, until a thread of the event loop's
//! executor runs it. The runtime owes it nothing before that, so one that nobody runs can't keep the end of the process waiting.
//!
//! A library with such calls also knows in which process its runtime started. In a fork of that, no thread is left that would give a
//! lock back. So each call raises there, and what ends an instance does nothing.

use super::*;
use crate::ir::AsyncFunction;

/// Python's name for the type of an instance that only the package has: one asynchronous call.
pub const JOB: &str = "Job_";

/// What runs first in each function that Python calls, if the library has asynchronous ones.
pub const CHECK: &str = "    crate::tasks::check(python)?;\n";

/// The parts of the calls so far.
#[derive(Default)]
pub struct Tasks {
    /// What each takes, as the variants of a type.
    work: String,
    /// What each gives.
    outcomes: String,
    /// How each is made.
    calls: String,
    /// What makes an object of what each gave.
    gives: String,
}

impl Tasks {
    /// The types in the crate below, whose instances have them.
    pub fn types(&self) -> String {
        format!(
            r#"/// What an asynchronous call takes.
#[derive(Drop)]
pub enum Work {{
{}}}

/// How far one is.
#[derive(Drop)]
pub enum Stage {{
    Ready(Work),
    Running(ffi_runtime::task::Task),
    Done,
}}

/// One asynchronous call.
#[derive(Drop)]
pub struct Job {{
    pub stage: std::sync::Mutex<Stage>,
}}

"#,
            self.work
        )
    }

    /// The module with what every such library has.
    pub fn module(&self, raw: &str) -> String {
        format!(
            r#"use ffi_runtime::task;
use std::sync::Mutex;
use std::sync::atomic::{{AtomicU32, Ordering}};
use {raw}::{{Job, Stage, Value, Work, process, value}};

/// The process that the runtime started in, or 0 before that.
static STARTED_IN: AtomicU32 = AtomicU32::new(0);

/// Whether this process is a fork of the one that the runtime started in. It takes no lock, as nobody might give it back.
pub fn forked() -> bool {{
    let started = STARTED_IN.load(Ordering::Acquire);
    started != 0 && started != process()
}}

/// Raises in a fork.
#[inline]
pub fn check(python: Python<'_>) -> Result<(), Raised> {{
    if forked() {{ Err(refuse(python)) }} else {{ Ok(()) }}
}}

#[cold]
fn refuse(python: Python<'_>) -> Raised {{
    raise_known(python, Known::RuntimeError, "this process was forked after the library's runtime started, and can't use it: fork first, or spawn")
}}

/// The process comes first, so that a fork between the two still knows that it is one.
fn started(work: Work) -> Value {{
    STARTED_IN.store(process(), Ordering::Release);
    task::mark_started();
    Value::{JOB}(Job {{ stage: Mutex::new(Stage::Ready(work)) }})
}}

pub fn give(python: Python<'_>, work: Work) -> Result<Owned, Raised> {{
    made(python, &classes::{JOB}, started(work))
}}

/// What a call gives.
#[derive(Drop)]
enum Outcome {{
{}}}

fn called(work: Work) -> Outcome {{
    match work {{
{}    }}
}}

/// Runs a call that nothing ran or cancelled before. The runtime waits for that from its start here until it returns.
fn performed(job: &Job) -> Option<Outcome> {{
    let mut stage = job.stage.lock();
    let work = match std::mem::replace(&mut *stage, Stage::Done) {{
        Stage::Ready(work) => work,
        other => {{
            *stage = other;
            stage.unlock();
            return None;
        }}
    }};
    let Some((task, dispatch, completion)) = task::start() else {{
        stage.unlock();
        std::mem::drop(work);
        return None;
    }};
    *stage = Stage::Running(task);
    stage.unlock();
    let value = if completion.cancelled() {{
        std::mem::drop(work);
        None
    }} else {{
        Some(called(work))
    }};
    let mut given = None;
    let to = &mut given;
    completion.finish(value, move |_, value| *to = value);
    dispatch.returned();
    given
}}

/// What a cancelled call takes, or what it gives later, drops where no lock is held.
fn stopped(job: &Job) {{
    let mut stage = job.stage.lock();
    let before = std::mem::replace(&mut *stage, Stage::Done);
    stage.unlock();
    if let Stage::Running(task) = &before {{
        task.cancel();
    }}
    std::mem::drop(before);
}}

pub fn run(python: Python<'_>, this: &Object) -> Result<Owned, Raised> {{
    check(python)?;
    let Some(Value::{JOB}(job)) = value(this) else {{ return Err(unexpected(python, "self", "a call", this)) }};
    match cpython::detached(python, move || performed(job)) {{
        None => Err(raise_known(python, Known::RuntimeError, "the call was cancelled, or the library has shut down")),
{}    }}
}}

pub fn cancel(python: Python<'_>, this: &Object) -> Result<Owned, Raised> {{
    if !forked() {{
        let Some(Value::{JOB}(job)) = value(this) else {{ return Err(unexpected(python, "self", "a call", this)) }};
        cpython::detached(python, move || stopped(job));
    }}
    give_unit(python, ())
}}

/// Ends the runtime once each call that runs has returned, for which their threads may need the GIL.
pub fn shutdown(python: Python<'_>, _this: &Object) -> Result<Owned, Raised> {{
    if task::started() && !forked() {{
        cpython::detached(python, || task::shutdown());
    }}
    give_unit(python, ())
}}
"#,
            self.outcomes, self.calls, self.gives
        )
    }
}

impl Glue<'_> {
    /// The function that begins an asynchronous call, by the place `n` that this has among those. It gives the path of it.
    pub fn task(
        &mut self,
        n: usize,
        adapter: &AsyncFunction,
        called: &str,
        error: Option<String>,
    ) -> Result<String> {
        let function = &adapter.function;
        let mut lines = CHECK.to_string();
        let (_, passes) = self.uses(function, None, called, &mut lines)?;
        for it in passes.iter().filter_map(|it| it.ready.as_ref()) {
            let _ = writeln!(lines, "    {it}");
        }
        let types: Result<Vec<String>> = (function.params.iter())
            .map(|it| self.writer.own(&it.ty))
            .collect();
        let of = |all: &[String]| match all {
            [] => String::new(),
            all => format!("({})", all.join(", ")),
        };
        let _ = writeln!(self.tasks.work, "    Call{n}{},", of(&types?));
        let ok = self.writer.own(&function.ok)?;
        let gives = match &function.err {
            Some(err) => format!("Result<{ok}, {}>", self.writer.own(err)?),
            None => ok,
        };
        let _ = writeln!(self.tasks.outcomes, "    Call{n}({gives}),");
        let names: Vec<String> = (0..passes.len()).map(|n| format!("a{n}")).collect();
        let call = self.writer.value(function, None, &names)?;
        let _ = writeln!(
            self.tasks.calls,
            "        Work::Call{n}{} => Outcome::Call{n}({call}),",
            of(&names)
        );
        let give = self.gives(function, error)?;
        let give: String = give.lines().map(|it| format!("        {it}\n")).collect();
        let _ = writeln!(
            self.tasks.gives,
            "        Some(Outcome::Call{n}(given)) => {{\n{give}        }}"
        );
        let values: Vec<String> = passes.into_iter().map(|it| it.value).collect();
        let _ = writeln!(
            lines,
            "    crate::tasks::give(python, {}::Work::Call{n}{})",
            raw_of(&self.writer.abi.prefix),
            of(&values)
        );
        let params = match function.params.is_empty() {
            true => "python: Python<'_>, _this: &Object".to_string(),
            false => FAST.replace("this: ", "_this: "),
        };
        let own = format!("t{n}_{}", snake(function.name()));
        let text = format!("pub fn {own}({params}) -> Result<Owned, Raised> {{\n{lines}}}\n");
        Ok(self.add("functions", &own, &text))
    }

    /// Adds what all of them share. It gives the paths of what runs one, what cancels it, and what shuts the runtime down.
    pub fn shared_tasks(&mut self) -> [String; 3] {
        let _ = writeln!(self.values, "    {JOB}(Job),");
        let _ = writeln!(
            self.drops,
            "        Value::{JOB}(it) => cpython::detached(python, move || std::mem::drop(it)),"
        );
        self.cell(JOB);
        let _ = writeln!(self.makes, "    class(python, &classes::{JOB}, 1, None)?;");
        let text = self.tasks.module(&raw_of(&self.writer.abi.prefix));
        self.writer.line("tasks", text);
        ["run", "cancel", "shutdown"].map(|it| {
            self.exports.push(format!("tasks::{it}"));
            format!("{}::tasks::{it}", crate_of(&self.writer.abi.prefix))
        })
    }
}
