//! Runs `clang` and the pinned LLVM's own programs: those on `PATH`, or those of a bundle that this process chose once.

use crate::{NativeTarget, Options, Target};
use std::env::consts::EXE_SUFFIX;
use std::ffi::{OsStr, OsString};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{OnceLock, mpsc};
use std::time::Duration;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// The only major version of LLVM that the tests ran.
pub const LLVM: u32 = 23;
/// The only release of Binaryen that they did.
pub const BINARYEN: u32 = 133;

/// All that this crate and `snek` run of the two.
pub const BUNDLED: [&str; 17] = [
    "clang",
    "opt",
    "llc",
    "llvm-link",
    "llvm-ar",
    "llvm-nm",
    "llvm-readobj",
    "llvm-dlltool",
    "llvm-lto2",
    "llvm-objcopy",
    "llvm-strip",
    "dsymutil",
    "ld.lld",
    "ld64.lld",
    "lld-link",
    "wasm-ld",
    "wasm-opt",
];

/// The `clang` for any target, which this variable names where it is set. It may be another than the one on `PATH`, to which a
/// system such as Nix adds what programs for the host need.
pub const PLAIN_CLANG: &str = "MIR2LLVM_CLANG";

/// The bundle that takes the place of `PATH` in this process.
struct Bundle {
    bin: PathBuf,
    /// The caller's, after that folder.
    path: OsString,
}

static BUNDLE: OnceLock<Bundle> = OnceLock::new();

/// Runs all programs from this folder from now on, whatever is on `PATH`. A process has one bundle, as it can't change what its
/// earlier results were made with.
pub fn use_bundle(bin: &Path) -> Result<()> {
    let own = std::env::var_os("PATH").unwrap_or_default();
    let all = [bin.to_owned()]
        .into_iter()
        .chain(std::env::split_paths(&own).filter(|it| !it.as_os_str().is_empty()));
    let path = std::env::join_paths(all).map_err(|it| format!("{}: {it}", bin.display()))?;
    let bundle = BUNDLE.get_or_init(|| Bundle {
        bin: bin.to_owned(),
        path,
    });
    match bundle.bin == bin {
        true => Ok(()),
        false => Err(format!(
            "this process already uses the tools in {}",
            bundle.bin.display()
        )),
    }
}

/// One of [`BUNDLED`].
pub fn command(name: &str) -> Command {
    let Some(bundle) = BUNDLE.get() else {
        return Command::new(name);
    };
    let mut command = Command::new(program(&bundle.bin, name));
    forward(&mut command);
    command
}

/// A program of the target's SDK or of the caller, such as `cargo` and `xcrun`, which no bundle has.
pub(crate) fn foreign(program: impl AsRef<OsStr>) -> Command {
    Command::new(program)
}

/// Has a process that this one starts use the same bundle, if there is one.
pub fn forward(command: &mut Command) {
    if let Some(bundle) = BUNDLE.get() {
        command.env("PATH", &bundle.path);
        command.env(PLAIN_CLANG, program(&bundle.bin, "clang"));
    }
}

fn program(bin: &Path, name: &str) -> PathBuf {
    bin.join(format!("{name}{EXE_SUFFIX}"))
}

/// Whether this is one of [`BUNDLED`] or [`PLAIN_CLANG`] in the version that we test, in this folder or else on `PATH`. The error
/// says what is there instead.
pub fn probe(name: &str, bin: Option<&Path>) -> Result<()> {
    let is_plain = name == PLAIN_CLANG;
    let own = if is_plain { "clang" } else { name };
    let mut command = match bin {
        Some(bin) => Command::new(program(bin, own)),
        None if is_plain => plain(),
        None => Command::new(own),
    };
    // Where nobody set the variable, both are the same `clang`.
    let is_named = is_plain && bin.is_none() && std::env::var_os(PLAIN_CLANG).is_some();
    let name = if is_named { name } else { own };
    // It is the only one that says no version, and it fails without a library to write.
    let has_version = name != "llvm-dlltool";
    command.arg(if has_version { "--version" } else { "--help" });
    let output = match command.stdin(Stdio::null()).output() {
        Ok(it) => it,
        Err(it) if it.kind() == ErrorKind::NotFound => return Err(format!("{name} is missing")),
        Err(it) => return Err(format!("{name} doesn't start: {it}")),
    };
    let text = String::from_utf8_lossy(&output.stdout);
    if !has_version && text.contains(name) {
        return Ok(());
    }
    if !output.status.success() {
        return Err(format!("{name} fails with {}", output.status));
    }
    match is_supported(name, &text) {
        true => Ok(()),
        false => Err(format!(
            "{name} is another version: {}",
            text.lines()
                .find(|it| it.contains("version") || it.contains("LLD"))
                .unwrap_or(text.trim())
                .trim()
        )),
    }
}

/// Whether what a program says of itself is the version that we test.
pub fn is_supported(name: &str, says: &str) -> bool {
    if name == "wasm-opt" {
        let version = format!("wasm-opt version {BINARYEN}");
        // The official Windows build includes the release tag after the version.
        let tagged = format!("{version} (version_{BINARYEN})");
        return [version, tagged].iter().any(|it| it == says.trim());
    }
    // Apple counts its own versions.
    let major = says.split_whitespace().find_map(|word| {
        let (major, _) = word.trim_start_matches(['v', 'V']).split_once('.')?;
        major.parse::<u32>().ok()
    });
    major == Some(LLVM) && !says.contains("Apple")
}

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
            // Of Cargo's own messages, only what rustc says in one is for people.
            stdout
                .lines()
                .map(|it| match it.starts_with('{') {
                    true => rendered(it),
                    false => format!("{it}\n"),
                })
                .collect::<String>(),
        )),
    }
}

/// What a line of Cargo's JSON has for people to read, if anything.
fn rendered(message: &str) -> String {
    let message: serde_json::Value = serde_json::from_str(message).unwrap_or_default();
    let text = message["message"]["rendered"].as_str();
    text.unwrap_or_default().to_owned()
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
pub fn clang(target: NativeTarget) -> Result<Command> {
    if NativeTarget::host() != Some(target) {
        return Ok(plain_clang(target));
    }
    let mut clang = command("clang");
    // One on `PATH` finds that by itself: Apple's asks `xcrun`, and Nix's has its own.
    if target.is_apple() && BUNDLE.get().is_some() {
        static SDK: OnceLock<Result<Option<OsString>>> = OnceLock::new();
        let sdk = SDK.get_or_init(|| {
            sdk_root(
                std::env::var_os("SDKROOT"),
                Command::new("xcrun").arg("--show-sdk-path"),
            )
        });
        if let Some(sdk) = sdk.clone()? {
            clang.env("SDKROOT", sdk);
        }
    }
    Ok(clang)
}

/// The SDK that this command finds, unless the caller has set one.
fn sdk_root(own: Option<OsString>, xcrun: &mut Command) -> Result<Option<OsString>> {
    if own.is_some_and(|it| !it.is_empty()) {
        return Ok(None);
    }
    let found = run_within(xcrun, Duration::from_secs(60)).and_then(|it| {
        let path = it.trim();
        match Path::new(path).is_dir() {
            true => Ok(path.into()),
            false => Err(format!("there is no SDK in `{path}`")),
        }
    });
    found.map(Some).map_err(|it| {
        format!("a program for macOS needs Apple's Command Line Tools: run `xcode-select --install`\n{it}")
    })
}

/// `clang` for a target, with only the headers that come with it.
pub fn plain_clang(target: impl Into<Target>) -> Command {
    let mut clang = bare_clang(target.into());
    clang.arg("-ffreestanding");
    clang
}

/// The same, but `clang` may know what C's library does.
fn bare_clang(target: Target) -> Command {
    let mut clang = match BUNDLE.get() {
        Some(_) => command("clang"),
        None => plain(),
    };
    // Some systems' protector of the stack takes more names of them, which no library here may.
    clang.args(["-target", target.triple(), "-fno-stack-protector"]);
    if target
        .native()
        .is_some_and(|it| it.is_arm() && !it.is_apple() && !it.is_windows())
    {
        // Or it calls a library of its own for each atomic.
        clang.arg("-mno-outline-atomics");
    }
    clang.env_remove("SDKROOT");
    clang
}

/// The one that a caller's environment has.
fn plain() -> Command {
    Command::new(std::env::var_os(PLAIN_CLANG).unwrap_or("clang".into()))
}

/// Identifies the compiler that produced a cached runtime artifact.
pub(crate) fn clang_identity(target: Target, limit: Duration) -> Result<String> {
    let mut clang = bare_clang(target);
    clang.arg("--version");
    run_within(&mut clang, limit)
}

/// `opt` with these passes, from one file to another.
pub fn passes(names: &str, from: &Path, to: &Path) -> Command {
    let mut opt = command("opt");
    opt.arg(format!("-passes={names}"))
        .arg(from)
        .arg("-o")
        .arg(to);
    opt
}

/// Converts already-verified textual IR into bitcode without running an
/// optimization pipeline. The caller chooses any later `opt` pipeline.
pub fn bitcode(from: &Path, to: &Path) -> Command {
    let mut opt = command("opt");
    opt.arg(from).arg("-o").arg(to);
    opt
}

/// `opt` with a module summary, for a bitcode file that will enter ThinLTO.
/// The summary is part of the pre-link artifact and is required for the
/// linker to build an index instead of treating the input as regular LTO.
pub fn thinlto_passes(names: &str, from: &Path, to: &Path) -> Command {
    let pipeline = names.strip_prefix("default<").map_or_else(
        || names.to_owned(),
        |rest| format!("thinlto-pre-link<{rest}"),
    );
    let mut command = command("opt");
    command
        .arg(format!("-passes={pipeline}"))
        .arg(from)
        .arg("-module-summary")
        .arg("-o")
        .arg(to);
    command
}

/// Refuses a level that LLVM doesn't have, which it would only say in the middle of a build.
pub(crate) fn check_level(level: u32) -> Result<()> {
    match level <= 3 {
        true => Ok(()),
        false => Err(format!(
            "LLVM optimizes at a level from 0 to 3, and not {level}"
        )),
    }
}

/// What runs over each module of ours: LLVM's own passes at this level, and AddressSanitizer's if the options want it.
pub fn pipeline(level: u32, options: impl Into<Options>) -> String {
    let mut passes = Vec::new();
    if level > 0 {
        passes.push(format!("default<O{level}>"));
    }
    if options.into().is_sanitized() {
        passes.push("asan".into());
    }
    passes.join(",")
}

/// What an object becomes a part of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Image {
    Library,
    Executable,
}

impl Image {
    /// Only a program with an entry is an executable.
    pub fn of(main: Option<&str>) -> Self {
        match main {
            Some(_) => Image::Executable,
            None => Image::Library,
        }
    }
}

/// `llc`, which makes a position-independent object of a module: for a library, unless the module says that it is for an executable.
pub fn llc(module: &Path, level: u32, object: &Path) -> Command {
    let mut llc = command("llc");
    llc.arg(format!("-O{level}"));
    llc.args(["-filetype=obj", "-relocation-model=pic"]);
    llc.arg(module).arg("-o").arg(object);
    llc
}

/// `clang` for the C that is part of a library, to an object, or to bitcode with `-emit-llvm`. Sanitized C stops where
/// UndefinedBehaviorSanitizer or AddressSanitizer finds something.
pub fn compile(source: &Path, target: NativeTarget, is_sanitized: bool, output: &Path) -> Command {
    let mut clang = plain_clang(target);
    clang.arg("-c");
    with_flags(clang, source, target, is_sanitized, output)
}

/// `clang` for the runtime, to IR as text. It knows C's library, but for these functions, of which it takes nothing for granted.
/// `-ffreestanding` would have it forget their names, wherever it stands.
pub(crate) fn compile_runtime(
    source: &Path,
    target: NativeTarget,
    is_sanitized: bool,
    image: Image,
    opaque: &[&str],
    output: &Path,
) -> Command {
    let mut clang = bare_clang(target.into());
    // Nothing of this host's headers may be in it.
    clang.args(["-nostdlibinc", "-S", "-emit-llvm"]);
    clang.args(opaque.iter().map(|it| format!("-fno-builtin-{it}")));
    let mut clang = with_flags(clang, source, target, is_sanitized, output);
    if image == Image::Executable {
        // The last of these counts.
        clang.arg("-fPIE");
    }
    clang
}

fn with_flags(
    mut clang: Command,
    source: &Path,
    target: NativeTarget,
    is_sanitized: bool,
    output: &Path,
) -> Command {
    clang.args(["-std=c23", "-O2", "-Wall", "-Wextra", "-Werror"]);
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
    let name = match NativeTarget::host() {
        Some(NativeTarget::LinuxX64) => "libclang_rt.asan-x86_64.so",
        Some(NativeTarget::LinuxArm64) => "libclang_rt.asan-aarch64.so",
        _ => "libclang_rt.asan_osx_dynamic.dylib",
    };
    let path = run_within(
        command("clang").arg(format!("-print-file-name={name}")),
        Duration::from_secs(60),
    )?;
    let path = path.trim();
    match Path::new(path).is_absolute() {
        true => Ok(path.into()),
        false if BUNDLE.get().is_some() => Err(format!(
            "the downloaded LLVM has no sanitizers, such as {name}; put a whole LLVM {LLVM} on PATH"
        )),
        false => Err(format!("clang has no {name}")),
    }
}

/// Writes a file, or says which one it can't write.
pub fn save(path: PathBuf, text: &str) -> Result<PathBuf> {
    std::fs::write(&path, text).map_err(|it| format!("{}: {it}", path.display()))?;
    Ok(path)
}
