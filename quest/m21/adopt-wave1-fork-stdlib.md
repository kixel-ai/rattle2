# [S] Complete SHA-256 backend acceleration after fork pin

> **Status (2026-12-31):** The `kixel-ai/rattle` pin and Linux bundles are adopted. Draft PR [#824](https://github.com/kixel-ai/snek/pull/824) proved `rattle/sha256` with `sha256_rounds` / `sha256_schedule` against FIPS 180-4, but review escalated because ARM64 cannot safely default to the hosted `snek_runner` until hosted/foreign runner claims work (and the required 5-trial x86-64 + ARM64 end-to-end speedup measurements depend on that). Parked behind `## Required` per 2026-12-31 maintainer decision.

## Goal

Make the default runner paths hardware-enabled, adopt `core`'s exact `sha256_rounds` / `sha256_schedule` operations in [`rattle/sha256`](/rattle/sha256), prove their FIPS 180-4 equivalence, and measure a faster compiler check on `x86_64` and `aarch64`. x86-64 currently decides with the Rattle-native runner, so its fork backend must gain SHA-NI lowering or the default must deliberately switch to a hardware-enabled `mir2llvm` runner. ARM64 currently decides with the Rust bootstrap, while its `mir2llvm` runner is comparison-only, so a SHA2-enabled hosted runner must become the default before claiming an ARM64 end-to-end gain.

The fork pin from [`kixel-ai/rattle#2`](https://github.com/kixel-ai/rattle/issues/2), its `x86_64-linux` and `aarch64-linux` bundles, and their `mir/sources.sha256` entries are already landed by this branch.

Non-goals: lowering or adopting uncalled ops (`carryless_mul`, bit ops), a 32-bit standard library, or `std::process`.

## Plan

Decided 2026-12-31 (maintainer, `/quest-back` for draft PR [#824](https://github.com/kixel-ai/snek/pull/824)):
- ✅ Close draft PR `#824` and gate this quest behind [`unify-snek-runner-and-retire-rust-decider.md`](/quest/m12/unify-snek-runner-and-retire-rust-decider.md) and [`authenticated-proved-mir-handoff.md`](/quest/m21/authenticated-proved-mir-handoff.md) so ARM64 hosted `snek_runner` default claims and 5-trial hardware-path speedup measurements are achievable cleanly (rejected: splitting out unmeasured `rattle/sha256` fork-op proofs ahead of the runner cutover; continuing to iterate `#824` before hosted/foreign runner claims exist).

- **Backend paths:** update the x86-64 Rattle-native default or explicitly switch it to a SHA-NI-enabled `mir2llvm` runner. Make the ARM64 SHA2-enabled hosted runner the default decision path instead of leaving it comparison-only. Use explicit target selection and refuse unsupported features.
- **SHA-256:** replace the scalar `rattle/sha256` loops with the fork operations once the backend is available, prove equivalence against FIPS 180-4, and regenerate all dependent MIR packages.
- **Measurement:** run five alternating A/B trials with matched compiler bytes and split states on both Linux architectures. Report medians, ranges, hardware evidence, and the runner's end-to-end contribution.
- **Verification:** Rattle proves the 64-bit MIR. Differential parity of `rattle/sha256`, the `mir2rs` / `mir2llvm` SHA-NI/SHA2 paths, and the runner is tested against Rattle's MIR interpreter. Full `just ci` is tested on `azure-arm` and `azure-x64`.

## Required

- [Unify snek_runner across all proving hosts and retire duplicate Rust planning](/quest/m12/unify-snek-runner-and-retire-rust-decider.md) - makes hosted `snek_runner` the unified default path on ARM64 Linux
- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m21/authenticated-proved-mir-handoff.md) - enables conditional `verdict --mir` hosted/foreign claims on ARM64 without x86-64 `--image`

## Related

- [Let the native runner decide by default](https://github.com/kixel-ai/rattle2/pull/470) - checks the compiler with parallel SHA-256 readers in `snek_runner`
- [PR #672](https://github.com/kixel-ai/snek/pull/672) - sibling quest adding explicit opt-in hosted `mir2llvm` execution on `x86_64`
- [Lower crypto SIMD (AES, SHA-512) and zeroize_bytes in mir2llvm and mir2rs](/quest/m21/lower-crypto-simd-and-zeroize.md) - companion `m21` hardware-crypto lowering quest

## Hosts

- linux
- aarch64 - ARM64 backend, MIR upload, and CI on `azure-arm`
- x86_64 - x86-64 backend and CI on `azure-x64`
