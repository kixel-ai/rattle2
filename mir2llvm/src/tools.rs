//! Runs `clang` and the pinned LLVM's own programs.

use crate::{Options, Target};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

/// Runs a command, and gives what it wrote to standard output, or all of it as an error. It is stopped after this time.
pub fn run_within(command: &mut Command, limit: Duration) -> Result<String> {
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|it| format!("can't run {command:?}: {it}"))?;
    let (sender, receiver) = mpsc::channel();
    let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
    let errors = std::thread::spawn(move || read(stderr));
    std::thread::spawn(move || {
        let output = read(stdout);
        // Nobody listens any more if it took too long.
        let _ = sender.send((output, errors.join().unwrap_or_default()));
    });
    let Ok((stdout, stderr)) = receiver.recv_timeout(limit) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("{command:?}: it hangs, after {limit:?}"));
    };
    let status = child.wait().map_err(|it| format!("{command:?}: {it}"))?;
    match status.success() {
        true => Ok(stdout),
        false => Err(format!(
            "{command:?}: {status}\n{}{stderr}",
            // Cargo's own messages say nothing to people.
            stdout
                .lines()
                .filter(|it| !it.starts_with('{'))
                .fold(String::new(), |all, it| all + it + "\n"),
        )),
    }
}

/// All that a pipe gives, until each process that has its other end is gone.
fn read(pipe: Option<impl Read>) -> String {
    let mut bytes = Vec::new();
    if let Some(mut pipe) = pipe {
        let _ = pipe.read_to_end(&mut bytes);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// `clang` for a target. The host's own knows its C library, which our runtime doesn't include, and any other is without Nix's
/// options for the host, and its SDK.
pub fn clang(target: Target) -> Command {
    if Target::host() == Some(target) {
        return Command::new("clang");
    }
    plain_clang(target)
}

/// `clang` for a target, with only the headers that come with it.
pub fn plain_clang(target: Target) -> Command {
    let plain = std::env::var_os("MIR2LLVM_CLANG").unwrap_or("clang".into());
    let mut clang = Command::new(plain);
    // Some systems' protector of the stack takes more names of them, which no library here may.
    let options = ["-ffreestanding", "-fno-stack-protector"];
    clang.args(["-target", target.triple()]).args(options);
    if target.is_arm() && !target.is_apple() && !target.is_windows() {
        // Or it calls a library of its own for each atomic.
        clang.arg("-mno-outline-atomics");
    }
    clang.env_remove("SDKROOT");
    clang
}

/// `opt` with these passes, from one file to another.
pub fn passes(names: &str, from: &Path, to: &Path) -> Command {
    let mut opt = Command::new("opt");
    opt.arg(format!("-passes={names}"))
        .arg(from)
        .arg("-o")
        .arg(to);
    opt
}

/// What runs over each module of ours: LLVM's own passes at this level, and AddressSanitizer's if the options want it.
pub fn pipeline(level: u32, options: &Options) -> String {
    let mut passes = Vec::new();
    if level > 0 {
        passes.push(format!("default<O{level}>"));
    }
    if options.is_sanitized {
        passes.push("asan".into());
    }
    passes.join(",")
}

/// `llc`, which makes an object of a module for a library.
pub fn llc(module: &Path, level: u32, object: &Path) -> Command {
    let mut llc = Command::new("llc");
    llc.arg(format!("-O{level}"));
    llc.args(["-filetype=obj", "-relocation-model=pic"]);
    llc.arg(module).arg("-o").arg(object);
    llc
}

/// `clang` for the C that is part of a library. Sanitized C stops where UndefinedBehaviorSanitizer or AddressSanitizer finds
/// something.
pub fn compile(source: &Path, target: Target, is_sanitized: bool, output: &Path) -> Command {
    let mut clang = plain_clang(target);
    clang.args(["-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-c"]);
    if !target.is_windows() {
        clang.arg("-fPIC");
    }
    if is_sanitized {
        clang.args(["-fsanitize=address,undefined", "-fsanitize-trap=undefined"]);
    }
    clang.arg(source).arg("-o").arg(output);
    clang
}

/// AddressSanitizer's own library, which has to be there before any other.
pub fn address_sanitizer() -> Result<String> {
    let name = match Target::host() {
        Some(Target::LinuxX64) => "libclang_rt.asan-x86_64.so",
        Some(Target::LinuxArm64) => "libclang_rt.asan-aarch64.so",
        _ => "libclang_rt.asan_osx_dynamic.dylib",
    };
    let path = run_within(
        Command::new("clang").arg(format!("-print-file-name={name}")),
        Duration::from_secs(60),
    )?;
    let path = path.trim();
    match Path::new(path).is_absolute() {
        true => Ok(path.into()),
        false => Err(format!("clang has no {name}")),
    }
}

/// Writes a file, or says which one it can't write.
pub fn save(path: PathBuf, text: &str) -> Result<PathBuf> {
    std::fs::write(&path, text).map_err(|it| format!("{}: {it}", path.display()))?;
    Ok(path)
}
