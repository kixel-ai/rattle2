# [L] Decode and lower proved #[repr(C)] unions across mirtext, rattle-ir, rattle-lower, mir2llvm, and mir2llvm-tv

## Goal

Decode upstream proved `#[repr(C)] union` `TypeDefinition`/`Repr` wire representations from [`kixel-ai/rattle#240`](https://github.com/kixel-ai/rattle/issues/240) through one single source of truth ([`rattle/mirtext`](/rattle/mirtext) -> [`rattle-ir`](/rattle-ir) -> [`rattle-lower`](/rattle-lower)), lower ISO C union layout, construction, tail-preserving field writes, field reads, full-union copies, and target-exact by-value C ABI passing/returning in [`mir2llvm`](/mir2llvm) and [`mir2llvm-tv`](/mir2llvm-tv) (backed by C-compiler oracle tests across SysV AMD64, AAPCS64/Darwin, and Win64 plus malformed-wire negative controls), and fail closed by type name in [`mir2rs`](/mir2rs), [`snek-ffi`](/snek-ffi), and [`snek-semver`](/snek-semver) until a consumer pulls Rust/FFI union exports.

Non-goals: lowering `Crossing` `ExternAbi` (`"system"` / `"win64"`) tags (tracked in sibling [`lower-extern-system-and-win64-abi.md`](/quest/m21/lower-extern-system-and-win64-abi.md), which waits on `kixel-ai/rattle#241`), supporting non-`#[repr(C)]` Rust unions or niche optimization on unions, exporting unions across `mir2rs` / `snek-ffi` before a consumer pulls them (fail closed by name instead), or claiming Rattle MIR proofs cover C compiler ABI rules or `mir2llvm` lowering.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#1009`](https://github.com/kixel-ai/snek/issues/1009)):
- ✅ Split [`#1009`](https://github.com/kixel-ai/snek/issues/1009) into two independent `Waiting` `m21` quests mirroring upstream `kixel-ai/rattle#268`'s distinct blockers: this `[L]` union quest waits only on `kixel-ai/rattle#240` (`proved-repr-c-unions`, unblocking Linux/macOS/ARM64 `moq-dev/kodecs` drivers without waiting on Windows `#241`), while [`lower-extern-system-and-win64-abi.md`](/quest/m21/lower-extern-system-and-win64-abi.md) waits on `#240` + `#241`; keep `#1009` in `## Related` on both so neither slice auto-closes `#1009` early, and thread union decoding through `rattle/mirtext` + `rattle-ir` + `rattle-lower` (one source of truth per `AGENTS.md`) with fail-closed refusals in `mir2rs`/`snek-ffi`/`snek-semver` (rejected: one `[XL]` quest coupling unions to Windows `#241`; decoding unions only in `mir2llvm`; folding into already-`[M]` `c-abi-plugin-exports-and-callbacks.md`).

Verified baseline on `main`:
- [`snek.toml:16-17`](/snek.toml#L16-L17) pins `kixel-ai/rattle` at `02de178b9799f273b1f11f84d6f565fd8d326263`, before `kixel-ai/rattle#240` (`proved-repr-c-unions`) lands.
- [`rattle/mirtext/src/print.rt:399-428`](/rattle/mirtext/src/print.rt#L399-L428) emits `TypeDefinition` JSON (`align`, `discriminants`, `generics`, `hides_niche`, `name`, `orders`, `tag`, `valid`, `variants`) with no union marker/representation.
- [`rattle-ir/src/pkg/wire.rs:58-70`](/rattle-ir/src/pkg/wire.rs#L58-L70) marks `wire::Definition` with `#[serde(deny_unknown_fields)]`, so any new MIR union field fails decode until wired through [`rattle-ir/src/pkg/decode.rs:36-39`](/rattle-ir/src/pkg/decode.rs#L36-L39), [`rattle-ir/src/syntax.rs:107-127`](/rattle-ir/src/syntax.rs#L107-L127), and [`rattle-ir/src/layout.rs:73-93`](/rattle-ir/src/layout.rs#L73-L93). Per [`rattle-ir/src/pkg.rs:14-15`](/rattle-ir/src/pkg.rs#L14-L15), any wire change to `program` requires bumping `SCHEMA_VERSION`; meanwhile [`snek-semver/src/baseline.rs:28`](/snek-semver/src/baseline.rs#L28) only loads `1..=3` as `Baseline::Historical`, so bumping past v4 without extending `Baseline::read` would cause [`snek-release/src/rattle.rs:138-143`](/snek-release/src/rattle.rs#L138-L143) to treat v4 baselines as `OlderSchema` and silently skip semver diffs.
- [`mir2llvm/src/abi.rs:16-25`](/mir2llvm/src/abi.rs#L16-L25) and [`mir2llvm/src/abi.rs:65-119`](/mir2llvm/src/abi.rs#L65-L119) implement `SystemV`, `WindowsX64`, and `Arm` aggregate passing from flat `(offset, Scalar)` lists for structs/enums, without union-specific SysV eightbyte merging (`MEMORY > INTEGER > SSE`), AAPCS64 HFA/composite classification over overlapping union fields, or byte-preserving union value/write lowering in [`mir2llvm/src/crossing.rs:23-45`](/mir2llvm/src/crossing.rs#L23-L45) and [`mir2llvm-tv/src/module/boundary/abi.rs:518`](/mir2llvm-tv/src/module/boundary/abi.rs#L518).
- [`snek-semver/src/lib.rs:834`](/snek-semver/src/lib.rs#L834) inspects `rattle_ir::syntax::Definition` for enum discriminants and must fail closed (or classify union field/layout changes honestly) rather than treating a union as a multi-variant enum.
- Note `m24` self-hosting coordination: if [`rattle-ir-and-fixtures.md`](/quest/m24/rattle-ir-and-fixtures.md), [`rattle-lower.md`](/quest/m24/rattle-lower.md), [`rattle-mir2llvm-core.md`](/quest/m24/rattle-mir2llvm-core.md), or [`rattle-mir2llvm-tv.md`](/quest/m24/rattle-mir2llvm-tv.md) have landed by the time `kixel-ai/rattle#240` clears, apply the same contract to the native Rattle crates (or both while dual).

Implementation steps once `Waiting` clears (bumping `[rattle].commit`, rebuilding per-arch `stdlib` bundles, and refreshing `rattle/mirtext` if not already past the merged commit):

1. **Extend the shared wire, IR, layout, and lowering contract (`rattle/mirtext`, `rattle-ir`, `rattle-lower`, `snek-semver`):**
   - Emit and decode the exact upstream `#[repr(C)] union` `TypeDefinition`/`Repr` wire representation in [`rattle/mirtext/src/print.rt`](/rattle/mirtext/src/print.rt), [`rattle-ir/src/pkg/wire.rs`](/rattle-ir/src/pkg/wire.rs), [`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs), `rattle-ir/src/pkg/text.rs`, and [`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs), rejecting malformed union definitions (such as empty unions, conflicting `tag`/`discriminants`/`valid`, or unknown repr tags) fail-closed.
   - Bump `rattle_ir::pkg::SCHEMA_VERSION` ([`rattle-ir/src/pkg.rs:14-15`](/rattle-ir/src/pkg.rs#L14-L15)) and extend [`snek-semver/src/baseline.rs`](/snek-semver/src/baseline.rs#L26-L37) (`Baseline::read`, `Baseline::note`, and `historical()`) so schema v4 (and any prior schema below the new `SCHEMA_VERSION`) loads as `Baseline::Historical` rather than falling through to `Baseline::OlderSchema` and being skipped by [`snek-release/src/rattle.rs:138-143`](/snek-release/src/rattle.rs#L138-L143) — gating the v1–v3 `private_owns` / `equality` blanking ([`snek-semver/src/baseline.rs:68-77`](/snek-semver/src/baseline.rs#L68-L77)) and pre-equality note strictly to `version <= 3` so v4 keeps its own fields, with a unit test confirming a v4 baseline still reports a dropped `PartialEq`.
   - Compute exact ISO C union layout in [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs): every field at offset `0`, `align = max(repr.align, max(field.align))`, `size = round_up(max(field.size), align)`, zero tag, and **no niche** (`Niche::default()`, never exploiting a single field's invalid bit patterns).
   - Thread unions cleanly through [`rattle-lower`](/rattle-lower) (monomorphization, `ExportSchema` classification), while making [`mir2rs`](/mir2rs), [`snek-ffi`](/snek-ffi), and [`snek-semver`](/snek-semver) refuse unions fail-closed by exact type name until explicitly pulled.
2. **Lower union operations and by-value C ABI passing in [`mir2llvm`](/mir2llvm):**
   - Represent union values as raw byte storage (`[N x i8]` / aligned slot) with byte-exact semantics:
     - **Construction:** initialize the active field's `[0..size_of(F)]` bytes; leave tail bytes `[size_of(F)..size_of(U)]` `undef`/`poison` matching upstream MIR semantics.
     - **Field write (`u.f = v`):** overwrite `[0..size_of(F)]` while **preserving** existing tail bytes `[size_of(F)..size_of(U)]` (do not clobber the whole union with `undef`).
     - **Field read (`u.f`):** load at offset `0` with field type/alignment and validity checks matching MIR semantics.
     - **Full-union copy:** byte-preserving `memcpy` across all `size_of(U)` bytes (preserving uninitialized/padding bytes without scalarizing through one field).
   - Implement exact C ABI classification for by-value `extern "C"` union parameters and return values in [`mir2llvm/src/abi.rs`](/mir2llvm/src/abi.rs) and [`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs):
     - **SysV AMD64 (`LinuxX64`, `MacX64`, `AndroidX64`):** merge overlapping fields per eightbyte with exact precedence `MEMORY > INTEGER > SSE` (and `NO_CLASS` identity); pass >16-byte or `MEMORY`-classified unions via `byval`/`sret`.
     - **AAPCS64 / Darwin (`LinuxArm64`, `MacArm64`, `IosArm64`, `AndroidArm64`, `WindowsArm64`):** classify HFA/HVA only when every overlapping field yields a valid homogeneous floating-point/short-vector aggregate of matching base type; otherwise pass <=16 bytes in integer registers and >16 bytes indirectly.
     - **Win64 (`WindowsX64`):** pass 1/2/4/8-byte unions as integer scalars and all other sizes by address of a copy.
3. **SMT-validate in [`mir2llvm-tv`](/mir2llvm-tv) and add C-compiler oracle + negative-control tests:**
   - Extend [`mir2llvm-tv`](/mir2llvm-tv) (`source.rs`, `target.rs`, `module/boundary/abi.rs`) to validate union layout, construction tail semantics, tail-preserving field writes, field reads, full-union copies, and C-ABI boundary wrappers on covered targets.
   - Add planted-bug negative controls in `mir2llvm-tv` verifying rejection of: wrong union alignment/size, niche wrongly claimed on a union field, field write clobbering tail bytes, and wrong SysV eightbyte merge (e.g., classifying `{ f64; u64 }` as `SSE` instead of `INTEGER`).
   - Add cross-target C-compiler oracle tests (comparing `mir2llvm` against `clang` on union layouts and by-value calls covering mixed int/float eightbytes, nested struct-in-union, small vs >16-byte unions, HFA vs non-HFA ARM64 unions, and Win64 1/2/4/8 vs 3/12/16-byte unions) plus malformed-wire decode refusal tests and `mir2rs`/`snek-ffi`/`snek-semver` fail-closed refusal tests.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `kixel-ai/rattle#240` union fixtures and `rattle/mirtext` MIR proofs (`just mir --upload mirtext`).
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** union MIR ops and boundary lowering across covered targets + planted-bug negative controls (`just tv`, `just tv-unit`).
   - **Tested only:** Rattle interpreter parity (`mir/cases.txt`), C-compiler oracle ABI tests (`SysV`, `AAPCS64`/`Darwin`, `Win64`), malformed-wire and `mir2rs`/`snek-ffi`/`snek-semver` refusal tests, `just fix`, and `nix develop --command just ci`.

## Waiting

- kixel-ai/rattle: [`#240`](https://github.com/kixel-ai/rattle/issues/240) (`proved-repr-c-unions`) lands on `kixel-ai/rattle` `main`. Check `gh issue view 240 --repo kixel-ai/rattle --json state`.

## Related

- [mir2llvm: lower proved #[repr(C)] union TypeDefinitions and Crossing ExternAbi tags ("system"/"win64")](https://github.com/kixel-ai/snek/issues/1009) - parent issue (kept in `Related` on both split quests so neither slice auto-closes `#1009` prematurely)
- [Lower C-ABI plugin descriptor exports and extern "C" callbacks in mir2llvm and snek c](/quest/m21/c-abi-plugin-exports-and-callbacks.md) - sibling `kixel-ai/rattle#240` quest for `extern "C"` callbacks and plugin descriptors
- [Port rattle-ir and rattle-ir-fixtures to native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - `m24` native Rattle port of `rattle-ir` wire/layout decoding
- [Port rattle-lower to native Rattle](/quest/m24/rattle-lower.md) - `m24` native Rattle port of `rattle-lower`
- [Port mir2llvm core IR lowering and native/wasm emission to native Rattle](/quest/m24/rattle-mir2llvm-core.md) - `m24` native Rattle port of `mir2llvm`
- [Port mir2llvm-tv SMT translation validator to native Rattle](/quest/m24/rattle-mir2llvm-tv.md) - `m24` native Rattle port of `mir2llvm-tv`

## Hosts

- linux - runs `mir2llvm-tv`, SysV AMD64 / cross-target ABI oracle tests, and `just ci`
- macos - verifies Darwin ARM64 union ABI oracle parity against Apple `clang`
- x86_64 - executes SysV AMD64 C-compiler oracle union tests
- aarch64 - executes AAPCS64 C-compiler oracle union tests
