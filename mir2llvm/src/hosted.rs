//! A Linux or Apple Silicon macOS program with its own process entry and Rattle threads.

use crate::body::Body;
use crate::code::{POINTER, Scalar, U32, U64};
use crate::emit::{self, Emitter};
use crate::tools::{self, Image, run_within, save};
use crate::{Module, Options, Request, Target, whole};
use rattle_ir::syntax::{Int, Program};
use rattle_ir::types::{Result, Type, Types};
use std::fmt::Write;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Compile this separately as C17 or later with the host's headers, and link it with what [objects] makes and pthreads.
///
/// The thread locals of the main thread are dropped too, by `atexit(mir2llvm_destroy_locals)`, once `main` has returned or something
/// has called `exit`. A program that Rattle's own compiler makes ends without that, and only drops those of its other threads. So one
/// whose drops can be seen, such as by what they print, may do more here.
pub const RUNTIME: &str = include_str!("hosted.c");
/// What [`RUNTIME`] calls of a program.
const ENTRIES: [&str; 3] = ["mir2llvm_main", "mir2llvm_run", "mir2llvm_destroy_locals"];
pub(crate) const DESTROY: &str = "os::thread_local::destroy_all";

fn check(request: &Request, options: &Options) -> Result<Options> {
    match options.target {
        Target::LinuxX64 | Target::LinuxArm64 | Target::MacArm64 => crate::check(request, options),
        target => Err(format!(
            "no hosted runtime for {} ({})",
            target.name(),
            target.triple()
        )),
    }
}

/// Translates a complete program. Include os::thread_local::destroy_all when printing the MIR of a program with TLS drops.
pub fn translate(program: &Program, main: &str, options: &Options) -> Result<Module> {
    let request = Request::default();
    let options = check(&request, options)?;
    emit::emit(Types::new(program), &request, &options, Some(main))
}

/// Translate one program for parallel compilation by [objects].
/// Only the first module defines the C entry points.
pub fn translate_units(
    program: &Program,
    main: &str,
    options: &Options,
    count: NonZeroUsize,
) -> Result<Vec<Module>> {
    translate_units_with_request(program, main, options, count, &Request::default())
}

/// Says that a module is part of a position-independent executable, as `clang -fPIE` does. LLVM then reaches a thread's own data
/// without a call or a load. Such a module can't be part of a library.
pub(crate) const EXECUTABLE: &str = "\
!llvm.module.flags = !{!2, !3}
!2 = !{i32 8, !\"PIC Level\", i32 2}
!3 = !{i32 7, !\"PIE Level\", i32 2}
";

/// Makes the objects of a hosted program's units, for a position-independent executable: all but that of [`RUNTIME`]. A single unit becomes one module with
/// [`crate::RUNTIME`], which LLVM optimizes as a whole. Several, a sanitized one and one at level 0 keep that apart.
pub fn objects(
    units: &[Module],
    folder: &Path,
    level: u32,
    options: &Options,
    jobs: NonZeroUsize,
    limit: Duration,
) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(folder).map_err(|it| format!("{}: {it}", folder.display()))?;
    let mut modules = units.to_vec();
    if units.iter().any(|it| it.needs_wide) {
        modules.push(crate::wide(options)?);
    }
    let source = folder.join("runtime.c");
    let runtime = folder.join("runtime.ll");
    run_within(
        &mut whole::runtime(&source, options, Image::Executable, &runtime)?,
        limit,
    )?;
    whole::settle(&runtime)?;
    if units.len() == 1 && level > 0 && !options.is_sanitized {
        let mut parts = Vec::new();
        for (index, it) in modules.iter().enumerate() {
            parts.push(save(folder.join(format!("unit{index}.ll")), &it.text)?);
        }
        parts.push(runtime);
        let module = whole::link(&parts, ENTRIES.into_iter(), level, folder, limit)?;
        let object = folder.join("program.o");
        run_within(&mut tools::llc(&module, level, &object), limit)?;
        return Ok(vec![object]);
    }
    let mut objects = crate::units::objects(&modules, folder, level, options, jobs, limit)?;
    let object = folder.join("runtime.o");
    run_within(&mut tools::llc(&runtime, level, &object), limit)?;
    objects.push(object);
    Ok(objects)
}

/// The same hosted translation with explicit interface and foreign-function metadata.
pub fn translate_units_with_request(
    program: &Program,
    main: &str,
    options: &Options,
    count: NonZeroUsize,
    request: &Request,
) -> Result<Vec<Module>> {
    let options = check(request, options)?;
    crate::units::emit_program(Types::new(program), request, &options, count, Some(main))
}

// The scalar operands of the pinned library's raw Linux calls. The trailing path sizes belong to Rattle's contracts.
// `poll` takes the same events on each target. The three on a child are Rattle's own, which `calls_with_children` specifies.
const CALLS: &[(&str, &[Scalar])] = &[
    ("clock_gettime", &[U32, POINTER]),
    ("close", &[U32]),
    ("fdatasync", &[U32]),
    ("fstat", &[U32, POINTER]),
    ("fsync", &[U32]),
    ("ftruncate", &[U32, U64]),
    ("getdents64", &[U32, POINTER, U32]),
    ("kill_child", &[U32]),
    ("lseek", &[U32, U64, U32]),
    ("lstat", &[POINTER, POINTER, U64]),
    ("mkdir", &[POINTER, U32, U64]),
    ("nanosleep", &[POINTER, POINTER]),
    ("newfstatat", &[U32, POINTER, POINTER, U32, U64]),
    ("openat", &[U32, POINTER, U32, U32, U64]),
    ("pipe2", &[POINTER, U32]),
    ("poll", &[POINTER, U32, U32]),
    ("pread64", &[U32, POINTER, U64, U64]),
    ("pwrite64", &[U32, POINTER, U64, U64]),
    ("read", &[U32, POINTER, U64]),
    ("readv", &[U32, POINTER, U64]),
    ("renameat2", &[U32, POINTER, U32, POINTER, U32, U64, U64]),
    ("report", &[POINTER, U64]),
    ("sched_getaffinity", &[U32, U32, POINTER]),
    (
        "spawn_child",
        &[POINTER, POINTER, U64, U32, U32, U32, U32, U64],
    ),
    ("statx", &[U32, POINTER, U32, U32, POINTER, U64]),
    ("unlinkat", &[U32, POINTER, U32, U64]),
    ("wait_child", &[U32, U32]),
    ("write", &[U32, POINTER, U64]),
    ("writev", &[U32, POINTER, U64]),
];

const LINUX_ONLY: &[&str] = &["kill_child", "pipe2", "spawn_child", "wait_child"];

impl Body<'_, '_> {
    pub(crate) fn hosted_system_call(
        &mut self,
        name: &str,
        registers: &[&str],
        scalars: &[Scalar],
    ) -> Result<String> {
        if LINUX_ONLY.contains(&name) && self.code.options.target == Target::MacArm64 {
            return Err(format!(
                "no translation for the system call `{name}` on macOS"
            ));
        }
        let Some((_, expected)) = CALLS.iter().find(|(it, _)| *it == name) else {
            return Err(format!("no translation for the system call `{name}`"));
        };
        if scalars != *expected {
            return Err(format!("the system call `{name}` has other operands"));
        }
        let args: Vec<_> = scalars
            .iter()
            .zip(registers)
            .map(|(ty, value)| format!("{} {value}", ty.text()))
            .collect();
        Ok(self.code.value(format_args!(
            "call i64 @mir2llvm_sys_{name}({})",
            args.join(", ")
        )))
    }
}

impl Emitter<'_> {
    /// C calls the wrappers. Only these cross to the internal fastcc convention, including the indirect call on a new stack.
    pub(crate) fn hosted_entry(&self, main: &str) -> Result<String> {
        let program = &self.unit.program;
        let entry = |path: &str, result| {
            let id = program.function(path, &[])?;
            let own = program[id].signature.as_ref().map_err(Clone::clone)?;
            if !own.parameters.is_empty() || *self.types.get(own.result) != result {
                return Err(format!(
                    "the hosted function `{path}` must have type fn() -> {result:?}"
                ));
            }
            Ok(self.function(id))
        };
        // Rattle lowers main (including std::process::ExitCode) to a zero-argument function returning u8.
        let name = entry(main, Type::Int(Int::U8))?;
        let destroy = if program
            .thread_local_id(crate::emit::DROPPED_AT_EXIT)
            .is_ok()
        {
            format!("  call fastcc void {}()\n", entry(DESTROY, Type::Unit)?)
        } else {
            String::new()
        };
        Ok(format!(
            "
define i32 @mir2llvm_main() #0 {{
  %code = call fastcc i8 {name}()
  %status = zext i8 %code to i32
  ret i32 %status
}}
define void @mir2llvm_destroy_locals() #0 {{
{destroy}  ret void
}}
define void @mir2llvm_run(ptr %entry, ptr %argument) #0 {{
  call fastcc void %entry(ptr %argument)
  ret void
}}
"
        ))
    }
}

/// Every unit can call these, including from an inlined copy of another unit's function.
pub(crate) fn declarations(text: &mut String) {
    text.push_str(
        "
@mir2llvm_inputs = external dso_local global ptr
declare ptr @mir2llvm_map_pages(i64) nounwind
declare void @mir2llvm_unmap_pages(ptr, i64) nounwind
declare ptr @mir2llvm_remap_pages(ptr, i64, i64) nounwind
declare zeroext i1 @mir2llvm_spawn(ptr, ptr, i64) nounwind
",
    );
    for (name, parameters) in CALLS {
        let args: Vec<_> = parameters.iter().map(|it| it.text()).collect();
        let _ = writeln!(
            text,
            "declare i64 @mir2llvm_sys_{name}({}) nounwind",
            args.join(", ")
        );
    }
}
