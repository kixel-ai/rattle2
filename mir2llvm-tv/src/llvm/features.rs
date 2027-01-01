//! The subset of LLVM's processor and feature implications used by our instruction rules.
//! An unrecognized processor or feature never grants permission for an instruction.
use super::{Module, Result, Target};
use std::collections::HashSet;

impl Target {
    pub(super) fn features(
        self,
        cpu: Option<&str>,
        flags: Option<&str>,
    ) -> Result<HashSet<String>> {
        let mut enabled = HashSet::new();
        let x86 = self.is_x86();
        let arm = self.is_arm();
        if x86 {
            enabled.insert("sse2".into());
            // LLVM's X86.td processor definitions. Only infer features for
            // known CPUs. In particular generic and x86-64 lack SSSE3.
            let implied: &[&str] = match cpu.unwrap_or_default() {
                "x86-64-v2" | "core2" => &["ssse3"],
                "x86-64-v3" | "x86-64-v4" => &["ssse3", "bmi2"],
                "haswell" | "broadwell" | "skylake" | "skylake-avx512" => {
                    &["ssse3", "bmi2", "pclmul"]
                }
                "znver1" | "znver2" | "znver3" | "znver4" | "znver5" => {
                    &["ssse3", "bmi2", "pclmul", "sha"]
                }
                _ => &[],
            };
            enabled.extend(implied.iter().copied().map(String::from));
        }
        // LLVM's AArch64 generic processor has NEON. An unknown one gets nothing.
        if arm {
            match cpu {
                None | Some("generic") => {
                    enabled.insert("neon".into());
                }
                Some("apple-m1") | Some("neoverse-n1") => {
                    enabled.extend(["neon", "aes", "sha2"].into_iter().map(String::from));
                }
                _ => {}
            }
        }
        for flag in flags.into_iter().flat_map(|list| list.split(',')) {
            let name = flag
                .strip_prefix(['+', '-'])
                .filter(|name| super::valid_name(name))
                .ok_or_else(|| format!("invalid target-features token `{flag}`"))?;
            // LLVM groups Arm PMULL under AES. Apply overrides in order,
            // including disables of requirements of an enabled feature.
            let name = if arm && name == "pmull" { "aes" } else { name };
            if flag.starts_with('+') {
                enabled.insert(name.into());
                if x86
                    && matches!(
                        name,
                        "sse4.1"
                            | "sse4.2"
                            | "avx"
                            | "avx2"
                            | "avx512f"
                            | "f16c"
                            | "fma"
                            | "fma4"
                            | "xop"
                            | "vaes"
                            | "vpclmulqdq"
                    )
                {
                    enabled.insert("ssse3".into());
                }
                if x86 && matches!(name, "sse3" | "ssse3" | "sha" | "pclmul") {
                    enabled.insert("sse2".into());
                }
            } else {
                enabled.remove(name);
                if x86 && matches!(name, "sse" | "sse2" | "sse3") {
                    enabled.remove("ssse3");
                    if name != "sse3" {
                        for feature in ["sha", "pclmul", "sse2"] {
                            enabled.remove(feature);
                        }
                    }
                }
                if arm && matches!(name, "neon" | "fp-armv8" | "crypto") {
                    enabled.remove("aes");
                    enabled.remove("sha2");
                    if name == "fp-armv8" {
                        enabled.remove("neon");
                    }
                }
            }
        }
        Ok(enabled)
    }
}

impl Module {
    /// Check every call, including those in blocks that MIR rules out.
    pub(crate) fn check_intrinsic(&self, name: &str) -> Result<()> {
        let x86 = self.target.is_x86();
        let arm = self.target.is_arm();
        let (target, feature) = match name {
            "llvm.x86.bmi.pdep.32"
            | "llvm.x86.bmi.pdep.64"
            | "llvm.x86.bmi.pext.32"
            | "llvm.x86.bmi.pext.64" => (x86, "bmi2"),
            "llvm.x86.ssse3.pshuf.b.128" => (x86, "ssse3"),
            "llvm.x86.pclmulqdq" => (x86, "pclmul"),
            "llvm.x86.sha256rnds2" | "llvm.x86.sha256msg1" | "llvm.x86.sha256msg2" => (x86, "sha"),
            "llvm.x86.sse2.pause" => (x86, "sse2"),
            "llvm.aarch64.neon.tbl1.v8i8" | "llvm.aarch64.neon.tbl1.v16i8" => (arm, "neon"),
            "llvm.wasm.swizzle" => (self.target == Target::Wasm32, "simd128"),
            "llvm.aarch64.neon.pmull64" => (arm, "aes"),
            "llvm.aarch64.crypto.sha256h"
            | "llvm.aarch64.crypto.sha256h2"
            | "llvm.aarch64.crypto.sha256su0"
            | "llvm.aarch64.crypto.sha256su1" => (arm, "sha2"),
            "llvm.aarch64.isb" if arm => return Ok(()),
            // Other architecture intrinsics are refused by the per-function
            // instruction walker, which preserves a report for the remaining
            // functions in a module. Only listed intrinsics have a target
            // contract that can be checked while parsing the module.
            _ => return Ok(()),
        };
        if !target || !self.effective_features.contains(feature) {
            return Err(format!(
                "{name} requires its own architecture and +{feature} on {:?}",
                self.target
            ));
        }
        Ok(())
    }
}
