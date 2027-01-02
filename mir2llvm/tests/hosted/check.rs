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
        let Some(mnemonic) = rest.split_whitespace().next() else {
            continue;
        };
        let forbidden = if target.is_arm() {
            mnemonic == "<unknown>"
                || matches!(mnemonic, "umax" | "umin" | "smax" | "smin")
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
