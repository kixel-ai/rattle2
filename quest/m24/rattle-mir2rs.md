# [M] Port mir2rs to proven native Rattle (preserving crates.io publication)

## Goal

Port [`mir2rs`](/mir2rs/src) (7,807 prod LOC) into a proven, zero-syscall native-Rattle crate `rattle/mir2rs` — emitting unchecked 64-bit / checked-32-bit Rust + materialized `crates.io` crate sources embedding [`mir2rs-rt/src/{rt,simd}.rs`](/mir2rs-rt/src) — and verify byte-for-byte identical generated `.rs` output against Rust `mir2rs` across every permanent fixture and target layout so **`crates.io` publication remains 100% intact** after `snek` exits Rust.

Non-goals: deleting Rust `mir2rs` yet (kept until Wave 5 cutover), rewriting [`mir2rs-rt/src/{rt,simd}.rs`](/mir2rs-rt/src) (which is emitted Rust runtime source data compiled by downstream `rustc` users), or changing 64-bit/32-bit soundness rules.

## Plan

Verified baseline on `main`:
- [`mir2rs`](/mir2rs/src) has 12 prod files (7,807 LOC) + 12 test files (8,108 LOC), depending only on `rattle-ir`, `rattle-lower`, `snek-manifest`, `serde`, and `toml`.
- Keeping `mir2rs` byte-for-byte compatible guarantees zero churn to `crates.io` materialization, `mir/rpkg.sha256` verification, and downstream `moq`/`kodecs`/`metrics` Rust consumers.

Implementation steps:

1. **Port all `mir2rs` emission and materialization logic (`rattle/mir2rs`):**
   - Port type/layout emission (all three target layouts + big-endian), body/SIMD/intrinsic emission (including any landed `m9`/`m21`/`m23` improvements: `wasm32 +simd128` shift guard, AVX2 leaf inlining, proved optimization metadata, opaque `PartialEq`, owned `Value` `&self` methods from [`/quest/m23/mir2rs-owned-value-methods.md`](/quest/m23/mir2rs-owned-value-methods.md), and split/shrunk `mir.rs` emission if landed), `[rs.stand-ins]` conditional banners, and zero-`build-dep` `.rs` materialization embedding `mir2rs-rt/src/{rt,simd}.rs`.
   - Port all `mir2rs` unit, refusal, and negative-control test suites (`mir2rs/src/**/test.rs`, `mir2rs/tests/`) into `rattle/mir2rs` native Rattle `#[test]` suites so deleting Rust `mir2rs/` in Wave 5 loses zero refusal or codegen test coverage.
   - Add `specs/Allows.antt` proving zero syscalls and zero panics across `rattle/mir2rs`.
2. **Differential verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/mir2rs` proves panic-free, memory-safe, and syscall-free via `just mir --upload mir2rs`.
   - **Tested only:**
     - Differential test comparing `rattle/mir2rs` generated `.rs` bodies byte-for-byte against Rust `mir2rs` across all permanent fixtures (`spike`, `varint`, `boundary`, `views`, `mir2rs_portability`, `wire_simd`, `fir`, `bit_loops`, `lock_free`, `mir2llvm_wide`, `mir2llvm_wasm_rt`) and all refusal negative controls; for materialized `crates.io` consumer packages (`snek/tests/consumer`), compare generated Rust code stripping the translator-digest provenance comments (as `rust_of` in [`snek-release/src/detect.rs`](/snek-release/src/detect.rs) does) and verify the Rattle translator digest and `manifest.sha256` separately.
     - Compile and test the materialized output from `rattle/mir2rs` against Rattle's interpreter (`mir/cases.txt`) on host, ASan, Miri (including i686/s390x), `wasm32`, and `armv7`.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port rattle-lower to proven native Rattle](/quest/m24/rattle-lower.md) - provides `rattle/rattle_lower` and `rattle/snek_manifest`

## Related

- [Export &self methods on owned Value structs holding Vecs in mir2rs](/quest/m23/mir2rs-owned-value-methods.md) - keep export behavior in sync
- [Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - cuts `snek rs` over to `rattle/mir2rs`

## Hosts

- linux - proves `rattle/mir2rs`, verifies byte-for-byte parity + Miri/ASan/wasm32/armv7 checks, and runs `just ci`
- x86_64
- aarch64
