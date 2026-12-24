//! Runs LLVM.

use mir2llvm::{Options, RUNTIME, Target};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs a command, and gives what it wrote to standard output, or all of it as an error.
pub fn run(command: &mut Command) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|it| format!("can't run {command:?}: {it}"))?;
    let text = |it: &[u8]| String::from_utf8_lossy(it).into_owned();
    match output.status.success() {
        true => Ok(text(&output.stdout)),
        false => Err(format!(
            "{command:?}: {}\n{}{}",
            output.status,
            // Cargo's own messages say nothing to people.
            text(&output.stdout)
                .lines()
                .filter(|it| !it.starts_with('{'))
                .fold(String::new(), |all, it| all + it + "\n"),
            text(&output.stderr)
        )),
    }
}

/// The target that this host is.
pub fn host() -> Target {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Target::LinuxX64,
        ("linux", "aarch64") => Target::LinuxArm64,
        ("macos", "x86_64") => Target::MacX64,
        ("macos", "aarch64") => Target::MacArm64,
        it => panic!("no target for {it:?}"),
    }
}

/// `clang` for a target. The host's own knows its C library, which our runtime doesn't include, and any other is without Nix's
/// options for the host, and its SDK.
pub fn clang(target: Target) -> Command {
    if target == host() {
        return Command::new("clang");
    }
    let plain = std::env::var_os("MIR2LLVM_CLANG").unwrap_or("clang".into());
    let mut clang = Command::new(plain);
    clang.args(["-target", target.triple(), "-ffreestanding"]);
    clang.env_remove("SDKROOT");
    clang
}

/// What `clang` says that a target's data layout is.
pub fn data_layout(target: Target, folder: &Path) -> Result<String, String> {
    let source = folder.join("empty.c");
    std::fs::write(&source, "").map_err(|it| it.to_string())?;
    let mut clang = clang(target);
    let text = run(clang.args(["-S", "-emit-llvm", "-o", "-"]).arg(&source))?;
    let line = text
        .lines()
        .find_map(|it| it.strip_prefix("target datalayout = "));
    Ok(line
        .ok_or("a module without a data layout")?
        .trim_matches('"')
        .into())
}

/// Makes an object of a module. At level 0 no pass of `opt` runs but what the options need.
pub fn object(module: &Path, level: u32, options: &Options) -> Result<PathBuf, String> {
    let mut input = module.to_path_buf();
    let mut passes = Vec::new();
    if level > 0 {
        passes.push(format!("default<O{level}>"));
    }
    if options.is_sanitized {
        passes.push("asan".into());
    }
    if !passes.is_empty() {
        let output = module.with_extension("bc");
        let mut opt = Command::new("opt");
        opt.arg(format!("-passes={}", passes.join(",")));
        run(opt.arg(&input).arg("-o").arg(&output))?;
        input = output;
    }
    let output = module.with_extension("o");
    let mut llc = Command::new("llc");
    llc.arg(format!("-O{level}"));
    llc.args(["-filetype=obj", "-relocation-model=pic"]);
    run(llc.arg(&input).arg("-o").arg(&output))?;
    Ok(output)
}

/// Compiles the runtime. With `is_sanitized` it stops where UndefinedBehaviorSanitizer or AddressSanitizer finds something.
pub fn runtime(folder: &Path, target: Target, is_sanitized: bool) -> Result<PathBuf, String> {
    let source = folder.join("runtime.c");
    std::fs::write(&source, RUNTIME).map_err(|it| it.to_string())?;
    let output = folder.join("runtime.o");
    let mut clang = clang(target);
    clang.args(["-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-c"]);
    if !target.triple().contains("windows") {
        clang.arg("-fPIC");
    }
    if is_sanitized {
        clang.args(["-fsanitize=address,undefined", "-fsanitize-trap=undefined"]);
    }
    run(clang.arg(&source).arg("-o").arg(&output))?;
    Ok(output)
}

/// AddressSanitizer's own library, which has to be there before any other.
pub fn address_sanitizer() -> Result<String, String> {
    let name = match host() {
        Target::LinuxX64 => "libclang_rt.asan-x86_64.so",
        Target::LinuxArm64 => "libclang_rt.asan-aarch64.so",
        _ => "libclang_rt.asan_osx_dynamic.dylib",
    };
    let path = run(Command::new("clang").arg(format!("-print-file-name={name}")))?;
    let path = path.trim();
    match Path::new(path).is_absolute() {
        true => Ok(path.into()),
        false => Err(format!("clang has no {name}")),
    }
}

pub const LIBRARY: &str = if cfg!(target_os = "macos") {
    "libours.dylib"
} else {
    "libours.so"
};

/// Links a library for the replays.
pub fn link(folder: &Path, objects: &[PathBuf], options: &Options) -> Result<(), String> {
    let mut clang = clang(host());
    clang
        .arg("-shared")
        .args(objects)
        .arg("-o")
        .arg(folder.join(LIBRARY));
    // For `ceil` and the like, where the processor has no instruction.
    clang.arg("-lm");
    if cfg!(target_os = "macos") {
        clang.arg("-Wl,-install_name,@rpath/libours.dylib");
    }
    if options.is_sanitized {
        clang.args(["-fsanitize=address", "-shared-libasan"]);
    }
    run(&mut clang).map(|_| ())
}
