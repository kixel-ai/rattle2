//! A library has one dispatcher and one linear work type, with an arm per exported call.
//! Only owned values go into the box. Neither the dispatcher nor a worker needs the caller's stack.

use super::functions::refusal;
use super::*;
use crate::ir::AsyncFunction;

impl Writer<'_> {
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
        let mut params = Vec::new();
        let mut fields = vec![
            "ffi_runtime::task::Completion".into(),
            format!("&'static {callback}"),
            format!("Option<&'static {callback}_data>"),
        ];
        let mut checks = String::new();
        let mut ready = String::new();
        let mut args = Vec::new();
        let mut passes: Vec<Pass> = Vec::new();
        for (n, (param, (word, ty))) in f.params.iter().zip(&sig.params).enumerate() {
            fields.push(self.own(&param.ty)?);
            params.push(format!("{}: {}", raw(word), self.parameter(ty)?));
            let pass = self.argument(
                f,
                Arg::Param(n),
                &param.ty,
                &refusal(&passes),
                &mut checks,
                &mut Vec::new(),
            )?;
            if let Some(line) = &pass.ready {
                let _ = writeln!(ready, "    {line}");
            }
            args.push(format!("a{n}"));
            passes.push(pass);
        }
        let _ = writeln!(self.work, "    Call{index}({}),", fields.join(", "));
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
        let packed = (passes.iter())
            .map(|it| format!(", {}", it.value))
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
