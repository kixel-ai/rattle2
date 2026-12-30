# [M] Build Tier-3 snek ffi differential API fuzzer across all 7 native languages and web

## Goal

Add a Tier-3 differential API fuzzer (`snek-ffi-fuzz` or a `--tier3` mode in [`mir2llvm-fuzz`](/mir2llvm-fuzz)) that generates random valid Rattle public APIs — covering plain structs, opaque owned handles, data-carrying enums, borrowed slices/text, `Kept` borrowed handles, `Option`/`Result`, multi-argument moves, and misuse/lifetime sequences — compiles them through `snek ffi` (`mir2llvm`) and `snek js` (`wasm32`), executes identical call sequences across C, C++, Go, Swift (on macOS), Python (`abi3`/`abi3t`), Kotlin (JNI), Node, and WebAssembly under ASan/UBSan, and asserts byte-for-byte agreement with Rattle's interpreter plus automatic shrinking on any divergence or sanitizer error.

Non-goals: fuzzing unproved third-party C/Rust foreign drivers (`m18`), proving generated foreign wrappers in Rattle, or running multi-minute sweeps inside `just ci` (keep `just ci` to a fast fixed-seed smoke and run deep sweeps via `just fuzz-ffi` / `.github/workflows/fuzz.yml`).

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Defer this Tier-3 7-language FFI API fuzzer behind a real shipping `moq-ffi` consumer (`## Waiting` on `moq-dev/moq#13782` active `snek ffi` integration) rather than spending `[M]` effort fuzzing 7 native FFI languages while zero downstream repos consume `snek ffi` (open 0-line draft PR `#753` can be parked until this wait clears) (rejected: running Tier-3 7-language FFI fuzzing immediately ahead of real consumers and downstream `mir2rs`/`snek js` blockers).

Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit):
- ✅ Build a dedicated Tier-3 `snek ffi` random-API differential fuzzer covering all 7 native languages + web under ASan/UBSan with automatic shrinking, complementing `mir2llvm-fuzz` Tier 1/2 which only fuzz internal MIR/Rattle bodies without exercising `snek-ffi` codegen, `crossing.rs`/`entering.rs`, `ffi_runtime` handle/borrow lifecycles, or language-specific adapters (rejected: relying solely on hand-written `boundary`/`slab`/`kept`/`lent` fixtures).

Verified baseline on `main`:
- [`mir2llvm-fuzz`](/mir2llvm-fuzz) fuzzes MIR (`--tier1`) and Rattle bodies (`--tier2`) through `mir2llvm`, `mir2rs`, `wasm32`, `interpret`, and `mir2llvm-tv`, but exercises zero `snek-ffi` bindings.
- [`snek-ffi`](/snek-ffi) tests replay recorded calls of fixed fixtures (`boundary`, `slab`, `moq_wire`, `kept`, `lent`, `waits`), so edge-case combinations of type layouts, enum tags, `Option`/`Result` nesting, borrow-chain drops, and cross-language marshaling only surface when a real crate hits them.

Implementation steps:

1. **Random Rattle API & call-script generator:**
   - Generate deterministic seed-driven valid Rattle crates (`src/lib.rt`, `snek.toml`) exporting a mix of:
     - Plain `Copy` structs (varied field alignments/padding, nested structs, integer/float/bool fields).
     - Opaque `Drop` handles (`Send + Sync` and `Send + !Sync`) with constructors, `&self`/`&mut self`/`self` methods, and `Kept` borrowed sub-handles.
     - Fieldless and data-carrying enums, `Option<T>`, `Result<T, E>`, `Vec<T>`, `String`, `&[T]`, `&mut [u8]`, `&str`.
   - Generate a companion deterministic operation script exercising valid call sequences (verified against Rattle's interpreter as the oracle) AND adversarial misuse sequences (use-after-move, mutating while borrowed, outlived borrow, invalid enum tag / null handle, double free/dispose where safe) verifying every language reports the exact expected error/status without leaks or UB.
2. **Multi-language execution & shrinking harness:**
   - Compile the generated crate (unproved MIR via `rattle` + `mirtext` inside staged scratch, matching `mir2llvm-fuzz`'s Tier 2 pipeline) and generate bindings via `snek ffi` + `snek js` for all runnable host languages (C, C++, Go, Python `abi3`/`abi3t`, Kotlin JNI, Node, WebAssembly; Swift on macOS).
   - Run C/C++/Python/Go (Linux)/Node native builds under ASan/UBSan and compare canonicalized call transcripts against Rattle's interpreter (and `mir2llvm-tv` on the generated C/web crossing wrappers!).
   - On any divergence, refusal regression, or sanitizer fault, automatically shrink the generated API (dropping unused types/exports/calls) and save a minimal reproducer under `.tmp/fuzz/ffi-<seed>/` with the exact replay command.
3. **CI smoke lane & `just fuzz-ffi` recipe:**
   - Add `just fuzz-ffi` (accepting `--start`, `--seeds`, `--minutes`, `--lang`) in [`just/ffi.just`](/just/ffi.just).
   - Add a fast fixed-seed `[tests.snek-ffi-fuzz]` gate smoke in [`quest.toml`](/quest.toml) (1–2 small seeds across C/C++/Python/Node/Web) and document wiring deep campaigns into `.github/workflows/fuzz.yml`.
4. **Verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged; generated fuzz crates compile without proofs.
   - **SMT-validated / Tested only:** `mir2llvm-tv` validates generated C/web crossing IR before `opt` where covered; differential execution across language runtimes under ASan/UBSan is **tested only**. Include negative-control unit tests injecting a deliberate marshal bug in one language backend and confirming the fuzzer catches and shrinks it. Run `just ci`.

## Waiting

- moq-dev/moq: a real shipping `snek ffi` consumer (`rs/moq-ffi` cutting over from UniFFI per [`moq-dev/moq#13782`](https://github.com/moq-dev/moq/issues/13782)) enters active integration or lands on `moq-dev/moq` `main`. Check `gh issue view 13782 --repo moq-dev/moq --json state` and search `moq-dev/moq` `main` / open PRs for active `snek ffi` consumer bindings.

## Related

- [Add scheduled deep differential fuzzing across MIR, Rattle, ThinLTO, and allocators](/quest/m12/scheduled-deep-differential-fuzzing.md) - runs deep nightly campaigns of this fuzzer on `public-async`
- [Harden mir2llvm C and JNI boundary validation under Facts::ALL](/quest/m13/harden-c-and-jni-boundary-validation.md) - closes C/JNI entry validation bugs that adversarial fuzzing targets
- [Replace forgeable FFI borrow handles and close unchecked View aliasing across C, C++, Go, and Kotlin](https://github.com/kixel-ai/snek/pull/692) - sibling borrow/aliasing hardening

## Hosts

- linux - runs Rattle compiler/interpreter, `snek ffi` across C/C++/Go/Python/Kotlin/Node/Web under ASan/UBSan, and `just ci`
- macos - exercises Swift FFI fuzzing
