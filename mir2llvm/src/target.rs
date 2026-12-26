//! The targets that a module can be for. Each has 64 bits, as Rattle proves its library for no other.

use crate::{Module, Options, Request, translate};
use rattle_ir::pkg::Package;

/// The x86-64 processors of LLVM's without `ssse3`, which no new one lacks. What `llc -mcpu=help` lists and this doesn't has it, or can't
/// run 64 bits.
const WITHOUT_SSSE3: [&str; 12] = [
    "amdfam10",
    "athlon-fx",
    "athlon64",
    "athlon64-sse3",
    "barcelona",
    "generic",
    "k8",
    "k8-sse3",
    "nocona",
    "opteron",
    "opteron-sse3",
    "x86-64",
];

/// Whether LLVM takes a processor with this feature to have `ssse3` too.
fn brings_ssse3(feature: &str) -> bool {
    let others = [
        "ssse3",
        "sse4.1",
        "sse4.2",
        "f16c",
        "fma",
        "fma4",
        "sha512",
        "sm3",
        "sm4",
        "vaes",
        "vpclmulqdq",
        "xop",
    ];
    feature.starts_with("avx") || others.contains(&feature)
}

impl Options {
    /// Whether code may have x86-64's `pshufb`. As in LLVM, the last feature that says something of it counts, and what `ssse3` needs
    /// takes it away.
    pub(crate) fn has_ssse3(&self) -> bool {
        if self.target.is_arm() {
            return false;
        }
        let of_cpu = !self.cpu.is_empty() && !WITHOUT_SSSE3.contains(&self.cpu.as_str());
        self.features.split(',').fold(of_cpu, |has, it| {
            match (it.strip_prefix('+'), it.strip_prefix('-')) {
                (Some(it), _) => has || brings_ssse3(it),
                (_, Some("sse" | "sse2" | "sse3" | "ssse3")) => false,
                _ => has,
            }
        })
    }

    /// Refuses what LLVM would only warn of, or take for another attribute.
    pub(crate) fn check(&self) -> Result<(), String> {
        let is_name = |it: &str| {
            let is_part = |it: char| it.is_ascii_alphanumeric() || "-_.".contains(it);
            !it.is_empty() && it.chars().all(is_part)
        };
        if !self.cpu.is_empty() && !is_name(&self.cpu) {
            return Err(format!("no processor is called `{}`", self.cpu));
        }
        let features = self.features.split(',');
        for it in features.filter(|_| !self.features.is_empty()) {
            if !it.strip_prefix(['+', '-']).is_some_and(is_name) {
                return Err(format!("a feature is `+NAME` or `-NAME`, and not `{it}`"));
            }
        }
        Ok(())
    }
}

/// An operating system and a processor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    #[default]
    LinuxX64,
    LinuxArm64,
    MacX64,
    MacArm64,
    IosArm64,
    IosSimulatorArm64,
    AndroidX64,
    AndroidArm64,
    WindowsX64,
    WindowsArm64,
}

impl Target {
    pub const ALL: [Target; 10] = [
        Target::LinuxX64,
        Target::LinuxArm64,
        Target::MacX64,
        Target::MacArm64,
        Target::IosArm64,
        Target::IosSimulatorArm64,
        Target::AndroidX64,
        Target::AndroidArm64,
        Target::WindowsX64,
        Target::WindowsArm64,
    ];

    /// What a command line calls it.
    pub fn name(self) -> &'static str {
        match self {
            Target::LinuxX64 => "linux-x64",
            Target::LinuxArm64 => "linux-arm64",
            Target::MacX64 => "mac-x64",
            Target::MacArm64 => "mac-arm64",
            Target::IosArm64 => "ios-arm64",
            Target::IosSimulatorArm64 => "ios-simulator-arm64",
            Target::AndroidX64 => "android-x64",
            Target::AndroidArm64 => "android-arm64",
            Target::WindowsX64 => "windows-x64",
            Target::WindowsArm64 => "windows-arm64",
        }
    }

    /// The one with this name.
    pub fn named(name: &str) -> Result<Target, String> {
        let mut all = Target::ALL.into_iter();
        all.find(|it| it.name() == name).ok_or_else(|| {
            let names = Target::ALL.map(Target::name).join(", ");
            format!("there is no target `{name}`, but {names}")
        })
    }

    /// The one that this program runs on, if there is one.
    pub fn host() -> Option<Target> {
        Some(match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => Target::LinuxX64,
            ("linux", "aarch64") => Target::LinuxArm64,
            ("macos", "x86_64") => Target::MacX64,
            ("macos", "aarch64") => Target::MacArm64,
            _ => return None,
        })
    }

    /// What LLVM calls it.
    pub fn triple(self) -> &'static str {
        match self {
            Target::LinuxX64 => "x86_64-unknown-linux-gnu",
            Target::LinuxArm64 => "aarch64-unknown-linux-gnu",
            // The oldest systems that moq's Swift package supports.
            Target::MacX64 => "x86_64-apple-macosx12.3.0",
            Target::MacArm64 => "arm64-apple-macosx12.3.0",
            Target::IosArm64 => "arm64-apple-ios16.0.0",
            Target::IosSimulatorArm64 => "arm64-apple-ios16.0.0-simulator",
            Target::AndroidX64 => "x86_64-unknown-linux-android24",
            Target::AndroidArm64 => "aarch64-unknown-linux-android24",
            Target::WindowsX64 => "x86_64-pc-windows-msvc",
            Target::WindowsArm64 => "aarch64-pc-windows-msvc",
        }
    }

    /// LLVM's data layout for it, as `clang` writes it.
    pub fn data_layout(self) -> &'static str {
        match self {
            Target::LinuxX64 | Target::AndroidX64 => {
                "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
            }
            Target::MacX64 => {
                "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
            }
            Target::WindowsX64 => {
                "e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
            }
            Target::LinuxArm64 | Target::AndroidArm64 => {
                "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
            }
            Target::MacArm64 | Target::IosArm64 | Target::IosSimulatorArm64 => {
                "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32"
            }
            Target::WindowsArm64 => {
                "e-m:w-p270:32:32-p271:32:32-p272:64:64-p:64:64-i32:32-i64:64-i128:128-n32:64-S128-Fn32"
            }
        }
    }

    pub fn is_arm(self) -> bool {
        match self {
            Target::LinuxArm64
            | Target::MacArm64
            | Target::IosArm64
            | Target::IosSimulatorArm64
            | Target::AndroidArm64
            | Target::WindowsArm64 => true,
            Target::LinuxX64 | Target::MacX64 | Target::AndroidX64 | Target::WindowsX64 => false,
        }
    }

    pub fn is_apple(self) -> bool {
        self.triple().contains("-apple-")
    }

    pub fn is_android(self) -> bool {
        self.triple().contains("-android")
    }

    pub fn is_windows(self) -> bool {
        self.triple().contains("-windows-")
    }

    /// The attributes by which a system can go up the stack from any instruction of a function, as `clang` has them. Apple's own
    /// `backtrace` goes by frame pointers, and its crash reports and all other systems by the tables.
    pub fn traceable(self) -> &'static str {
        match (self.is_apple(), self.is_arm()) {
            (false, _) => " uwtable",
            (true, true) => " uwtable \"frame-pointer\"=\"non-leaf\"",
            (true, false) => " uwtable \"frame-pointer\"=\"all\"",
        }
    }

    /// What Apple's linkers call the system, and the oldest version of it that has all that the runtime calls.
    pub fn apple_version(self) -> (&'static str, &'static str) {
        match self {
            Target::IosArm64 => ("ios", "16.0"),
            Target::IosSimulatorArm64 => ("ios-simulator", "16.0"),
            _ => ("macos", "12.3"),
        }
    }
}

/// Translates the proven arithmetic helpers that LLVM calls for wide operations.
/// Their public wrappers are renamed to the ABI symbols LLVM emits. Library
/// internalization makes them hidden when they are linked into a caller.
#[doc(hidden)]
pub fn wide(options: &Options) -> Result<Module, String> {
    let package = Package::read(include_bytes!("mir2llvm_wide.rpkg.json"))?;
    let exports = [
        "mir2llvm_wide::__udivti3",
        "mir2llvm_wide::__umodti3",
        "mir2llvm_wide::__divti3",
        "mir2llvm_wide::__modti3",
        "mir2llvm_wide::__floatuntidf",
        "mir2llvm_wide::__floatuntisf",
        "mir2llvm_wide::__floattidf",
        "mir2llvm_wide::__floattisf",
        "mir2llvm_wide::roundeven",
        "mir2llvm_wide::roundevenf",
    ]
    .map(String::from);
    let request = Request {
        exports: &exports,
        interface: Some(&package.interface),
        ..Request::default()
    };
    let mut module = translate(&package.program, &request, options)?;
    for name in [
        "__udivti3",
        "__umodti3",
        "__divti3",
        "__modti3",
        "__floatuntidf",
        "__floatuntisf",
        "__floattidf",
        "__floattisf",
        "roundeven",
        "roundevenf",
    ] {
        let from = format!("@mir2llvm_wide_{name}");
        let to = format!("@{name}");
        module.text = module.text.replace(&from, &to);
    }
    // Rattle's C ABI uses pointer returns for values wider than 64 bits. LLVM's
    // builtins use the native i128 calling convention, so expose thin wrappers
    // with that exact ABI and keep the generated C-ABI wrappers out of the way.
    let windows_x64 = options.target == Target::WindowsX64;
    let wrapper_linkage = if options.target.is_windows() {
        "hidden"
    } else {
        "linkonce_odr hidden"
    };
    let wide = [
        ("__udivti3", "i128", "i128, i128"),
        ("__umodti3", "i128", "i128, i128"),
        ("__divti3", "i128", "i128, i128"),
        ("__modti3", "i128", "i128, i128"),
        ("__floatuntidf", "double", "i128"),
        ("__floatuntisf", "float", "i128"),
        ("__floattidf", "double", "i128"),
        ("__floattisf", "float", "i128"),
    ];
    for (name, result, arguments) in wide {
        let marker = format!("; mir2llvm_wide::{name}");
        let start = module
            .text
            .find(&marker)
            .ok_or_else(|| format!("wide helper {name} is missing"))?;
        let define = module.text[start..]
            .lines()
            .find(|line| line.starts_with("define internal fastcc "))
            .ok_or_else(|| format!("wide helper {name} has no body"))?;
        let at = define
            .find('@')
            .ok_or_else(|| format!("wide helper {name} has no symbol"))?;
        let symbol_end = if define[at + 1..].starts_with('"') {
            let end = define[at + 2..]
                .find('"')
                .ok_or_else(|| format!("wide helper {name} has an unterminated symbol"))?;
            at + 2 + end + 1
        } else {
            let end = define[at..]
                .find('(')
                .ok_or_else(|| format!("wide helper {name} has no arguments"))?;
            at + end
        };
        let callee = define[at..symbol_end].to_owned();
        module.text = module
            .text
            .replace(&format!("@{name}("), &format!("@mir2llvm_wide_abi_{name}("));
        let (args, passed, unpack, result) = if windows_x64 {
            let args = if arguments.contains(",") {
                "ptr %a0, ptr %a1"
            } else {
                "ptr %a0"
            };
            let passed = if arguments.contains(",") {
                "i128 %v0, i128 %v1"
            } else {
                "i128 %v0"
            };
            let unpack = if arguments.contains(",") {
                "  %v0 = load i128, ptr %a0\n  %v1 = load i128, ptr %a1\n"
            } else {
                "  %v0 = load i128, ptr %a0\n"
            };
            let result = if result == "i128" {
                "<2 x i64>"
            } else {
                result
            };
            (args, passed, unpack, result)
        } else {
            let args = if arguments.contains(",") {
                "i128 %a0, i128 %a1"
            } else {
                "i128 %a0"
            };
            let passed = if arguments.contains(",") {
                "i128 %a0, i128 %a1"
            } else {
                "i128 %a0"
            };
            (args, passed, "", result)
        };
        let call_result = if windows_x64 && result == "<2 x i64>" {
            format!(
                "  %wide = call fastcc i128 {callee}({passed})\n  %result = bitcast i128 %wide to <2 x i64>\n"
            )
        } else {
            format!("  %result = call fastcc {result} {callee}({passed})\n")
        };
        module.text.push_str(&format!(
            "\ndefine {wrapper_linkage} {result} @{name}({args}) {{\n{unpack}{call_result}  ret {result} %result\n}}\n"
        ));
    }
    for (name, result) in [("roundeven", "double"), ("roundevenf", "float")] {
        module.text = module.text.replace(
            &format!("define {result} @{name}("),
            &format!("define {wrapper_linkage} {result} @{name}("),
        );
    }
    module.text.push_str(
        "\n@llvm.used = appending global [10 x ptr] [ptr @__udivti3, ptr @__umodti3, ptr @__divti3, ptr @__modti3, ptr @__floatuntidf, ptr @__floatuntisf, ptr @__floattidf, ptr @__floattisf, ptr @roundeven, ptr @roundevenf]\n",
    );
    module.needs_wide = false;
    Ok(module)
}
