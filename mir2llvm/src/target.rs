//! The targets that a module can be for. All but `wasm32` have 64 bits, as Rattle proves its library for no other. What a proof says of
//! 64 bits may be wrong for 32, so there each strict operator is checked, and [`Wasm32Options`](crate::Wasm32Options) has no facts.

use crate::processor::{Arm64Cpu, Features, Processor, X64Cpu};
use rattle_ir::layout::Width;

type Result<T> = std::result::Result<T, String>;

/// What a module is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Native(NativeTarget),
    /// WebAssembly with linear memory and one thread. Only [`crate::web`] links for it.
    Wasm32,
}

impl From<NativeTarget> for Target {
    fn from(it: NativeTarget) -> Self {
        Target::Native(it)
    }
}

impl Target {
    /// What a command line calls it.
    pub fn name(self) -> &'static str {
        match self {
            Target::Native(it) => it.name(),
            Target::Wasm32 => "wasm32",
        }
    }

    /// The one with this name.
    pub fn named(name: &str) -> Result<Target> {
        match name {
            "wasm32" => Ok(Target::Wasm32),
            _ => NativeTarget::named(name)
                .map(Target::Native)
                .map_err(|it| format!("{it}, wasm32")),
        }
    }

    /// What LLVM calls it.
    pub fn triple(self) -> &'static str {
        match self {
            Target::Native(it) => it.triple(),
            Target::Wasm32 => "wasm32-unknown-unknown",
        }
    }

    /// LLVM's data layout for it, as `clang` writes it.
    pub fn data_layout(self) -> &'static str {
        match self {
            Target::Native(it) => it.data_layout(),
            Target::Wasm32 => {
                "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
            }
        }
    }

    /// The system and the processor, unless it is WebAssembly.
    pub fn native(self) -> Option<NativeTarget> {
        match self {
            Target::Native(it) => Some(it),
            Target::Wasm32 => None,
        }
    }

    pub fn is_wasm(self) -> bool {
        self == Target::Wasm32
    }

    pub fn is_arm(self) -> bool {
        self.native().is_some_and(NativeTarget::is_arm)
    }

    pub fn is_x86(self) -> bool {
        self.native().is_some_and(NativeTarget::is_x86)
    }

    pub fn is_windows(self) -> bool {
        self.native().is_some_and(NativeTarget::is_windows)
    }

    /// How large a `usize` and a pointer are.
    pub fn width(self) -> Width {
        match self {
            Target::Native(_) => Width::Bits64,
            Target::Wasm32 => Width::Bits32,
        }
    }
}

/// A target of 64 bits with the processor that code for it may count on. Nothing makes one with a processor of another architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Machine {
    target: NativeTarget,
    processor: Processor,
}

impl From<NativeTarget> for Machine {
    /// With the least processor of the target.
    fn from(target: NativeTarget) -> Self {
        let processor = match target.is_arm() {
            true => Processor::Arm64(Arm64Cpu::Baseline, Features::default()),
            false => Processor::X64(X64Cpu::Baseline, Features::default()),
        };
        Machine { target, processor }
    }
}

impl Machine {
    pub fn new(target: NativeTarget, processor: Processor) -> Result<Self> {
        match (target.is_arm(), processor) {
            (false, Processor::X64(..)) | (true, Processor::Arm64(..)) => {
                Ok(Machine { target, processor })
            }
            _ => Err(format!(
                "{} has no processor such as {processor:?}",
                target.name()
            )),
        }
    }

    /// Reads what a command line says of a processor: LLVM's name for it, or nothing for the least of the target, and what it has
    /// besides or lacks, as `+ssse3,-avx`.
    pub fn parse(target: NativeTarget, cpu: &str, features: &str) -> Result<Self> {
        let wrong = |it: String| format!("for {}: {it}", target.name());
        let processor = if target.is_arm() {
            let cpu = Arm64Cpu::named(cpu).map_err(wrong)?;
            Processor::Arm64(cpu, cpu.features().parse(features).map_err(wrong)?)
        } else {
            let cpu = X64Cpu::named(cpu).map_err(wrong)?;
            Processor::X64(cpu, cpu.features().parse(features).map_err(wrong)?)
        };
        Ok(Machine { target, processor })
    }

    /// The same with [`Processor::over_baseline`], which is all that [`crate::hosted`] takes.
    #[must_use]
    pub fn over_baseline(self) -> Self {
        Machine {
            processor: self.processor.over_baseline(),
            ..self
        }
    }

    pub fn target(self) -> NativeTarget {
        self.target
    }

    pub fn processor(self) -> Processor {
        self.processor
    }
}

/// An operating system and an architecture of 64 bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum NativeTarget {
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

impl NativeTarget {
    /// All of them, for each of which there are libraries of C's.
    pub const ALL: [NativeTarget; 10] = [
        NativeTarget::LinuxX64,
        NativeTarget::LinuxArm64,
        NativeTarget::MacX64,
        NativeTarget::MacArm64,
        NativeTarget::IosArm64,
        NativeTarget::IosSimulatorArm64,
        NativeTarget::AndroidX64,
        NativeTarget::AndroidArm64,
        NativeTarget::WindowsX64,
        NativeTarget::WindowsArm64,
    ];

    /// What a command line calls it.
    pub fn name(self) -> &'static str {
        match self {
            NativeTarget::LinuxX64 => "linux-x64",
            NativeTarget::LinuxArm64 => "linux-arm64",
            NativeTarget::MacX64 => "mac-x64",
            NativeTarget::MacArm64 => "mac-arm64",
            NativeTarget::IosArm64 => "ios-arm64",
            NativeTarget::IosSimulatorArm64 => "ios-simulator-arm64",
            NativeTarget::AndroidX64 => "android-x64",
            NativeTarget::AndroidArm64 => "android-arm64",
            NativeTarget::WindowsX64 => "windows-x64",
            NativeTarget::WindowsArm64 => "windows-arm64",
        }
    }

    /// The one with this name.
    pub fn named(name: &str) -> Result<NativeTarget> {
        let mut all = NativeTarget::ALL.into_iter();
        all.find(|it| it.name() == name).ok_or_else(|| {
            let names = NativeTarget::ALL.map(NativeTarget::name).join(", ");
            format!("there is no target `{name}`, but {names}")
        })
    }

    /// The one that this program runs on, if there is one.
    pub fn host() -> Option<NativeTarget> {
        Some(match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => NativeTarget::LinuxX64,
            ("linux", "aarch64") => NativeTarget::LinuxArm64,
            ("macos", "x86_64") => NativeTarget::MacX64,
            ("macos", "aarch64") => NativeTarget::MacArm64,
            _ => return None,
        })
    }

    /// What LLVM calls it.
    pub fn triple(self) -> &'static str {
        match self {
            NativeTarget::LinuxX64 => "x86_64-unknown-linux-gnu",
            NativeTarget::LinuxArm64 => "aarch64-unknown-linux-gnu",
            // The oldest systems that moq's Swift package supports.
            NativeTarget::MacX64 => "x86_64-apple-macosx12.3.0",
            NativeTarget::MacArm64 => "arm64-apple-macosx12.3.0",
            NativeTarget::IosArm64 => "arm64-apple-ios16.0.0",
            NativeTarget::IosSimulatorArm64 => "arm64-apple-ios16.0.0-simulator",
            NativeTarget::AndroidX64 => "x86_64-unknown-linux-android24",
            NativeTarget::AndroidArm64 => "aarch64-unknown-linux-android24",
            NativeTarget::WindowsX64 => "x86_64-pc-windows-msvc",
            NativeTarget::WindowsArm64 => "aarch64-pc-windows-msvc",
        }
    }

    /// LLVM's data layout for it, as `clang` writes it.
    pub fn data_layout(self) -> &'static str {
        match self {
            NativeTarget::LinuxX64 | NativeTarget::AndroidX64 => {
                "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
            }
            NativeTarget::MacX64 => {
                "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
            }
            NativeTarget::WindowsX64 => {
                "e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
            }
            NativeTarget::LinuxArm64 | NativeTarget::AndroidArm64 => {
                "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
            }
            NativeTarget::MacArm64 | NativeTarget::IosArm64 | NativeTarget::IosSimulatorArm64 => {
                "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32"
            }
            NativeTarget::WindowsArm64 => {
                "e-m:w-p270:32:32-p271:32:32-p272:64:64-p:64:64-i32:32-i64:64-i128:128-n32:64-S128-Fn32"
            }
        }
    }

    pub fn is_arm(self) -> bool {
        match self {
            NativeTarget::LinuxArm64
            | NativeTarget::MacArm64
            | NativeTarget::IosArm64
            | NativeTarget::IosSimulatorArm64
            | NativeTarget::AndroidArm64
            | NativeTarget::WindowsArm64 => true,
            NativeTarget::LinuxX64
            | NativeTarget::MacX64
            | NativeTarget::AndroidX64
            | NativeTarget::WindowsX64 => false,
        }
    }

    pub fn is_x86(self) -> bool {
        !self.is_arm()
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

    /// What `frame-pointer` is for a function that a system can go up the stack from, beside its `uwtable`, as `clang` has them.
    /// Apple's own `backtrace` goes by frame pointers, and its crash reports and all other systems by the tables.
    pub fn frame_pointer(self) -> Option<&'static str> {
        match (self.is_apple(), self.is_arm()) {
            (false, _) => None,
            (true, true) => Some("non-leaf"),
            (true, false) => Some("all"),
        }
    }

    /// What Apple's linkers call the system, and the oldest version of it that has all that the runtime calls.
    pub fn apple_version(self) -> (&'static str, &'static str) {
        match self {
            NativeTarget::IosArm64 => ("ios", "16.0"),
            NativeTarget::IosSimulatorArm64 => ("ios-simulator", "16.0"),
            _ => ("macos", "12.3"),
        }
    }
}
