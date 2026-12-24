//! The targets that a module can be for. Each has 64 bits, as Rattle proves its library for no other.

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
    AndroidX64,
    AndroidArm64,
    WindowsX64,
    WindowsArm64,
}

impl Target {
    pub const ALL: [Target; 9] = [
        Target::LinuxX64,
        Target::LinuxArm64,
        Target::MacX64,
        Target::MacArm64,
        Target::IosArm64,
        Target::AndroidX64,
        Target::AndroidArm64,
        Target::WindowsX64,
        Target::WindowsArm64,
    ];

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
            // The first with a futex that is public.
            Target::MacX64 => "x86_64-apple-macosx14.4.0",
            Target::MacArm64 => "arm64-apple-macosx14.4.0",
            Target::IosArm64 => "arm64-apple-ios17.4.0",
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
            Target::MacArm64 | Target::IosArm64 => {
                "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32"
            }
            Target::WindowsArm64 => {
                "e-m:w-p270:32:32-p271:32:32-p272:64:64-p:64:64-i32:32-i64:64-i128:128-n32:64-S128-Fn32"
            }
        }
    }

    pub fn is_arm(self) -> bool {
        self.triple().starts_with("a")
    }
}
