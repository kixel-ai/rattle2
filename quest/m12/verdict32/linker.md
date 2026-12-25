# [L] Zero-patch AnTT 32-bit verdict linker (verdict32)

## Goal

Produce genuine, unpatched-AnTT-kernel-checked 32-bit (`wasm32` and `armv7`) verdicts for every `rattle2` crate that avoids 64-bit-only `core`/`std` functions (without patching Anthropic's `core`, `alloc`, `std`, or compiler), integrated into `snek` with explicit `conditional` standing naming the Rust allocator axiom.

## Plan

Decided 2026-12-24: ✅ build a standalone zero-patch `verdict32` linker using the unpatched `antt` kernel, unpatched sliced `core`/`alloc` theorems, and a `KnownForeign` Rust allocator axiom (rejected: running a separate time-boxed spike quest first; permanently accepting checked 32-bit arithmetic; patching Anthropic's `core`).

- **Why this works without patching upstream Rattle:**
  - In the pinned stdlib bundle, `core`, `alloc`, and `std` are sliced crates whose per-item `ItemProof` theorems are already parameterized universally over `ThisTarget` (`bits32` and `bits64`), and `COMMON_USES` omits `Has64BitPointers`. Only 31 `core` functions (10 `Atomic<{u,i}64>`, 1 `InnerIsize::MIN`, 20 `usize`/`isize` limit/signed-div helpers) and 14 `std` functions ask for `Has64BitPointers`.
  - `heap` fails two layout proofs at 32 bits, but `mir2rs` never executes `heap` — it routes allocation through `rt::allocate`/`deallocate`/`reallocate` onto Rust's `std::alloc`.
- **Standalone `verdict32` linker (in `rattle/`, linking against Rattle's internal crates just as [`rattle/mirtext`](/rattle/mirtext) does, executed strictly inside [`rattle/sandbox.sh`](/rattle/sandbox.sh)):**
  - Define our own AnTT target and `KnownHost` proofs (`wasm32_host` with `pointer_size = bits32`, `pointer_align = 4`, `int_max_align = 8`, `has_threads = false`, `has_system_calls = false`; and `armv7_host` with `pointer_size = bits32`, `pointer_align = 4`, `int_max_align = 16` matching `mir2rs`'s `Aligned16<u128>`, `has_threads = true`) — **without `Has64BitPointers`** so the `antt` kernel itself rejects any program touching a 64-bit-only function or constant.
  - Read the unpatched, pinned `core.theorem`, `alloc.theorem` (and `std.theorem` where needed) plus the target crate's `Theorem` and `.interface`s, run `cut_to_slices`, drop `heap`, and link `alloc` against a minimal `KnownForeign` `Allocator` spec (via `RattleForeign.Linking.Program.correct_assuming`) matching `mir2rs/src/rt.rs`'s `allocate`/`deallocate`/`reallocate` contract, with an audited `imports.axioms`-style file checked in `just ci`.
  - Instantiate `ProgramIsTyped`, `LoadsAlone`, and `staged_is_correct` at `wasm32_target` and `armv7_target` and check the generated verdict module with the **unpatched, pinned `antt` binary**.
  - Statically check and refuse any program whose sliced MIR calls `usize::BITS`, `usize::to_le_bytes`, or `usize::from_le_bytes` (whose `core` contracts hardcode 64 bits / 8 bytes and would silently pass 32-bit checking if misused as pointer width).
- **Controls (must run in `just ci`):**
  - [`rattle/stdlib32/controls/fits`](/rattle/stdlib32/controls/fits) **passes** `verdict32`.
  - [`rattle/stdlib32/controls/overflow`](/rattle/stdlib32/controls/overflow), [`rattle/stdlib32/controls/overflow64`](/rattle/stdlib32/controls/overflow64), a crate calling `Step::greatest` (`usize`), a crate calling `AtomicU64`, and a crate calling `usize::BITS` are all **rejected** (the first four by the unpatched `antt` kernel itself, the last by the static check).
- **`snek` integration:**
  - Add 32-bit verdict recording (`mir/verdict32.sha256` or verdict metadata in `snek` + `snek status`), keeping x86-64 Linux `proven` and 32-bit `conditional` (naming the Rust `std::alloc` axiom) strictly separate. Ensure standalone `snek` ([`/quest/m9/graduate/snek-standalone.md`](/quest/m9/graduate/snek-standalone.md)) can bundle `verdict32` so graduated crates in `moq` and `kodecs` inherit it too.
  - Verify on `varint`, `comb`, `kuic_base`, `moq_auth`, `moq_route`, and all 49 already-clean crates (plus `moq_wire`, `moq_model`, `moq_session` once their range loops land).

## Related

- [Remove 64-bit Step::greatest loops from moq_wire, moq_model, and moq_session](/quest/m12/verdict32/remove-64bit-range-loops.md) - brings those three crates into the clean set
- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - bundles proof tools for downstream graduated repos

## Hosts

- linux - running Rattle and the unpatched `antt` kernel requires x86-64 Linux
- x86_64
