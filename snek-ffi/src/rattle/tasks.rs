//! A library has one dispatcher and one linear work type, with an arm per exported call.
//! Only owned values go into the box. Neither the dispatcher nor a worker needs the caller's stack.
//!
//! JNI has no dispatcher: each call gives its work to the caller, who runs it once on a thread of its own and gets the answer there.

use super::functions::refusal;
use super::*;
use crate::abi::AsyncSig;
use crate::ir::AsyncFunction;

/// The arguments of a call on their way into its work.
struct Packed {
    /// The type of each there.
    fields: Vec<String>,
    params: Vec<String>,
    /// Reserves each, or gives back those before it.
    checks: String,
    /// Takes them, once nothing can be refused any more.
    ready: String,
    values: Vec<String>,
}

impl Writer<'_> {
    fn packed(&self, adapter: &AsyncFunction, sig: &AsyncSig) -> Result<Packed> {
        let f = &adapter.function;
        let mut packed = Packed {
            fields: Vec::new(),
            params: Vec::new(),
            checks: String::new(),
            ready: String::new(),
            values: Vec::new(),
        };
        let mut passes: Vec<Pass> = Vec::new();
        for (n, (param, (word, ty))) in f.params.iter().zip(&sig.params).enumerate() {
            packed.fields.push(self.own(&param.ty)?);
            packed
                .params
                .push(format!("{}: {}", raw(word), self.parameter(ty)?));
            let pass = self.argument(
                f,
                Arg::Param(n),
                &param.ty,
                &refusal(&passes),
                &mut packed.checks,
                &mut Vec::new(),
            )?;
            if let Some(line) = &pass.ready {
                let _ = writeln!(packed.ready, "    {line}");
            }
            packed.values.push(pass.value.clone());
            passes.push(pass);
        }
        Ok(packed)
    }

    /// Each call as two functions. The first takes what the call owns, and gives the task and the work. The second ends the work and
    /// writes what became of it, on whichever thread the JVM runs it. So nothing native keeps a reference to an object of the JVM's.
    pub(super) fn jni_tasks(&mut self) -> Result<()> {
        let task = self.abi.rt("task");
        let _ = write!(
            self.types,
            "pub struct {task} {{\n    pub(crate) task: std::boxed::Box<ffi_runtime::task::Task>,\n}}\n\n"
        );
        self.pointers.insert(task.clone());
        let (cancel, free) = (self.abi.rt("task_cancel"), self.abi.rt("task_free"));
        self.line(
            "tasks",
            format!(
                r#"use ffi_runtime::task;
use std::boxed::Box;

pub unsafe fn {cancel}(c_task: Option<&{task}>)
    requires {{ ⊤ }}
    panics_only_if {{ c_task ≡ None }}
{{
    let Some(c_task) = c_task else {{ missing() }};
    c_task.task.cancel();
}}

pub unsafe fn {free}(c_task: Option<{task}>)
    requires {{ ⊤ }}
{{
    let Some(c_task) = c_task else {{ return }};
    let {task} {{ task }} = c_task;
    std::mem::drop(task);
}}
"#
            ),
        );
        for name in [cancel, free] {
            self.exports.insert(format!("tasks::{name}"), name);
        }
        for adapter in &self.abi.api.async_functions {
            self.jni_task(adapter, &task)?;
        }
        Ok(())
    }

    fn jni_task(&mut self, adapter: &AsyncFunction, task: &str) -> Result<()> {
        let f = &adapter.function;
        let sig = self.abi.async_sig(adapter);
        let name = &sig.name;
        let (call, work, run) = (join(name, "call"), join(name, "work"), join(name, "run"));
        let mut packed = self.packed(adapter, &sig)?;
        let public = |it: &String| format!("pub(crate) {it}");
        let fields = std::iter::once(&"ffi_runtime::task::Completion".to_string())
            .chain(&packed.fields)
            .map(public)
            .collect::<Vec<_>>()
            .join(", ");
        let _ = write!(
            self.types,
            "pub struct {call}({fields});\n\npub struct {work} {{\n    pub(crate) work: std::boxed::Box<{call}>,\n}}\n\n"
        );
        self.pointers.insert(work.clone());
        packed
            .params
            .push(format!("c_work: Option<&mut Slot<{work}>>"));
        packed
            .params
            .push(format!("c_task: Option<&mut Slot<{task}>>"));
        let list = |all: &[String]| all.iter().map(|it| format!(", {it}")).collect::<String>();
        self.line(
            "tasks",
            format!(
                r#"pub unsafe fn {name}({}) -> i32
    requires {{ ((it : _) → c_work ≡ Some it → it.old ≡ None) × ((it : _) → c_task ≡ Some it → it.old ≡ None) }}
    panics_only_if {{ ⊤ }}
{{
    let Some(c_work) = c_work else {{ return call::NULL_OUT }};
    let Some(c_task) = c_task else {{ return call::NULL_OUT }};
{}{}    // Only a shutdown ends admission, and the JVM has none.
    let Some((handle, dispatch, completion)) = task::start() else {{ missing() }};
    c_work.put({work} {{ work: Box::new({call}(completion{})) }});
    c_task.put({task} {{ task: Box::new(handle) }});
    dispatch.returned();
    0
}}
"#,
                packed.params.join(", "),
                packed.checks,
                packed.ready,
                list(&packed.values),
            ),
        );
        self.exports.insert(format!("tasks::{name}"), name.clone());

        let args: Vec<String> = (0..f.params.len()).map(|n| format!("a{n}")).collect();
        let value = self.value(f, None, &args)?;
        let empty = |ty: &Type| if *ty == Type::Unit { "false" } else { "None" };
        let present = |ty: &Type| {
            if *ty == Type::Unit {
                "true"
            } else {
                "Some(it)"
            }
        };
        let err = f.err.as_ref().unwrap_or(&Type::Unit);
        let arms = match &f.err {
            Some(_) => format!(
                "Some(Ok(it)) => (false, {}, {}),\n            Some(Err(it)) => (false, {}, {}),",
                empty(err),
                present(&f.ok),
                present(err),
                empty(&f.ok)
            ),
            None => format!("Some(it) => (false, false, {}),", present(&f.ok)),
        };
        let (mut outs, mut puts) = (Vec::new(), String::new());
        for ((word, ty), of) in sig.callback.iter().zip(&adapter.callback.params).skip(1) {
            outs.push(format!(
                "c_{word}: {}",
                self.parameter(&Ty::Out(Box::new(ty.clone())))?
            ));
            let given = match of.some() {
                Type::Object(i) => format!(
                    "match {word} {{ None => None, Some(it) => Some({}) }}",
                    self.handle(*i, "it")
                ),
                _ => self.lower(of, word),
            };
            let _ = writeln!(puts, "    c_{word}.put({given});");
        }
        self.line(
            "tasks",
            format!(
                r#"pub unsafe fn {run}(c_run: Option<{work}>, {}) -> bool
    requires {{ (c_error.old ≡ None) × (c_value.old ≡ None) }}
    panics_only_if {{ c_run ≡ None }}
{{
    let Some(c_run) = c_run else {{ missing() }};
    let {work} {{ work }} = c_run;
    let {call}(completion{}) = *work;
    let value = if completion.cancelled() {{ None }} else {{ Some({value}) }};
    let mut given = (true, {}, {});
    let answer = &mut given;
    completion.finish(value, move |cancelled, value| {{
        *answer = match value {{
            None => (cancelled, {}, {}),
            {arms}
        }};
    }});
    let (cancelled, error, value) = given;
{puts}    cancelled
}}
"#,
                outs.join(", "),
                list(&args),
                empty(err),
                empty(&f.ok),
                empty(err),
                empty(&f.ok),
            ),
        );
        self.exports.insert(format!("tasks::{run}"), run);
        Ok(())
    }

    pub(super) fn tasks(&mut self) -> Result<()> {
        let lib = &self.abi.prefix;
        let dispatcher = self.abi.rt("dispatcher");
        let args =
            format!("&{dispatcher}, data: Option<&{dispatcher}_data>, work: std::boxed::Box<Work>");
        self.callbacks.insert(
            dispatcher.clone(),
            Callback {
                signature: format!("(function: {args})"),
                // The model runs every work item inline. C can instead move it to a queue.
                model: format!(
                    "(_function: {args}) {{\n    let _ = data;\n    crate::tasks::run(*work);\n}}\n"
                ),
            },
        );
        let mut functions = self.abi.api.async_functions.iter();
        if functions.any(|it| self.abi.async_sig(it).has_status) {
            // Room for a `Box<Task>` wouldn't say that C has an address there. This does, as a handle's own type.
            let task = self.abi.rt("task");
            let _ = write!(
                self.types,
                "pub struct {task} {{\n    pub(crate) task: std::boxed::Box<ffi_runtime::task::Task>,\n}}\n\n"
            );
            self.pointers.insert(task);
        }
        self.work = "pub enum Work {\n".into();
        let mut arms = String::new();
        for (index, adapter) in self.abi.api.async_functions.iter().enumerate() {
            self.task(index, adapter, &mut arms)?;
        }
        self.work += "}\n\n";
        self.line("tasks", format!(r#"use core::sync::SetOnce;
use ffi_runtime::task::{{self, Task}};
use std::boxed::Box;

#[derive(Drop)]
struct Dispatcher {{
    function: &'static {dispatcher},
    data: Option<&'static {dispatcher}_data>,
}}

static DISPATCH: SetOnce<Dispatcher> = SetOnce::new();

pub unsafe fn {lib}_set_dispatcher(function: Option<&'static {dispatcher}>, data: Option<&'static {dispatcher}_data>)
    requires {{ ⊤ }}
    panics_only_if {{ ⊤ }}
{{
    task::mark_started();
    let Some(function) = function else {{ missing() }};
    if DISPATCH.set(Dispatcher {{ function, data }}).is_err() {{ missing() }}
}}

pub unsafe fn {lib}_work_run(work: Option<Box<Work>>)
    requires {{ ⊤ }}
    panics_only_if {{ work ≡ None }}
{{
    let Some(work) = work else {{ missing() }};
    run(*work);
}}

pub(crate) fn run(work: Work) {{
    match work {{
{arms}    }}
}}

pub unsafe fn {lib}_task_cancel(task: Option<&Task>)
    requires {{ ⊤ }}
    panics_only_if {{ task ≡ None }}
{{
    let Some(task) = task else {{ missing() }};
    task.cancel();
}}

pub unsafe fn {lib}_task_free(task: Option<Box<Task>>)
    requires {{ ⊤ }}
{{
    std::mem::drop(task);
}}

pub unsafe fn {lib}_shutdown()
    requires {{ ⊤ }}
{{
    task::shutdown();
}}

pub unsafe fn {lib}_started() -> bool
    requires {{ ⊤ }}
{{
    task::started()
}}
"#));
        for suffix in [
            "set_dispatcher",
            "work_run",
            "task_cancel",
            "task_free",
            "shutdown",
            "started",
        ] {
            let name = self.abi.rt(suffix);
            self.exports.insert(format!("tasks::{name}"), name);
        }
        Ok(())
    }

    fn task(&mut self, index: usize, adapter: &AsyncFunction, arms: &mut String) -> Result<()> {
        let f = &adapter.function;
        let sig = self.abi.async_sig(adapter);
        let name = &sig.name;
        let callback = join(name, "callback");
        let deliver = self.closure(&callback, &adapter.callback)?;
        let Packed {
            fields,
            mut params,
            checks,
            ready,
            values,
        } = self.packed(adapter, &sig)?;
        let args: Vec<String> = (0..values.len()).map(|n| format!("a{n}")).collect();
        let _ = writeln!(
            self.work,
            "    Call{index}(ffi_runtime::task::Completion, &'static {callback}, Option<&'static {callback}_data>{}),",
            fields
                .iter()
                .map(|it| format!(", {it}"))
                .collect::<String>()
        );
        params.push(format!("function: Option<&'static {callback}>"));
        params.push(format!("data: Option<&'static {callback}_data>"));
        // As any checked call, it then returns a status, and what it gives goes through `out`.
        let own = self.abi.rt("task");
        let (requires, ret, room) = match sig.has_status {
            false => ("⊤", "Box<Task>", ""),
            true => {
                params.push(format!("c_out: Option<&mut Slot<{own}>>"));
                (
                    "(it : _) → c_out ≡ Some it → it.old ≡ None",
                    "i32",
                    "    let Some(c_out) = c_out else { return call::NULL_OUT };\n",
                )
            }
        };
        let give = |task: &str| match sig.has_status {
            false => format!("return Box::new({task});"),
            true => format!("c_out.put({own} {{ task: Box::new({task}) }}); return 0;"),
        };
        let empty = |ty: &Type| if *ty == Type::Unit { "false" } else { "None" };
        let err = f.err.as_ref().unwrap_or(&Type::Unit);
        let dispatcher = self.abi.rt("dispatcher");
        let packed = values
            .iter()
            .map(|it| format!(", {it}"))
            .collect::<String>();
        self.line(
            "tasks",
            format!(
                r#"pub unsafe fn {name}({}) -> {ret}
    requires {{ {requires} }}
    panics_only_if {{ ⊤ }}
{{
{room}    let Some(function) = function else {{ missing() }};
    let Some(dispatcher) = DISPATCH.get() else {{ missing() }};
{checks}{ready}    let Some((handle, dispatch, completion)) = task::start() else {{
        let send = {deliver};
        send(true, {}, {});
        {}
    }};
    let work = Work::Call{index}(completion, function, data{packed});
    {dispatcher}_call(dispatcher.function, dispatcher.data, Box::new(work));
    dispatch.returned();
    {}
}}
"#,
                params.join(", "),
                empty(err),
                empty(&f.ok),
                give("Task::cancelled()"),
                give("handle")
            ),
        );
        self.exports.insert(format!("tasks::{name}"), name.clone());

        let call = self.value(f, None, &args)?;
        let present = |ty: &Type| {
            if *ty == Type::Unit {
                "true"
            } else {
                "Some(it)"
            }
        };
        let yes = format!("send(false, {}, {})", empty(err), present(&f.ok));
        let no = format!("send(false, {}, {})", present(err), empty(&f.ok));
        let absent = format!("send(cancelled, {}, {})", empty(err), empty(&f.ok));
        let result = match &f.err {
            Some(_) => {
                format!("Some(Ok(it)) => {yes},\n                    Some(Err(it)) => {no},")
            }
            None => format!("Some(it) => {yes},"),
        };
        let pattern = args.iter().map(|a| format!(", {a}")).collect::<String>();
        let _ = writeln!(
            arms,
            r#"        Work::Call{index}(completion, function, data{pattern}) => {{
            let value = if completion.cancelled() {{ None }} else {{ Some({call}) }};
            completion.finish(value, move |cancelled, value| {{
                let send = {deliver};
                match value {{
                    None => {absent},
                    {result}
                }}
            }});
        }}"#
        );
        Ok(())
    }
}
