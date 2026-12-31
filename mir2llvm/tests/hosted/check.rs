//! The parts of the hosted ABI that the standard library fixture cannot observe directly.

use crate::kit::{self, tools};
use mir2llvm::{Facts, NativeOptions, hosted};
use std::collections::BTreeSet;
use std::env;
use std::num::NonZeroUsize;
use std::path::Path;
use std::process::Command;

pub fn check(folder: &Path) -> Result<String, String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    // Whoever links the runtime may have a compiler without C23.
    for (standard, sanitize) in [("c17", false), ("c23", false), ("c23", true)] {
        run(folder, standard, sanitize)?;
    }
    allocator(folder)?;
    drifted(folder)?;
    Ok(String::new())
}

/// A function of `hosted.c` that isn't what the translator declares fails to compile, and so does one that it doesn't declare. Each
/// change stands for one that somebody makes in only one of the two.
fn drifted(folder: &Path) -> Result<(), String> {
    let work = tempfile::tempdir_in(folder).map_err(|it| it.to_string())?;
    let source = hosted::save_runtime(work.path())?;
    let compile = || {
        let mut clang = tools::clang(tools::host())?;
        clang.args(["-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-c"]);
        let object = work.path().join("hosted.o");
        tools::run(clang.arg(&source).arg("-o").arg(object))
    };
    compile()?;
    for (before, after, message) in [
        (
            "long mir2llvm_sys_read(unsigned, void *, size_t)",
            "long mir2llvm_sys_read(unsigned, void *, unsigned)",
            "conflicting types for 'mir2llvm_sys_read'",
        ),
        (
            "mir2llvm_sys_close(",
            "mir2llvm_sys_closed(",
            "no previous prototype for function 'mir2llvm_sys_close'",
        ),
    ] {
        let header = hosted::HEADER.replace(before, after);
        if header == hosted::HEADER {
            return Err(format!("hosted.h has no `{before}`"));
        }
        tools::save(work.path().join("hosted.h"), &header)?;
        match compile() {
            Err(error) if error.contains(message) => {}
            Err(error) => return Err(format!("it failed for another reason: {error}")),
            Ok(_) => return Err(format!("no compiler sees `{after}`")),
        }
    }
    Ok(())
}

/// Runs the complete runtime allocation matrix against an explicitly supplied
/// standalone allocator object. The Linux LLVM dev shell supplies the pinned
/// mimalloc object through `MIR2LLVM_TEST_ALLOCATOR`. This covers alignment above 16, zeroing, realloc
/// growth and shrink, and impossible-size failure under the same C runtime
/// linked by hosted executables.
fn allocator(folder: &Path) -> Result<(), String> {
    let Some(allocator) = env::var_os("MIR2LLVM_TEST_ALLOCATOR") else {
        return Ok(());
    };
    let allocator_path = Path::new(&allocator);
    let symbols = tools::run(
        Command::new("llvm-nm")
            .args(["--extern-only", "--defined-only", "--format=just-symbols"])
            .arg(allocator_path),
    )?;
    let prefix = if cfg!(target_os = "macos") { "_" } else { "" };
    let symbols: BTreeSet<_> = symbols
        .lines()
        .map(|it| it.strip_prefix(prefix).unwrap_or(it))
        .collect();
    for name in ["malloc", "calloc", "realloc", "free", "posix_memalign"] {
        if !symbols.contains(name) {
            return Err(format!(
                "allocator object {allocator_path:?} does not define {name}"
            ));
        }
    }
    let folder = tempfile::tempdir_in(folder).map_err(|it| it.to_string())?;
    let folder = folder.path();
    let header = include_str!("../programs/system.h").replace("#pragma once", "");
    let test_text = include_str!("../programs/runtime.c").replace("#include \"system.h\"", &header);
    let test = tools::save(folder.join("runtime-test.c"), &test_text)?;
    let runtime = tools::save(folder.join("runtime.c"), mir2llvm::RUNTIME)?;
    let counted = tools::save(
        folder.join("counted.c"),
        include_str!("../programs/counted.c"),
    )?;
    let compile = |source: &Path, object: &Path, definitions: &[&str]| -> Result<(), String> {
        let mut clang = tools::clang(tools::host())?;
        clang.args([
            "-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-pthread", "-c",
        ]);
        clang.args(definitions).arg(source).arg("-o").arg(object);
        tools::run(&mut clang).map(|_| ())
    };
    let test_o = folder.join("runtime-test.o");
    compile(&test, &test_o, &[])?;
    let runtime_o = folder.join("runtime.o");
    compile(
        &runtime,
        &runtime_o,
        &[
            "-Dmalloc=counted_malloc",
            "-Dcalloc=counted_calloc",
            "-Dfree=counted_free",
            "-Dposix_memalign=counted_posix_memalign",
        ],
    )?;
    let counted_o = folder.join("counted.o");
    compile(&counted, &counted_o, &[])?;
    let program = folder.join("runtime-test");
    let mut link = tools::clang(tools::host())?;
    link.args(["-std=c23", "-O2", "-pthread"])
        .args([&test_o, &runtime_o, &counted_o])
        .arg(allocator)
        .args(["-lm", "-o"])
        .arg(&program);
    tools::run(&mut link)?;
    tools::run(&mut Command::new(program)).map(|_| ())
}

fn run(folder: &Path, standard: &str, sanitize: bool) -> Result<(), String> {
    let work = tempfile::tempdir_in(folder).map_err(|it| it.to_string())?;
    let folder = work.path();
    hosted::save_runtime(folder)?;
    let test = tools::save(folder.join("test.c"), include_str!("test.c"))?;
    let program = folder.join("check");
    let mut clang = tools::clang(tools::host())?;
    clang.args([&format!("-std={standard}"), "-O2", "-Wall", "-Wextra"]);
    clang.args(["-Werror", "-pthread"]);
    if sanitize {
        clang.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]);
    }
    tools::run(clang.arg(test).arg("-o").arg(&program))?;
    let output = tools::run(
        Command::new(program)
            .current_dir(folder)
            .env_clear()
            .env("HOSTED", "a=b")
            .arg("two words"),
    )?;
    if output != "worker exit\nworker exit\nmain exit\n" {
        return Err(format!("unexpected thread destructors: {output:?}"));
    }
    Ok(())
}

/// Asks for memory that no system has and never uses it, in a whole program. Each has to fail, also where LLVM sees all of the runtime.
pub fn stops(folder: &Path, level: u32) -> Result<String, String> {
    let main = "
fn stops::main() -> u8 {
    term t0 = u8
    let _0: non_null
    let _1: bool
    with_storage _0: t0 {
        _1 = call \"stops::has_room\"(_0, 4611686018427387904:usize)
        cond _1 { return 1:u8 } else {}
        _1 = call \"stops::has_zeros\"(_0, 4611686018427387904:usize)
        cond _1 { return 2:u8 } else {}
        _1 = call \"stops::has_page\"(_0, 4611686018427387904:usize)
        cond _1 { return 3:u8 } else {}
        _1 = call \"stops::has_room\"(_0, 8:usize)
        cond _1 { return 0:u8 } else { return 4:u8 }
    }
}
";
    let program = rattle_ir::parse::parse(&(include_str!("../stops.mir").to_owned() + main))?;
    let options = NativeOptions {
        facts: Facts::ALL,
        ..NativeOptions::new(tools::host())
    };
    for count in [1, 2] {
        let count = NonZeroUsize::new(count).ok_or("no units")?;
        let units = hosted::translate_units(kit::proven(&program), "stops::main", &options, count)?;
        let work = folder.join(format!("{count}"));
        let objects = hosted::objects(&units, &work, level, &options, count, tools::LIMIT)?;
        if level >= 2 && count.get() > 1 && !options.target().is_apple() {
            assert_eq!(
                objects.len(),
                1,
                "optimized multi-unit hosted builds use ThinLTO"
            );
        }
        let runtime = hosted::save_runtime(&work)?;
        let program = work.join("stops");
        let mut clang = tools::clang(options.target())?;
        clang
            .args(["-std=c23", "-O2", "-fPIE", "-pthread"])
            .arg(runtime);
        clang.args(objects);
        if let Some(allocator) = env::var_os("MIR2LLVM_TEST_ALLOCATOR") {
            clang.arg(allocator);
        }
        clang.args(["-lm", "-o"]).arg(&program);
        tools::run(&mut clang)?;
        tools::run(&mut Command::new(&program)).map_err(|it| format!("{count} units: {it}"))?;
    }
    Ok(String::new())
}
