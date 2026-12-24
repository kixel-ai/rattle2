//! Runs LLVM.

use mir2llvm::{Options, RUNTIME, Target, tools};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub use mir2llvm::tools::{clang, run_within};

/// What each command but Cargo has. The slowest takes a few seconds, and code with a mistake may never end.
pub const LIMIT: Duration = Duration::from_secs(120);

/// Runs a command, and gives what it wrote to standard output, or all of it as an error.
pub fn run(command: &mut Command) -> Result<String, String> {
    run_within(command, LIMIT)
}

/// The target that this host is.
pub fn host() -> Target {
    Target::host().expect("a host that we have a target for")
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
    let passes = tools::pipeline(level, options);
    if !passes.is_empty() {
        let output = module.with_extension("bc");
        run(&mut tools::passes(&passes, &input, &output))?;
        input = output;
    }
    let output = module.with_extension("o");
    run(&mut tools::llc(&input, level, &output))?;
    Ok(output)
}

/// Compiles the runtime.
pub fn runtime(folder: &Path, target: Target, is_sanitized: bool) -> Result<PathBuf, String> {
    let source = tools::save(folder.join("runtime.c"), RUNTIME)?;
    let output = folder.join("runtime.o");
    run(&mut tools::compile(&source, target, is_sanitized, &output))?;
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
