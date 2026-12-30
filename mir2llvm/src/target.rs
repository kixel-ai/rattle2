//! The targets that a module can be for. All but `wasm32` have 64 bits, as Rattle proves its library for no other. What a proof says of
//! 64 bits may be wrong for 32, so there each strict operator is checked, and [`Options::check`] takes no facts.

use crate::{Facts, Options};
use rattle_ir::layout::Width;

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
    /// LLVM calls PCLMULQDQ "pclmul" and groups PMULL under "aes". Use the same spelling
    /// for both instruction selection and the function's target-features attribute.
    pub(crate) fn llvm_features(&self) -> String {
        self.features
            .split(',')
            .map(|flag| match (self.target.is_arm(), flag) {
                (false, "+pclmulqdq") => "+pclmul",
                (false, "-pclmulqdq") => "-pclmul",
                (true, "+pmull") => "+aes",
                (true, "-pmull") => "-aes",
                _ => flag,
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    /// Optional instructions require an explicit target feature. Honor later disables, including dependencies.
    pub(crate) fn enabled(&self, feature: &str) -> bool {
        self.features.split(',').fold(false, |on, flag| {
            let Some(name) = flag.strip_prefix(['+', '-']) else {
                return on;
            };
            if name == feature {
                flag.starts_with('+')
            } else if flag.starts_with('-')
                && matches!(
                    (feature, name),
                    ("sha" | "pclmul", "sse" | "sse2")
                        | ("aes" | "sha2", "neon" | "fp-armv8")
                        | ("aes" | "sha2", "crypto")
                )
            {
                false
            } else {
                on
            }
        })
    }

    pub(crate) fn has_sha256(&self) -> bool {
        !self.target.is_wasm() && self.enabled(if self.target.is_arm() { "sha2" } else { "sha" })
    }

    /// Whether code may have x86-64's `pshufb`. As in LLVM, the last feature that says something of it counts, and what `ssse3` needs
    /// takes it away.
    pub(crate) fn has_ssse3(&self) -> bool {
        if !self.target.is_x86() {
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
        match self.target.is_wasm() {
            true => self.check_wasm(),
            // For a small function, LLVM calls `__ashlti3` and its like, which only wasm32's helpers have.
            false if self.is_small => Err(format!(
                "{} takes no `is_small`, which only wasm32 does, as LLVM then calls helpers for shifts of 128 bits",
                self.target.name()
            )),
            false => Ok(()),
        }
    }

    /// Refuses what holds for 64 bits alone, and what no module of WebAssembly's has.
    fn check_wasm(&self) -> Result<(), String> {
        let refused = [
            (
                self.facts != Facts::default(),
                "a fact, as Rattle proves each for 64 bits alone",
            ),
            (
                self.is_checked,
                "`is_checked`, as each strict operator is checked already",
            ),
            (self.is_sanitized, "AddressSanitizer"),
            (self.has_debug, "debug information"),
            (
                self.features.split(',').any(|it| it == "+atomics"),
                "threads",
            ),
        ];
        match refused.iter().find(|it| it.0) {
            Some((_, what)) => Err(format!("wasm32 takes no {what}")),
            None => Ok(()),
        }
    }

    /// Whether the program itself tests what a proof says of an operator, and traps where that doesn't hold.
    pub(crate) fn is_guarded(&self) -> bool {
        self.target.is_wasm()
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
    /// WebAssembly with linear memory and one thread. Only [`crate::web`] links for it.
    Wasm32,
}

impl Target {
    /// Those that have a system, for which there are libraries of C's.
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
            Target::Wasm32 => "wasm32",
        }
    }

    /// The one with this name.
    pub fn named(name: &str) -> Result<Target, String> {
        let mut all = Target::ALL.into_iter().chain([Target::Wasm32]);
        all.find(|it| it.name() == name).ok_or_else(|| {
            let names = Target::ALL.map(Target::name).join(", ");
            format!("there is no target `{name}`, but {names}, wasm32")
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
            Target::Wasm32 => "wasm32-unknown-unknown",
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
            Target::Wasm32 => {
                "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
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
            Target::LinuxX64
            | Target::MacX64
            | Target::AndroidX64
            | Target::WindowsX64
            | Target::Wasm32 => false,
        }
    }

    pub fn is_wasm(self) -> bool {
        self == Target::Wasm32
    }

    pub fn is_x86(self) -> bool {
        !self.is_arm() && !self.is_wasm()
    }

    /// How large a `usize` and a pointer are.
    pub fn width(self) -> Width {
        match self.is_wasm() {
            true => Width::Bits32,
            false => Width::Bits64,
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

    /// Whether the target has a native object format for ThinLTO.
    pub fn supports_thinlto(self) -> bool {
        !self.is_wasm()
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
