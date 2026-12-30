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

/// How optimized hosted code-generation units are combined.
pub use crate::Lto;

/// The allocator used by a standalone hosted executable.
///
/// Shared FFI libraries do not accept this option and always use the host's
/// allocator. The object for a custom allocator must define the `malloc`,
/// `calloc`, `realloc`, `free` and aligned-allocation symbols expected by
/// [`crate::RUNTIME`].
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
/// [`crate::RUNTIME`], which LLVM optimizes as a whole. Optimized multi-unit builds use ThinLTO when selected. Sanitized builds, level 0 and an explicit
/// [`Lto::None`] keep the runtime in its own object.
pub fn objects(
    units: &[Module],
    folder: &Path,
    level: u32,
    options: &Options,
    jobs: NonZeroUsize,
    limit: Duration,
) -> Result<Vec<PathBuf>> {
    let lto = if level >= 2
        && units.len() > 1
        && !options.is_sanitized
        && options.target.supports_thinlto()
    {
        Lto::Thin
    } else {
        Lto::None
    };
    objects_with_lto(units, folder, level, options, jobs, limit, lto)
}

/// Makes the objects of a hosted program, selecting ThinLTO for optimized
/// multi-unit builds when requested. A single unit still uses the full-module
/// path because that lets LLVM optimize the runtime and program together.
pub fn objects_with_lto(
    units: &[Module],
    folder: &Path,
    level: u32,
    options: &Options,
    jobs: NonZeroUsize,
    limit: Duration,
    lto: Lto,
) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(folder).map_err(|it| format!("{}: {it}", folder.display()))?;
    if lto == Lto::Thin && !options.target.supports_thinlto() {
        return Err(format!(
            "ThinLTO relocatable output is unsupported for {}",
            options.target.name()
        ));
    }
    if lto == Lto::Thin && (level < 2 || units.len() <= 1 || options.is_sanitized) {
        return Err(
            "ThinLTO requires an optimized, unsanitized build with more than one unit".into(),
        );
    }
    let mut modules = units.to_vec();
    if units.iter().any(|it| it.needs_wide) {
        modules.push(crate::wide(options)?);
    }
    // `folder` is a per-build directory. Keep the checked runtime in a private
    // per-user cache so a temporary build folder cannot expose a shared object
    // to another user of the host.
    let runtime_cache = runtime_cache(folder)?;
    let key = whole::runtime_key(options, Image::Executable, limit)?;
    let source = runtime_cache.join(format!("{key}.c"));
    let runtime = runtime_cache.join(format!("{key}.ll"));
    let runtime_bc = runtime_cache.join(format!("{key}.bc"));
    whole::runtime_bitcode(
        &source,
        options,
        Image::Executable,
        &key,
        &runtime,
        &runtime_bc,
        limit,
    )?;
    if units.len() > 1 && level >= 2 && lto == Lto::Thin && !options.is_sanitized {
        let mut parts = crate::units::bitcode(&modules, folder, level, options, jobs, limit)?;
        let runtime_thinlto = folder.join("runtime.thinlto.bc");
        run_within(
            &mut tools::thinlto_passes(
                &tools::pipeline(level, options),
                &runtime_bc,
                &runtime_thinlto,
            ),
            limit,
        )?;
        parts.push(runtime_thinlto);
        let object = folder.join("program.o");
        return whole::thinlto(&parts, options.target, jobs.get(), level, &object, limit);
    }
    if units.len() == 1 && level > 0 && !options.is_sanitized {
        let mut parts = Vec::new();
        for (index, it) in modules.iter().enumerate() {
            parts.push(save(folder.join(format!("unit{index}.ll")), &it.text)?);
        }
        parts.push(runtime_bc.clone());
        let module = whole::link(&parts, ENTRIES.into_iter(), level, folder, limit)?;
        let object = folder.join("program.o");
        run_within(&mut tools::llc(&module, level, &object), limit)?;
        return Ok(vec![object]);
    }
    let mut objects =
        crate::units::objects_with_lto(&modules, folder, level, options, jobs, limit, Lto::None)?;
    let object = folder.join("runtime.o");
    run_within(&mut tools::llc(&runtime_bc, level, &object), limit)?;
    objects.push(object);
    Ok(objects)
}

fn runtime_cache(folder: &Path) -> Result<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|path| !path.is_empty())
                .map(|home| PathBuf::from(home).join(".cache"))
        });
    let Some(base) = base else {
        return Ok(folder.join(".mir2llvm-runtime"));
    };
    let cache = base.join("snek/mir2llvm-runtime");
    if std::fs::create_dir_all(&cache).is_err() {
        return Ok(folder.join(".mir2llvm-runtime"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&cache)
            .map_err(|error| format!("{}: {error}", cache.display()))?
            .permissions();
        if permissions.mode() & 0o077 != 0 {
            permissions.set_mode(0o700);
            std::fs::set_permissions(&cache, permissions)
                .map_err(|error| format!("{}: {error}", cache.display()))?;
        }
        let mode = std::fs::metadata(&cache)
            .map_err(|error| format!("{}: {error}", cache.display()))?
            .permissions()
            .mode();
        if mode & 0o077 != 0 {
            return Err(format!("runtime cache {} is not private", cache.display()));
        }
    }
    Ok(cache)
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
const CALLS: &[(&str, &[Scalar])] = &[
    ("bind", &[U32, POINTER, U32]),
    ("clock_gettime", &[U32, POINTER]),
    ("close", &[U32]),
    ("fdatasync", &[U32]),
    ("fstat", &[U32, POINTER]),
    ("fsync", &[U32]),
    ("ftruncate", &[U32, U64]),
    ("getdents64", &[U32, POINTER, U32]),
    ("lseek", &[U32, U64, U32]),
    ("lstat", &[POINTER, POINTER, U64]),
    ("mkdir", &[POINTER, U32, U64]),
    ("nanosleep", &[POINTER, POINTER]),
    ("newfstatat", &[U32, POINTER, POINTER, U32, U64]),
    ("openat", &[U32, POINTER, U32, U32, U64]),
    ("pipe2", &[POINTER, U32]),
    ("pread64", &[U32, POINTER, U64, U64]),
    ("pwrite64", &[U32, POINTER, U64, U64]),
    ("read", &[U32, POINTER, U64]),
    ("readv", &[U32, POINTER, U64]),
    ("renameat2", &[U32, POINTER, U32, POINTER, U32, U64, U64]),
    ("report", &[POINTER, U64]),
    ("sched_getaffinity", &[U32, U32, POINTER]),
    ("sendmsg", &[U32, POINTER, U32]),
    ("recvmsg", &[U32, POINTER, U32]),
    ("setsockopt_nodelay", &[U32, U32, U32, POINTER, U32]),
    ("setsockopt_reuseaddr", &[U32, U32, U32, POINTER, U32]),
    ("socket", &[U32, U32, U32]),
    ("socketpair", &[U32, U32, U32, POINTER]),
    ("statx", &[U32, POINTER, U32, U32, POINTER, U64]),
    ("unlinkat", &[U32, POINTER, U32, U64]),
    ("write", &[U32, POINTER, U64]),
    ("writev", &[U32, POINTER, U64]),
    ("prctl_set_no_new_privs", &[U32, U64, U64, U64, U64]),
];

impl Body<'_, '_> {
    pub(crate) fn hosted_system_call(
        &mut self,
        name: &str,
        registers: &[&str],
        scalars: &[Scalar],
    ) -> Result<String> {
        if self.code.options.target == Target::MacArm64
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
        if name == "pipe2" && self.code.options.target == Target::MacArm64 {
            return Err("no translation for the system call `pipe2` on macOS".into());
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
