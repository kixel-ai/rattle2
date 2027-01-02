//! Compile a hosted package and link it with the native runtime and optional Rust shims.
//! Run in the llvm dev shell. No theorem covers the compiler or these tools.
//!
//! `--facts all` is only for a program that Rattle proved, or for a measurement whose answers something checks.
//!
//! `--features +sha,+avx2` lets the code use those, and the program then tests for them at its start. `--cpu NAME` stands for the
//! features of that processor that we have by name, and for nothing else that LLVM knows of it, as the program couldn't test for that.
//!
//! `--musl ROOT` links a static executable that needs no library or loader of the host. ROOT is a folder with musl's `include` and
//! `lib`, with `lib/libclang_rt.builtins.a`, and with `lib/malloc.o`, an allocator, as `MIR2LLVM_MUSL` in that shell.

#![allow(clippy::disallowed_methods, reason = "tests pick their own programs")]

use mir2llvm::hosted::Allocator;
use mir2llvm::{Facts, Lto, Machine, NativeOptions, NativeTarget, UnprovedProgram, hosted, tools};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut args = args.as_slice();
    let (mut plain, mut level, mut musl, mut lto_name, mut allocator_name) =
        (false, 2, None, None, None);
    let (mut cpu, mut features) = ("", "");
    let mut options = NativeOptions::new(NativeTarget::host().ok_or("unsupported host")?);
    while let [flag, rest @ ..] = args {
        let Some(name) = flag.to_str().filter(|it| it.starts_with("--")) else {
            break;
        };
        args = rest;
        let is_alone = match name {
            "--asan" => {
                options.is_sanitized = true;
                true
            }
            "--program" => {
                plain = true;
                true
            }
            _ => false,
        };
        if is_alone {
            continue;
        }
        let [value, rest @ ..] = args else {
            return Err(format!("{name} needs a value"));
        };
        args = rest;
        let word = value.to_str().unwrap_or_default();
        match name {
            "--musl" => musl = Some(Path::new(value)),
            "--cpu" => cpu = value.to_str().ok_or("invalid --cpu")?,
            "--features" => features = value.to_str().ok_or("invalid --features")?,
            "--level" => level = word.parse().map_err(|_| "a level is from 0 to 3")?,
            "--lto" => {
                lto_name = Some(match word {
                    "none" => Lto::None,
                    "thin" => Lto::Thin,
                    _ => return Err(format!("there is no LTO mode `{word}`")),
                });
            }
            "--allocator" => allocator_name = Some(word),
            "--facts" => {
                options.facts = match word {
                    "all" => Facts::ALL,
                    "none" => Facts::default(),
                    _ => return Err(format!("there are no facts `{word}`")),
                }
            }
            _ => return Err(format!("there is no {name}")),
        }
    }
    options.machine = Machine::parse(options.target(), cpu, features)?.over_baseline();
    let sanitized = options.is_sanitized;
    let [source, entry, count, output, libraries @ ..] = args else {
        return Err("usage: hosted [--asan] [--program] [--musl ROOT] [--allocator system|mimalloc[:OBJECT]|heap[:OBJECT]] [--lto none|thin] [--cpu NAME] [--features LIST] [--level 0-3] [--facts all|none] PROGRAM.json CRATE::main UNITS OUTPUT [LIBRARY...]".into());
    };
    let entry = entry.to_str().ok_or("invalid function name")?;
    let count: NonZeroUsize = count
        .to_str()
        .and_then(|it| it.parse().ok())
        .ok_or("expected a positive number of units")?;
    let lto = lto_name.unwrap_or(if level >= 2 && count.get() > 1 && !sanitized {
        Lto::Thin
    } else {
        Lto::None
    });
    let allocator = parse_allocator(allocator_name, musl)?;
    if sanitized && allocator != Allocator::System {
        return Err("a custom allocator cannot be combined with --asan".into());
    }
    let jobs = std::thread::available_parallelism().map_err(|it| it.to_string())?;
    let bytes = std::fs::read(source).map_err(|it| format!("{source:?}: {it}"))?;
    let program = if plain {
        rattle_ir::pkg::program(&bytes)?
    } else {
        rattle_ir::pkg::hosted(&bytes)?
    };
    // `--facts` says so.
    let program = UnprovedProgram::new(&program).assume_proven_for_testing();
    eprintln!("Translating {entry} in {count} units");
    let units = hosted::translate_units(program, entry, &options, count)?;
    let folder = tempfile::tempdir().map_err(|it| it.to_string())?;
    let folder = folder.path();
    eprintln!("Compiling {entry} with up to {jobs} LLVM jobs");
    let objects =
        hosted::objects_with_lto(&units, folder, level, &options, jobs, Duration::MAX, lto)?;
    let hosted = hosted::save_runtime(folder)?;
    if let Some(root) = musl {
        if sanitized || options.target().is_apple() {
            return Err("--musl links neither a sanitizer nor for macOS".into());
        }
        let mut link = static_link(root, &options);
        link.args(objects).arg(hosted).args(libraries);
        if let Some(object) = allocator.object_path() {
            link.arg(object);
        }
        // Its own `libc.a` has the threads and the math too.
        link.arg(root.join("lib/libc.a"));
        link.arg(root.join("lib/libclang_rt.builtins.a"));
        link.arg(root.join("lib/crtn.o")).arg("-o").arg(output);
        tools::run_within(&mut link, Duration::MAX)?;
        return Ok(());
    }
    let mut link = tools::clang(options.target())?;
    link.args(["-std=c23", "-O2", "-fPIE", "-pthread"]);
    link.args(hosted::baseline_flags(options.target()));
    if !options.target().is_apple() {
        link.args(["-pie", "-fuse-ld=lld", "-Wl,--build-id=sha1", "-ldl"]);
    }
    if sanitized {
        link.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]);
    }
    link.args(objects).arg(hosted).args(libraries);
    if let Some(object) = allocator.object_path() {
        link.arg(object);
    }
    link.args(["-lm", "-o"]).arg(Path::new(output));
    tools::run_within(&mut link, Duration::MAX)?;
    Ok(())
}

/// Resolves an explicit standalone allocator choice. Bare `mimalloc` and
/// `heap` names use the corresponding environment variable, or the mimalloc
/// object supplied by `--musl`. Custom allocator objects may run pre-`main`
/// constructors before `hosted.c`'s CPU-feature check and must stay on the
/// target's baseline processor.
fn parse_allocator(name: Option<&str>, musl: Option<&Path>) -> Result<Allocator, String> {
    let Some(name) = name else {
        return Ok(match musl {
            Some(root) => Allocator::Mimalloc(root.join("lib/malloc.o")),
            None => Allocator::System,
        });
    };
    if name == "system" {
        return Ok(Allocator::System);
    }
    let separator = name.find([':', '=']);
    let (kind, path) = separator.map_or((name, None), |at| {
        (&name[..at], Some(Path::new(&name[at + 1..])))
    });
    let path = path
        .map(Path::to_owned)
        .or_else(|| match kind {
            "mimalloc" => std::env::var_os("MIR2LLVM_MIMALLOC").map(PathBuf::from),
            "heap" => std::env::var_os("MIR2LLVM_HEAP").map(PathBuf::from),
            _ => None,
        })
        .or_else(|| {
            (kind == "mimalloc")
                .then(|| musl.map(|root| root.join("lib/malloc.o")))
                .flatten()
        })
        .ok_or_else(|| format!("--allocator {kind} needs an object path"))?;
    match kind {
        "mimalloc" => Ok(Allocator::Mimalloc(path)),
        "heap" => Ok(Allocator::Heap(path)),
        _ => Err(format!("there is no allocator `{kind}`")),
    }
}

/// `clang` with musl alone, and nothing of the host. The start files go first and `crtn.o` last.
fn static_link(root: &Path, options: &NativeOptions) -> Command {
    let plain = std::env::var_os("MIR2LLVM_CLANG").unwrap_or("clang".into());
    let mut link = Command::new(plain);
    let triple = options.target().triple().replace("-gnu", "-musl");
    link.args(["-target", &triple, "-std=c23", "-O2", "-static"]);
    link.args(hosted::baseline_flags(options.target()));
    link.args(["-nostdlibinc", "-isystem"])
        .arg(root.join("include"));
    // AnTT names its cache by the build id.
    link.args(["-fuse-ld=lld", "-nostdlib", "-Wl,--build-id=sha1"]);
    link.args(["crt1.o", "crti.o"].map(|it| root.join("lib").join(it)));
    link
}
