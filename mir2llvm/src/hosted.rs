//! A Linux or Apple Silicon macOS program with its own process entry and Rattle threads.

use crate::body::Body;
use crate::code::{BOOL, POINTER, Scalar, U32, U64};
use crate::emit::{self, Emitter};
use crate::processor::{Arm64Feature, Feature, X64Feature};
use crate::tools::{self, Image, run_within, save};
use crate::{Input, Module, NativeOptions, NativeTarget, Options, Request, Target, whole};
use rattle_ir::syntax::Int;
use rattle_ir::types::{Result, Type, Types};
use std::fmt::Write;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How optimized hosted code-generation units are combined.
pub use crate::Lto;

/// The allocator used by a standalone hosted executable.
///
/// Shared FFI libraries do not accept this option and always use the host's
/// allocator. The object for a custom allocator must define the `malloc`,
/// `calloc`, `realloc`, `free` and aligned-allocation symbols expected by
/// [`crate::RUNTIME`]. Any pre-`main` constructors in the allocator object
/// (such as `.init_array` or `__mod_init_func`, used by `mimalloc`) execute
/// before [`RUNTIME`]'s CPU-feature check in `main`, so custom allocator
/// objects must be compiled for the target's baseline processor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Allocator {
    /// Use the host C library allocator.
    #[default]
    System,
    /// Link a mimalloc object in place of the host allocator.
    Mimalloc(PathBuf),
    /// Link a Rattle `library/heap` object in place of the host allocator.
    Heap(PathBuf),
}

impl Allocator {
    /// The object linked for a custom allocator, if any.
    pub fn object_path(&self) -> Option<&Path> {
        match self {
            Self::System => None,
            Self::Mimalloc(path) | Self::Heap(path) => Some(path),
        }
    }

    /// Stable name used in cache keys and diagnostics.
    pub fn name(&self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Mimalloc(_) => "mimalloc",
            Self::Heap(_) => "heap",
        }
    }
}

/// Compile this separately as C17 or later with the host's headers, and link it with what [objects] makes and pthreads.
///
/// The thread locals of the main thread are dropped too, by `atexit(mir2llvm_destroy_locals)`, once `main` has returned or something
/// has called `exit`. A program that Rattle's own compiler makes ends without that, and only drops those of its other threads. So one
/// whose drops can be seen, such as by what they print, may do more here.
pub const RUNTIME: &str = include_str!("hosted.c");
/// What [`RUNTIME`] includes as `hosted.h`: the prototype of each function that crosses between it and a program. [`header`] writes it
/// from the same table as the declarations in LLVM's text, so `clang` refuses a definition that takes something else.
pub const HEADER: &str = include_str!("hosted.h");

/// Compiler flags that keep [`RUNTIME`] on the target's baseline processor,
/// even when a Nix or distro compiler wrapper injects a newer `-march` or `-mcpu`.
pub fn baseline_flags(target: NativeTarget) -> &'static [&'static str] {
    if target.is_arm() {
        // On AArch64, Clang lets `-march` override `-mcpu`, so pass both.
        &["-march=armv8-a", "-mcpu=generic"]
    } else {
        &["-march=x86-64"]
    }
}

/// Writes [`RUNTIME`] and its [`HEADER`] to this folder, and gives the path of the first.
pub fn save_runtime(folder: &Path) -> Result<PathBuf> {
    save(folder.join("hosted.h"), HEADER)?;
    save(folder.join("hosted.c"), RUNTIME)
}

/// What [`RUNTIME`] calls of a program.
const ENTRIES: [&str; 3] = ["mir2llvm_main", "mir2llvm_run", "mir2llvm_destroy_locals"];
/// The constant of a program with the features that its code was made for, by their places in [`Feature::ALL`]. [`RUNTIME`] tests for
/// each before anything of the program runs. It is part of the program's own module, so no build can tell the two something else.
const FEATURES: &str = "mir2llvm_features";
pub(crate) const DESTROY: &str = "os::thread_local::destroy_all";

fn check(
    program: Input,
    main: &str,
    request: &Request,
    options: &NativeOptions,
) -> Result<Options> {
    let own = Options::from(options);
    let processor = options.machine.processor();
    let least = processor.over_baseline();
    if processor != least {
        return Err(format!(
            "a hosted program can't be for `{}`, as LLVM takes that to have more than the program could test for at its start: name features instead, such as `{}`",
            processor.name(),
            least.features()
        ));
    }
    match options.target() {
        NativeTarget::LinuxX64 | NativeTarget::LinuxArm64 | NativeTarget::MacArm64 => {
            crate::check(program, request, &own, Some(main)).map(|()| own)
        }
        target => Err(format!(
            "no hosted runtime for {} ({})",
            target.name(),
            target.triple()
        )),
    }
}

/// Translates a complete program. Include os::thread_local::destroy_all when printing the MIR of a program with TLS drops.
pub fn translate<'p>(
    program: impl Into<Input<'p>>,
    main: &str,
    options: &NativeOptions,
) -> Result<Module> {
    let (program, request) = (program.into(), Request::default());
    let options = check(program, main, &request, options)?;
    emit::emit(
        Types::new(program.program()),
        &request,
        &options,
        Some(main),
    )
}

/// Translate one program for parallel compilation by [objects].
/// Only the first module defines the C entry points.
pub fn translate_units<'p>(
    program: impl Into<Input<'p>>,
    main: &str,
    options: &NativeOptions,
    count: NonZeroUsize,
) -> Result<Vec<Module>> {
    translate_units_with_request(program, main, options, count, &Request::default())
}

/// Says that a module is part of a position-independent executable, as `clang -fPIE` does. LLVM then reaches a thread's own data
/// without a call or a load. Such a module can't be part of a library.
pub(crate) const EXECUTABLE: &str = "\
!2 = !{i32 8, !\"PIC Level\", i32 2}
!3 = !{i32 7, !\"PIE Level\", i32 2}
";

/// Makes the objects of a hosted program's units, for a position-independent executable: all but that of [`RUNTIME`]. A single unit becomes one module with
/// [`crate::RUNTIME`], which LLVM optimizes as a whole. Optimized multi-unit builds use ThinLTO when selected. Sanitized builds, level 0 and an explicit
/// [`Lto::None`] keep the runtime in its own object.
pub fn objects(
    units: &[Module],
    folder: &Path,
    level: u32,
    options: &NativeOptions,
    jobs: NonZeroUsize,
    limit: Duration,
) -> Result<Vec<PathBuf>> {
    let lto = Lto::fitting(level, units.len(), options);
    objects_with_lto(units, folder, level, options, jobs, limit, lto)
}

/// Makes the objects of a hosted program, selecting ThinLTO for optimized
/// multi-unit builds when requested. A single unit still uses the full-module
/// path because that lets LLVM optimize the runtime and program together.
pub fn objects_with_lto(
    units: &[Module],
    folder: &Path,
    level: u32,
    options: &NativeOptions,
    jobs: NonZeroUsize,
    limit: Duration,
    lto: Lto,
) -> Result<Vec<PathBuf>> {
    crate::units::check_build(units, level, options, Image::Executable, lto)?;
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
    if lto == Lto::Thin {
        let mut parts = crate::units::bitcode(&modules, folder, level, options, jobs, limit)?;
        let runtime_bc = runtime.with_extension("bc");
        run_within(
            &mut tools::thinlto_passes(&tools::pipeline(level, options), &runtime, &runtime_bc),
            limit,
        )?;
        parts.push(runtime_bc);
        let object = folder.join("program.o");
        return whole::thinlto(&parts, options.target(), jobs.get(), level, &object, limit);
    }
    if units.len() == 1 && level > 0 && !options.is_sanitized {
        let mut parts = Vec::new();
        for (index, it) in modules.iter().enumerate() {
            parts.push(save(folder.join(format!("unit{index}.ll")), &it.text)?);
        }
        parts.push(runtime);
        let module = whole::link(
            &parts,
            ENTRIES.into_iter().chain([FEATURES]),
            level,
            folder,
            limit,
        )?;
        let object = folder.join("program.o");
        run_within(&mut tools::llc(&module, level, &object), limit)?;
        return Ok(vec![object]);
    }
    let mut objects = crate::units::independent(&modules, folder, level, options, jobs, limit)?;
    let object = folder.join("runtime.o");
    run_within(&mut tools::llc(&runtime, level, &object), limit)?;
    objects.push(object);
    Ok(objects)
}

/// The same hosted translation with explicit interface and foreign-function metadata.
pub fn translate_units_with_request<'p>(
    program: impl Into<Input<'p>>,
    main: &str,
    options: &NativeOptions,
    count: NonZeroUsize,
    request: &Request,
) -> Result<Vec<Module>> {
    let program = program.into();
    let options = check(program, main, request, options)?;
    crate::units::emit_program(
        Types::new(program.program()),
        request,
        &options,
        count,
        Some(main),
    )
}

/// A type that crosses between a program and `hosted.c`, as LLVM and as C has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Crossing {
    Word,
    Size,
    /// A string that ends with a 0.
    Text,
    /// Memory that C only reads.
    In,
    Out,
    Bool,
}
use Crossing::{Bool, In, Out, Size, Text, Word};

impl Crossing {
    fn scalar(self) -> Scalar {
        match self {
            Word => U32,
            Size => U64,
            Text | In | Out => POINTER,
            Bool => BOOL,
        }
    }

    fn c(self) -> &'static str {
        match self {
            Word => "unsigned",
            Size => "size_t",
            Text => "const char *",
            In => "const void *",
            Out => "void *",
            Bool => "bool",
        }
    }
}

/// The operands of the pinned library's raw Linux calls, each of which gives the kernel's result. The trailing path sizes belong to
/// Rattle's contracts.
const CALLS: &[(&str, &[Crossing])] = &[
    ("bind", &[Word, In, Word]),
    ("clock_gettime", &[Word, Out]),
    ("close", &[Word]),
    ("fdatasync", &[Word]),
    ("fstat", &[Word, Out]),
    ("fsync", &[Word]),
    ("ftruncate", &[Word, Size]),
    ("getdents64", &[Word, Out, Word]),
    ("lseek", &[Word, Size, Word]),
    ("lstat", &[Text, Out, Size]),
    ("mkdir", &[Text, Word, Size]),
    ("nanosleep", &[In, Out]),
    ("newfstatat", &[Word, Text, Out, Word, Size]),
    ("openat", &[Word, Text, Word, Word, Size]),
    ("pipe2", &[Out, Word]),
    ("pread64", &[Word, Out, Size, Size]),
    ("pwrite64", &[Word, In, Size, Size]),
    ("read", &[Word, Out, Size]),
    ("readv", &[Word, Out, Size]),
    ("renameat2", &[Word, Text, Word, Text, Word, Size, Size]),
    ("report", &[In, Size]),
    ("sched_getaffinity", &[Word, Word, Out]),
    ("sendmsg", &[Word, In, Word]),
    ("recvmsg", &[Word, Out, Word]),
    ("setsockopt_nodelay", &[Word, Word, Word, In, Word]),
    ("setsockopt_reuseaddr", &[Word, Word, Word, In, Word]),
    ("socket", &[Word, Word, Word]),
    ("socketpair", &[Word, Word, Word, Out]),
    ("statx", &[Word, Text, Word, Word, Out, Size]),
    ("unlinkat", &[Word, Text, Word, Size]),
    ("write", &[Word, In, Size]),
    ("writev", &[Word, In, Size]),
    ("prctl_set_no_new_privs", &[Word, Size, Size, Size, Size]),
];

/// What a program calls of `hosted.c` besides: the name, the result and the operands.
const HOOKS: &[(&str, Option<Crossing>, &[Crossing])] = &[
    ("mir2llvm_map_pages", Some(Out), &[Size]),
    ("mir2llvm_unmap_pages", None, &[Out, Size]),
    ("mir2llvm_remap_pages", Some(Out), &[Out, Size, Size]),
    ("mir2llvm_spawn", Some(Bool), &[Out, Out, Size]),
];

/// The variable of `hosted.c` with the arguments and the environment.
const INPUTS: &str = "mir2llvm_inputs";

/// What `hosted.c` has by name, for a program or for the system.
pub(crate) fn names() -> Vec<&'static str> {
    // All others start with `mir2llvm_`, which no export has.
    let hooks = HOOKS.iter().map(|it| it.0);
    hooks.chain([INPUTS, FEATURES]).chain(ENTRIES).collect()
}

/// What `hosted.h` has to be.
pub fn header() -> String {
    let own = |result: &str, name: &str, operands: &[Crossing]| {
        let gap = if result.ends_with('*') { "" } else { " " };
        let operands: Vec<&str> = operands.iter().map(|it| it.c()).collect();
        let operands = match operands[..] {
            [] => "void".to_string(),
            _ => operands.join(", "),
        };
        format!("{result}{gap}{name}({operands});\n")
    };
    let mut text = "// Written by `hosted::header` in mir2llvm/src/hosted.rs. A test says how to write it again.\n\
        #pragma once\n#include <stdbool.h>\n#include <stddef.h>\n\n\
        // What a program calls.\n"
        .to_string();
    let _ = writeln!(text, "extern const void *const *{INPUTS};");
    for (name, result, operands) in HOOKS {
        text += &own(result.map_or("void", Crossing::c), name, operands);
    }
    for (name, operands) in CALLS {
        text += &own("long", &format!("mir2llvm_sys_{name}"), operands);
    }
    text += "\n// What a program has for C. A function pointer of Rattle's has LLVM's fastcc, so C only passes it on.\n";
    let [main, run, destroy] = ENTRIES;
    text += &own("int", main, &[]);
    text += &own("void", run, &[Out, Out]);
    text += &own("void", destroy, &[]);
    text += "\n// What the program's code needs of the processor besides its target's baseline, as bits of the list for its architecture.\n";
    let _ = writeln!(text, "extern const unsigned {FEATURES};");
    text += "\n// For each feature: its bit, a name for C and LLVM's name.\n";
    text += &feature_list::<X64Feature>("X64");
    text += &feature_list::<Arm64Feature>("ARM64");
    text
}

/// A macro that gives each feature to another one, so that C which lacks a test for one doesn't compile.
fn feature_list<F: Feature>(architecture: &str) -> String {
    let all = F::ALL.iter().enumerate().map(|(bit, it)| {
        let name = it.name();
        format!(" \\\n  X({bit}, {}, \"{name}\")", name.replace('.', "_"))
    });
    let all: String = all.collect();
    format!("#define MIR2LLVM_{architecture}_FEATURES(X){all}\n")
}

impl Body<'_, '_> {
    pub(crate) fn hosted_system_call(
        &mut self,
        name: &str,
        registers: &[&str],
        scalars: &[Scalar],
    ) -> Result<String> {
        if self.code.options.target() == Target::Native(NativeTarget::MacArm64)
            && matches!(
                name,
                "bind"
                    | "sendmsg"
                    | "recvmsg"
                    | "setsockopt_nodelay"
                    | "setsockopt_reuseaddr"
                    | "socket"
                    | "socketpair"
                    | "prctl_set_no_new_privs"
            )
        {
            return Err(format!(
                "no translation for the system call `{name}` on macOS"
            ));
        }
        let Some((_, expected)) = CALLS.iter().find(|(it, _)| *it == name) else {
            return Err(format!("no translation for the system call `{name}`"));
        };
        if !scalars
            .iter()
            .copied()
            .eq(expected.iter().map(|it| it.scalar()))
        {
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
        let features = match self.options {
            Options::Native(it) => it.machine.processor().bits(),
            Options::Wasm32(_) => return Err("no hosted runtime for wasm32".into()),
        };
        Ok(format!(
            "
@{FEATURES} = constant i32 {features}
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
    let _ = writeln!(text, "\n@{INPUTS} = external dso_local global ptr");
    let mut declare = |result: &str, name: &str, operands: &[Crossing]| {
        let operands: Vec<_> = operands.iter().map(|it| it.scalar().text()).collect();
        let operands = operands.join(", ");
        let _ = writeln!(text, "declare {result} @{name}({operands}) nounwind");
    };
    for (name, result, operands) in HOOKS {
        let result = match result {
            None => "void".into(),
            Some(Bool) => "zeroext i1".into(),
            Some(it) => it.scalar().text(),
        };
        declare(&result, name, operands);
    }
    for (name, operands) in CALLS {
        declare("i64", &format!("mir2llvm_sys_{name}"), operands);
    }
}

#[cfg(test)]
mod test;
