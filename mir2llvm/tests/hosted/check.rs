//! The parts of the hosted ABI that the standard library fixture cannot observe directly.

use crate::kit::{self, tools};
use mir2llvm::{Facts, Machine, NativeOptions, hosted};
use std::collections::BTreeSet;
use std::env;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub fn check(folder: &Path) -> Result<String, String> {
    std::fs::create_dir_all(folder).map_err(|it| it.to_string())?;
    // Whoever links the runtime may have a compiler without C23.
    for (standard, sanitize) in [("c17", false), ("c23", false), ("c23", true)] {
        run(folder, standard, sanitize)?;
    }
    allocator(folder)?;
    drifted(folder)?;
    baseline(folder)?;
    features(folder)?;
    Ok(String::new())
}

/// Under a compiler wrapper that injects a newer CPU, `hosted.c` must still compile for the target's
/// baseline processor so `main` cannot SIGILL before `require()` runs. Without the baseline flag,
/// the same wrapper emits non-baseline instructions and this check must reject the object.
fn baseline(folder: &Path) -> Result<(), String> {
    let host = tools::host();
    let work = tempfile::tempdir_in(folder).map_err(|it| it.to_string())?;
    let source = hosted::save_runtime(work.path())?;

    let real_clang = tools::clang(host)?.get_program().to_owned();
    let real_clang_path = if Path::new(&real_clang).components().count() > 1 {
        PathBuf::from(&real_clang)
    } else {
        let path = env::var_os("PATH").ok_or("PATH is unset")?;
        env::split_paths(&path)
            .map(|dir| dir.join(&real_clang))
            .find(|it| it.is_file())
            .ok_or_else(|| format!("cannot find `{}` on PATH", real_clang.to_string_lossy()))?
    };

    let newer_cpu = if host.is_arm() {
        "-march=armv8.9-a+cssc -mcpu=neoverse-v3"
    } else {
        "-march=x86-64-v3"
    };
    let wrapper = work.path().join("clang-wrapper.sh");
    let script = format!("exec '{}' {newer_cpu} \"$@\"\n", real_clang_path.display());
    tools::save(wrapper.clone(), &script)?;

    let compile_with_wrapper = |with_baseline: bool, name: &str| -> Result<PathBuf, String> {
        let object = work.path().join(name);
        // Invoke via `sh` so parallel test threads cannot trigger ETXTBSY on a freshly written script.
        let mut cmd = Command::new("sh");
        cmd.arg(&wrapper);
        cmd.args([
            "-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-c", "-fPIE", "-pthread",
        ]);
        if with_baseline {
            cmd.args(hosted::baseline_flags(host));
        }
        cmd.arg(&source).arg("-o").arg(&object);
        tools::run(&mut cmd)?;
        Ok(object)
    };

    // Negative control: omitting baseline flags under the wrapper must produce non-baseline code.
    let unconstrained = compile_with_wrapper(false, "unconstrained.o")?;
    if check_baseline_object(&unconstrained, host).is_ok() {
        return Err(format!(
            "negative control failed: compiling hosted.c under `{newer_cpu}` without baseline flags was not rejected"
        ));
    }

    // Positive check: passing `hosted::baseline_flags` overrides the wrapper and yields baseline code.
    let baseline_obj = compile_with_wrapper(true, "baseline.o")?;
    check_baseline_object(&baseline_obj, host)?;
    Ok(())
}

fn check_baseline_object(object: &Path, target: mir2llvm::NativeTarget) -> Result<(), String> {
    let mut cmd = Command::new("llvm-objdump");
    cmd.args(["-d", "--no-show-raw-insn"]);
    if target.is_arm() {
        cmd.args(["--mcpu=generic", "--mattr=-cssc,-lse,-crypto,-sha2,-aes"]);
    }
    let code = tools::run(cmd.arg(object))?;
    let mut non_baseline = Vec::new();
    for line in code.lines() {
        let Some((_, rest)) = line.split_once('\t') else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let Some(mnemonic) = parts.next() else {
            continue;
        };
        let first_operand = parts.next().unwrap_or("");
        let forbidden = if target.is_arm() {
            let scalar_cssc = matches!(mnemonic, "umax" | "umin" | "smax" | "smin")
                && (first_operand.starts_with('w') || first_operand.starts_with('x'));
            mnemonic == "<unknown>"
                || scalar_cssc
                || mnemonic.starts_with("aes")
                || mnemonic.starts_with("sha")
                || mnemonic.starts_with("pmull")
                || mnemonic.starts_with("cas")
                || mnemonic.starts_with("swp")
                || mnemonic.starts_with("ldadd")
                || mnemonic.starts_with("stadd")
                || mnemonic.starts_with("ldset")
        } else {
            mnemonic.starts_with('v')
                || mnemonic.starts_with("andn")
                || mnemonic.starts_with("bextr")
                || mnemonic.starts_with("blsi")
                || mnemonic.starts_with("blsmsk")
                || mnemonic.starts_with("blsr")
                || mnemonic.starts_with("bzhi")
                || mnemonic.starts_with("mulx")
                || mnemonic.starts_with("pdep")
                || mnemonic.starts_with("pext")
                || mnemonic.starts_with("rorx")
                || mnemonic.starts_with("sarx")
                || mnemonic.starts_with("shlx")
                || mnemonic.starts_with("shrx")
                || mnemonic.starts_with("tzcnt")
                || mnemonic.starts_with("lzcnt")
                || mnemonic.starts_with("popcnt")
                || mnemonic.starts_with("movbe")
                || mnemonic.starts_with("aes")
                || mnemonic.starts_with("sha")
                || mnemonic.starts_with("pclmul")
                || mnemonic.starts_with("crc32")
                || matches!(
                    mnemonic,
                    "pshufb" | "palignr" | "pinsrd" | "pinsrq" | "pmulld" | "ptest" | "pcmpeqq"
                )
        };
        if forbidden {
            non_baseline.push(mnemonic.to_owned());
        }
    }
    if !non_baseline.is_empty() {
        non_baseline.sort();
        non_baseline.dedup();
        return Err(format!(
            "hosted.o contains non-baseline instructions: {}",
            non_baseline.join(", ")
        ));
    }
    Ok(())
}

/// A function of `hosted.c` that isn't what the translator declares fails to compile, and so does one that it doesn't declare. Each
/// change stands for one that somebody makes in only one of the two.
fn drifted(folder: &Path) -> Result<(), String> {
    let work = tempfile::tempdir_in(folder).map_err(|it| it.to_string())?;
    let source = hosted::save_runtime(work.path())?;
    let compile = || {
        let mut clang = tools::clang(tools::host())?;
        clang.args(["-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-c"]);
        clang.args(hosted::baseline_flags(tools::host()));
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

/// Four rounds and four words of the schedule of SHA-256, whose results it writes. With `sha` or `sha2` those are instructions.
const SHA256: &str = "
fn features::main() -> u8 {
    term t0 = [u32; 4] term t1 = simd [u32; 4]
    term t2 = [u32; 8] term t3 = simd [u32; 8]
    term t4 = [u32; 16] term t5 = simd [u32; 16]
    let _0: t4 let _1: t5 let _2: t1 let _3: t2 let _4: t3 let _5: isize let _6: non_null let _7: non_null
    _0 = construct t4.0(1:u32, 3:u32, 5:u32, 7:u32, 11:u32, 13:u32, 17:u32, 19:u32, 23:u32, 29:u32, 31:u32, 37:u32, 41:u32, 43:u32, 47:u32, 53:u32)
    _1 = vector from_array _0
    _2 = vector sha256_schedule _1
    _3 = construct t2.0(1779033703:u32, 3144134277:u32, 1013904242:u32, 2773480762:u32, 1359893119:u32, 2600822924:u32, 528734635:u32, 1541459225:u32)
    _4 = vector from_array _3
    _4 = vector sha256_rounds _4, _2
    with_storage _6: t1 { with_storage _7: t3 {
        store *(_6: t1) = _2
        _5 = intrinsic system_call.write(1:u32, _6, 16:usize)
        store *(_7: t3) = _4
        _5 = intrinsic system_call.write(1:u32, _7, 32:usize)
        return 0:u8
    } }
}
";

/// What a program says that stops at its start.
const LACKS: &str = "this program is compiled for processor features that this host lacks: ";

/// A program for more than the baseline gives the same answers on a processor that has it, and ends with what is missing on any other.
fn features(folder: &Path) -> Result<(), String> {
    let (host, program) = (tools::host(), rattle_ir::parse::parse(SHA256)?);
    let (feature, instructions) = match host.is_arm() {
        true => ("sha2", ["sha256h", "sha256su1"]),
        false => ("sha", ["sha256rnds2", "sha256msg2"]),
    };
    let folder = tempfile::tempdir_in(folder).map_err(|it| it.to_string())?;
    let output = |command: &mut Command| -> Result<Output, String> {
        command.output().map_err(|it| format!("{command:?}: {it}"))
    };
    let refuses = |it: &Output, missing: &str| {
        let said = String::from_utf8_lossy(&it.stderr);
        match it.status.code() == Some(1)
            && it.stdout.is_empty()
            && said == format!("{LACKS}{missing}\n")
        {
            true => Ok(()),
            false => Err(format!(
                "it doesn't say that `{missing}` is missing: {it:?}"
            )),
        }
    };
    let mut answers = BTreeSet::new();
    for (name, list, count) in [
        ("plain", String::new(), 1),
        ("whole", format!("+{feature}"), 1),
        ("units", format!("+{feature}"), 2),
    ] {
        let options = NativeOptions::new(Machine::parse(host, "", &list)?);
        let count = NonZeroUsize::new(count).ok_or("no units")?;
        let mut units =
            hosted::translate_units(kit::proven(&program), "features::main", &options, count)?;
        let build = |units: &[mir2llvm::Module], name: &str| {
            link(units, &options, count, &folder.path().join(name))
        };
        let own = build(&units, name)?;
        let found = output(&mut Command::new(&own))?;
        let is_plain = list.is_empty();
        let code = tools::run(Command::new("llvm-objdump").arg("-d").arg(&own))?;
        for it in instructions {
            if code.contains(it) == is_plain {
                return Err(format!("{name}: {it} should only be there with {feature}"));
            }
        }
        if is_plain || has_sha256() {
            if !found.status.success() || found.stdout.len() != 48 {
                return Err(format!("{name}: {found:?}"));
            }
            answers.insert(found.stdout);
        } else {
            refuses(&found, feature)?;
        }
        // The same as on a real processor, but with one that lacks it.
        if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            let old = output(
                Command::new("qemu-x86_64")
                    .args(["-cpu", "qemu64"])
                    .arg(&own),
            )?;
            match is_plain {
                true if old.status.success() => drop(answers.insert(old.stdout)),
                true => return Err(format!("{name} with QEMU: {old:?}")),
                false => refuses(&old, feature)?,
            }
        }
        // No processor has a feature that we have no name for, so this stops on each host.
        let mut changed = 0;
        for it in &mut units {
            let before = "@mir2llvm_features = constant i32 ";
            if let Some((start, rest)) = it.text.split_once(before) {
                let end = rest.split_once('\n').ok_or("a constant has no end")?.1;
                it.text = format!("{start}{before}-2147483648\n{end}");
                changed += 1;
            }
        }
        if changed != 1 {
            return Err(format!("{changed} units say what the program needs"));
        }
        let other = build(&units, &format!("{name}-unknown"))?;
        refuses(&output(&mut Command::new(other))?, "unknown")?;
    }
    match answers.len() {
        1 => Ok(()),
        _ => Err(format!(
            "SHA-256 has other answers with {feature}: {answers:?}"
        )),
    }
}

fn has_sha256() -> bool {
    #[cfg(target_arch = "aarch64")]
    return std::arch::is_aarch64_feature_detected!("sha2");
    #[cfg(target_arch = "x86_64")]
    return std::is_x86_feature_detected!("sha");
}

/// Links a hosted program in this folder.
fn link(
    units: &[mir2llvm::Module],
    options: &NativeOptions,
    jobs: NonZeroUsize,
    folder: &Path,
) -> Result<PathBuf, String> {
    let objects = hosted::objects(units, folder, 2, options, jobs, tools::LIMIT)?;
    let program = folder.join("program");
    let mut clang = tools::clang(options.target())?;
    clang
        .args(["-std=c23", "-O2", "-fPIE", "-pthread"])
        .args(hosted::baseline_flags(options.target()))
        .arg(hosted::save_runtime(folder)?)
        .args(objects)
        .args(["-lm", "-o"])
        .arg(&program);
    tools::run(&mut clang)?;
    Ok(program)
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
            .args(hosted::baseline_flags(options.target()))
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

/// A custom Rattle `#[global_allocator]` (`global::extern-*`) that tracks live bytes across
/// `allocate`, `allocate_zeroed`, `reallocate` (grow/shrink/zero-size), and `deallocate`, and
/// deterministically refuses allocation `#N` (once, and onward) without LLVM allocation elision.
const GLOBAL_ALLOCATOR: &str = r#"
static alloc::HEAP: unit { initial 0:unit }
thread_local alloc::LIVE_BYTES: usize { }
thread_local alloc::CALLS: usize { }
thread_local alloc::FAIL_AT: usize { }
thread_local alloc::FAIL_MODE: u8 { }

fn alloc::live_bytes() -> usize {
    let _0: non_null
    let _1: usize
    _0 = thread_local_pointer alloc::LIVE_BYTES
    _1 = load *(_0: usize)
    return _1
}

fn alloc::set_failure(_0: usize, _1: u8) -> unit {
    let _2: non_null
    _2 = thread_local_pointer alloc::CALLS
    store *(_2: usize) = 0:usize
    _2 = thread_local_pointer alloc::FAIL_AT
    store *(_2: usize) = _0
    _2 = thread_local_pointer alloc::FAIL_MODE
    store *(_2: u8) = _1
    return 0:unit
}

fn alloc::should_refuse() -> bool {
    let _0: non_null
    let _1: usize
    let _2: u8
    let _3: usize
    let _4: bool
    _0 = thread_local_pointer alloc::CALLS
    _1 = load *(_0: usize)
    _1 = add.wrapping usize _1, 1:usize
    store *(_0: usize) = _1
    _0 = thread_local_pointer alloc::FAIL_MODE
    _2 = load *(_0: u8)
    _4 = eq u8 _2, 0:u8
    cond _4 { return 0:bool } else {}
    _0 = thread_local_pointer alloc::FAIL_AT
    _3 = load *(_0: usize)
    _4 = eq u8 _2, 1:u8
    cond _4 {
        _4 = eq usize _1, _3
        return _4
    } else {}
    _4 = lt usize _1, _3
    cond _4 { return 0:bool } else { return 1:bool }
}

fn "global::extern-allocate"(_0: usize, _1: usize) -> t2 {
    term t0 = raw_pointer
    term t1 = core::alloc::AllocError
    term t2 = core::result::Result<t0, t1>
    let _2: bool
    let _3: t1
    let _4: t2
    let _5: non_null
    let _6: u32
    let _7: non_null
    let _8: usize
    _2 = call alloc::should_refuse()
    cond _2 {
        _3 = construct t1.0()
        _4 = construct t2.1(_3)
        return _4
    } else {}
    _5 = static_pointer alloc::HEAP
    _4 = call "heap::alloc::impl-Allocator-for-Heap::allocate"(_5, _0, _1)
    _6 = variant_of _4
    switch _6 {
        0 => {
            _7 = thread_local_pointer alloc::LIVE_BYTES
            _8 = load *(_7: usize)
            _8 = add.wrapping usize _8, _0
            store *(_7: usize) = _8
            return _4
        }
        otherwise => { return _4 }
    }
}

fn "global::extern-allocate_zeroed"(_0: usize, _1: usize) -> t2 {
    term t0 = raw_pointer
    term t1 = core::alloc::AllocError
    term t2 = core::result::Result<t0, t1>
    let _2: bool
    let _3: t1
    let _4: t2
    let _5: non_null
    let _6: u32
    let _7: non_null
    let _8: usize
    _2 = call alloc::should_refuse()
    cond _2 {
        _3 = construct t1.0()
        _4 = construct t2.1(_3)
        return _4
    } else {}
    _5 = static_pointer alloc::HEAP
    _4 = call "heap::alloc::impl-Allocator-for-Heap::allocate_zeroed"(_5, _0, _1)
    _6 = variant_of _4
    switch _6 {
        0 => {
            _7 = thread_local_pointer alloc::LIVE_BYTES
            _8 = load *(_7: usize)
            _8 = add.wrapping usize _8, _0
            store *(_7: usize) = _8
            return _4
        }
        otherwise => { return _4 }
    }
}

fn "global::extern-reallocate"(_0: raw_pointer, _1: usize, _2: usize, _3: usize) -> t2 {
    term t0 = raw_pointer
    term t1 = core::alloc::AllocError
    term t2 = core::result::Result<t0, t1>
    let _4: bool
    let _5: t1
    let _6: t2
    let _7: non_null
    let _8: u32
    let _9: non_null
    let _10: usize
    _4 = call alloc::should_refuse()
    cond _4 {
        _5 = construct t1.0()
        _6 = construct t2.1(_5)
        return _6
    } else {}
    _7 = static_pointer alloc::HEAP
    _6 = call "heap::alloc::impl-Allocator-for-Heap::reallocate"(_7, _0, _1, _2, _3)
    _8 = variant_of _6
    switch _8 {
        0 => {
            _9 = thread_local_pointer alloc::LIVE_BYTES
            _10 = load *(_9: usize)
            _10 = sub.wrapping usize _10, _1
            _10 = add.wrapping usize _10, _2
            store *(_9: usize) = _10
            return _6
        }
        otherwise => { return _6 }
    }
}

fn "global::extern-deallocate"(_0: raw_pointer, _1: usize, _2: usize) -> unit {
    let _3: non_null
    let _4: unit
    let _5: non_null
    let _6: usize
    _3 = static_pointer alloc::HEAP
    _4 = call "heap::alloc::impl-Allocator-for-Heap::deallocate"(_3, _0, _1, _2)
    _5 = thread_local_pointer alloc::LIVE_BYTES
    _6 = load *(_5: usize)
    _6 = sub.wrapping usize _6, _1
    store *(_5: usize) = _6
    return 0:unit
}

fn "heap::alloc::impl-Allocator-for-Heap::allocate"(_0: non_null, _1: usize, _2: usize) -> t2 {
    term t0 = raw_pointer
    term t1 = core::alloc::AllocError
    term t2 = core::result::Result<t0, t1>
    let _3: t2
    return _3
}

fn "heap::alloc::impl-Allocator-for-Heap::allocate_zeroed"(_0: non_null, _1: usize, _2: usize) -> t2 {
    term t0 = raw_pointer
    term t1 = core::alloc::AllocError
    term t2 = core::result::Result<t0, t1>
    let _3: t2
    return _3
}

fn "heap::alloc::impl-Allocator-for-Heap::reallocate"(_0: non_null, _1: raw_pointer, _2: usize, _3: usize, _4: usize) -> t2 {
    term t0 = raw_pointer
    term t1 = core::alloc::AllocError
    term t2 = core::result::Result<t0, t1>
    let _5: t2
    return _5
}

fn "heap::alloc::impl-Allocator-for-Heap::deallocate"(_0: non_null, _1: raw_pointer, _2: usize, _3: usize) -> unit {
    return 0:unit
}

fn alloc::main() -> u8 {
    term t0 = raw_pointer
    term t1 = core::alloc::AllocError
    term t2 = core::result::Result<t0, t1>
    let _0: t2
    let _1: u32
    let _2: raw_pointer
    let _3: raw_pointer
    let _4: raw_pointer
    let _5: raw_pointer
    let _6: usize
    let _7: bool
    let _8: u64
    let _9: unit

    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 0:usize
    cond _7 {} else { return 1:u8 }

    _0 = call "global::extern-allocate"(32:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 2:u8 }
    _2 = extract _0.0.0
    store *(_2: u64) = 1234605616436508552:u64
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 32:usize
    cond _7 {} else { return 3:u8 }

    _0 = call "global::extern-allocate_zeroed"(48:usize, 16:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 4:u8 }
    _3 = extract _0.0.0
    _8 = load *(_3: u64)
    _7 = eq u64 _8, 0:u64
    cond _7 {} else { return 5:u8 }
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 80:usize
    cond _7 {} else { return 6:u8 }

    _0 = call "global::extern-reallocate"(_2, 32:usize, 128:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 7:u8 }
    _2 = extract _0.0.0
    _8 = load *(_2: u64)
    _7 = eq u64 _8, 1234605616436508552:u64
    cond _7 {} else { return 8:u8 }
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 176:usize
    cond _7 {} else { return 9:u8 }

    _0 = call "global::extern-reallocate"(_2, 128:usize, 16:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 10:u8 }
    _2 = extract _0.0.0
    _8 = load *(_2: u64)
    _7 = eq u64 _8, 1234605616436508552:u64
    cond _7 {} else { return 11:u8 }
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 64:usize
    cond _7 {} else { return 12:u8 }

    _0 = call "global::extern-reallocate"(_2, 16:usize, 0:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 13:u8 }
    _2 = extract _0.0.0
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 48:usize
    cond _7 {} else { return 14:u8 }

    _0 = call "global::extern-reallocate"(_2, 0:usize, 40:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 15:u8 }
    _2 = extract _0.0.0
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 88:usize
    cond _7 {} else { return 16:u8 }

    _0 = call "global::extern-allocate"(0:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 17:u8 }
    _4 = extract _0.0.0
    _0 = call "global::extern-reallocate"(_4, 0:usize, 0:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 18:u8 }
    _4 = extract _0.0.0
    _9 = call "global::extern-deallocate"(_4, 0:usize, 8:usize)
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 88:usize
    cond _7 {} else { return 19:u8 }

    _0 = call "global::extern-allocate"(64:usize, 64:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 20:u8 }
    _5 = extract _0.0.0
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 152:usize
    cond _7 {} else { return 21:u8 }
    _0 = call "global::extern-reallocate"(_5, 64:usize, 128:usize, 64:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 22:u8 }
    _5 = extract _0.0.0
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 216:usize
    cond _7 {} else { return 23:u8 }
    _9 = call "global::extern-deallocate"(_5, 128:usize, 64:usize)
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 88:usize
    cond _7 {} else { return 24:u8 }

    _0 = call "global::extern-allocate"(4611686018427387904:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 1:u32
    cond _7 {} else { return 25:u8 }
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 88:usize
    cond _7 {} else { return 26:u8 }

    _9 = call "global::extern-deallocate"(_2, 40:usize, 8:usize)
    _9 = call "global::extern-deallocate"(_3, 48:usize, 16:usize)
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 0:usize
    cond _7 {} else { return 27:u8 }

    _9 = call alloc::set_failure(2:usize, 1:u8)
    _0 = call "global::extern-allocate"(32:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 28:u8 }
    _2 = extract _0.0.0
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 32:usize
    cond _7 {} else { return 29:u8 }

    _0 = call "global::extern-allocate"(64:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 1:u32
    cond _7 {} else { return 30:u8 }
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 32:usize
    cond _7 {} else { return 31:u8 }

    _0 = call "global::extern-allocate"(16:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 32:u8 }
    _3 = extract _0.0.0
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 48:usize
    cond _7 {} else { return 33:u8 }

    _9 = call "global::extern-deallocate"(_2, 32:usize, 8:usize)
    _9 = call "global::extern-deallocate"(_3, 16:usize, 8:usize)
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 0:usize
    cond _7 {} else { return 34:u8 }

    _9 = call alloc::set_failure(2:usize, 2:u8)
    _0 = call "global::extern-allocate"(24:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 0:u32
    cond _7 {} else { return 35:u8 }
    _2 = extract _0.0.0
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 24:usize
    cond _7 {} else { return 36:u8 }

    _0 = call "global::extern-reallocate"(_2, 24:usize, 96:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 1:u32
    cond _7 {} else { return 37:u8 }
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 24:usize
    cond _7 {} else { return 38:u8 }

    _0 = call "global::extern-allocate_zeroed"(40:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 1:u32
    cond _7 {} else { return 39:u8 }
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 24:usize
    cond _7 {} else { return 40:u8 }

    _0 = call "global::extern-allocate"(8:usize, 8:usize)
    _1 = variant_of _0
    _7 = eq u32 _1, 1:u32
    cond _7 {} else { return 41:u8 }
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 24:usize
    cond _7 {} else { return 42:u8 }

    _9 = call "global::extern-deallocate"(_2, 24:usize, 8:usize)
    _6 = call alloc::live_bytes()
    _7 = eq usize _6, 0:usize
    cond _7 {} else { return 43:u8 }

    return 0:u8
}

type core::alloc::AllocError { variant() }
type core::result::Result<t0, t1> { variant(t0) variant(t1) }
"#;

/// Exercises a custom Rattle `#[global_allocator]` (`global::extern-*`) in a hosted executable
/// across single-unit and multi-unit builds at the requested optimization level.
pub fn global_allocator(folder: &Path, level: u32) -> Result<String, String> {
    let program = rattle_ir::parse::parse(GLOBAL_ALLOCATOR)?;
    let options = NativeOptions {
        facts: Facts::ALL,
        ..NativeOptions::new(tools::host())
    };
    for count in [1, 2] {
        let count = NonZeroUsize::new(count).ok_or("no units")?;
        let units = hosted::translate_units(kit::proven(&program), "alloc::main", &options, count)?;
        let work = folder.join(format!("{count}"));
        let objects = hosted::objects(&units, &work, level, &options, count, tools::LIMIT)?;
        let runtime = hosted::save_runtime(&work)?;
        let executable = work.join("global-allocator");
        let mut clang = tools::clang(options.target())?;
        clang
            .args(["-std=c23", "-O2", "-fPIE", "-pthread"])
            .args(hosted::baseline_flags(options.target()))
            .arg(runtime);
        clang.args(objects);
        if let Some(allocator) = env::var_os("MIR2LLVM_TEST_ALLOCATOR") {
            clang.arg(allocator);
        }
        clang.args(["-lm", "-o"]).arg(&executable);
        tools::run(&mut clang)?;
        tools::run(&mut Command::new(&executable)).map_err(|it| format!("{count} units: {it}"))?;
    }
    Ok(String::new())
}
