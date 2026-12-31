//! What a library takes from each system, and how it is linked there.
//!
//! A linker wants no more of a system than the names that its libraries have, so these lists stand in for each SDK. A library is so the
//! same from whichever host it is made on, has nothing of that host in it, and calls nothing that isn't on a list.

use crate::tools::{self, llc, run_within, save};
use crate::{NativeOptions, NativeTarget};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

/// What memory pages have at most on the Android devices of a target. Google Play refuses a library whose parts share one.
const ANDROID_PAGE: u32 = 16 << 10;

/// A library of a system's, by what programs call it there, and names that it has.
pub type Part = (&'static str, &'static [&'static str]);

/// What the runtime calls, and LLVM for a copy or a comparison, but on Windows.
const UNIX: &[&str] = &[
    "abort",
    "calloc",
    "free",
    "malloc",
    "memcmp",
    "memcpy",
    "memmove",
    "memset",
    "posix_memalign",
    "realloc",
    "sched_yield",
    "write",
];
/// What LLVM calls for an operator that a processor has no instruction for. `roundeven` is in the proven wide helper crate, as not each system has it.
const MATH: &[&str] = &[
    "ceil", "ceilf", "floor", "floorf", "fma", "fmaf", "fmod", "fmodf", "round", "roundf", "trunc",
    "truncf",
];

impl NativeTarget {
    /// The system's libraries, and what ours may take of them.
    pub fn system(self) -> &'static [Part] {
        match self {
            NativeTarget::LinuxArm64 => &[
                ("libc.so.6", UNIX),
                ("libc.so.6", &["bcmp", "syscall"]),
                ("libm.so.6", MATH),
            ],
            NativeTarget::LinuxX64 => &[
                ("libc.so.6", UNIX),
                ("libc.so.6", &["bcmp", "syscall"]),
                ("libm.so.6", MATH),
                // For a thread-local, which needs no function on ARM64.
                ("ld-linux-x86-64.so.2", &["__tls_get_addr"]),
            ],
            NativeTarget::AndroidX64 | NativeTarget::AndroidArm64 => &[
                ("libc.so", UNIX),
                ("libc.so", &["syscall"]),
                ("libm.so", MATH),
            ],
            NativeTarget::MacX64 => &[
                (APPLE, UNIX),
                (APPLE, MATH),
                (APPLE, APPLE_ONLY),
                (APPLE, &["__bzero"]),
            ],
            NativeTarget::MacArm64 | NativeTarget::IosArm64 | NativeTarget::IosSimulatorArm64 => {
                &[(APPLE, UNIX), (APPLE, MATH), (APPLE, APPLE_ONLY)]
            }
            // There is none, and `wasm32.c` has all that a module needs.
            // The C library that Windows itself has. Visual Studio's own programs take `memcpy` and its like from another one, which has
            // to be installed.
            NativeTarget::WindowsX64 | NativeTarget::WindowsArm64 => &[
                (
                    "ucrtbase.dll",
                    &[
                        "_aligned_free",
                        "_aligned_malloc",
                        "_write",
                        "abort",
                        "calloc",
                        "free",
                        "malloc",
                        "memcmp",
                        "memcpy",
                        "memmove",
                        "memset",
                        "realloc",
                    ],
                ),
                ("ucrtbase.dll", MATH),
                (
                    "api-ms-win-core-synch-l1-2-0.dll",
                    &["WaitOnAddress", "WakeByAddressAll", "WakeByAddressSingle"],
                ),
                ("kernel32.dll", &["SwitchToThread"]),
            ],
        }
    }
}

const APPLE: &str = "/usr/lib/libSystem.B.dylib";
const APPLE_ONLY: &[&str] = &[
    // For a thread-local.
    "_tlv_bootstrap",
    "bzero",
    "memset_pattern16",
    "memset_pattern4",
    "memset_pattern8",
    "dispatch_release",
    "dispatch_semaphore_create",
    "dispatch_semaphore_signal",
    "dispatch_semaphore_wait",
    "dispatch_time",
    "os_unfair_lock_lock",
    "os_unfair_lock_unlock",
    "os_sync_wait_on_address",
    "os_sync_wait_on_address_with_timeout",
    "os_sync_wake_by_address_all",
    "os_sync_wake_by_address_any",
];

/// The linker for a target.
pub fn linker(options: &NativeOptions) -> Command {
    let target = options.target();
    match target {
        _ if target.is_apple() => {
            let mut linker = tools::command("ld64.lld");
            let arch = if target.is_arm() { "arm64" } else { "x86_64" };
            let (platform, version) = target.apple_version();
            linker.args(["-arch", arch, "-platform_version", platform]);
            linker.args([version, version]);
            // As on macOS 13+, avoid lazy stubs that need dyld_stub_binder.
            linker.arg("-fixup_chains");
            linker
        }
        _ if target.is_windows() => {
            let mut linker = tools::command("lld-link");
            let machine = if target.is_arm() { "arm64" } else { "x64" };
            // The same input gives the same file, without the time in it.
            linker.args(["/nologo", "/nodefaultlib", "/brepro"]);
            linker.arg(format!("/machine:{machine}"));
            linker
        }
        _ => {
            let mut linker = tools::command("ld.lld");
            linker.arg("--as-needed");
            if target.is_android() {
                linker.arg(format!("-zmax-page-size={ANDROID_PAGE}"));
            }
            linker
        }
    }
}

/// Writes what stands in for a DLL to this folder, and gives the file for the linker. Each line of `names` is one that it has, with
/// ` DATA` after a variable's.
pub fn import_library(
    target: NativeTarget,
    file: &str,
    names: &str,
    work: &Path,
    limit: Duration,
) -> Result<PathBuf> {
    let text = format!("LIBRARY \"{file}\"\nEXPORTS\n{names}\n");
    let list = save(work.join(file).with_extension("def"), &text)?;
    let output = work.join(file).with_extension("lib");
    let machine = if target.is_arm() {
        "arm64"
    } else {
        "i386:x86-64"
    };
    let mut tool = tools::command("llvm-dlltool");
    tool.args(["-m", machine, "-d"]).arg(&list);
    run_within(tool.arg("-l").arg(&output), limit)?;
    Ok(output)
}

/// Writes what stands in for the libraries of a system to this folder, and gives the files for its linker.
pub fn stand_ins(
    target: NativeTarget,
    parts: &[Part],
    work: &Path,
    limit: Duration,
) -> Result<Vec<PathBuf>> {
    let files: BTreeSet<&str> = parts.iter().map(|it| it.0).collect();
    let mut written = Vec::new();
    for file in files {
        let own = parts.iter().filter(|it| it.0 == file);
        let names: Vec<&str> = own.flat_map(|it| it.1).copied().collect();
        let stem = file.rsplit('/').next().unwrap_or(file);
        written.push(match target {
            _ if target.is_apple() => {
                let symbols: Vec<String> = names.iter().map(|it| format!("_{it}")).collect();
                let arch = if target.is_arm() { "arm64" } else { "x86_64" };
                let text = format!(
                    "--- !tapi-tbd\ntbd-version: 4\ntargets: [ {arch}-{} ]\ninstall-name: '{file}'\nexports:\n  \
                     - targets: [ {arch}-{0} ]\n    symbols: [ {} ]\n...\n",
                    target.apple_version().0,
                    symbols.join(", ")
                );
                save(work.join(stem).with_extension("tbd"), &text)?
            }
            _ if target.is_windows() => {
                import_library(target, file, &names.join("\n"), work, limit)?
            }
            _ => {
                let all = names
                    .iter()
                    .map(|it| format!("define void @{it}() {{\n  ret void\n}}\n"));
                let text = format!(
                    "target triple = \"{}\"\n{}",
                    target.triple(),
                    all.collect::<String>()
                );
                let module = save(work.join(format!("{stem}.ll")), &text)?;
                let object = work.join(format!("{stem}.o"));
                run_within(&mut llc(&module, 0, &object), limit)?;
                // It can't have the name that programs call it by, as another folder is for the results.
                let output = work.join(format!("{stem}.stub"));
                let mut linker = tools::command("ld.lld");
                linker.args(["-shared", "-soname", file]).arg(&object);
                run_within(linker.arg("-o").arg(&output), limit)?;
                output
            }
        });
    }
    Ok(written)
}
