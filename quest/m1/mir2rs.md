# [L] Translate Rattle MIR to unsafe Rust and retire mir2c

## Goal

`mir2rs` translates proven Rattle MIR (monomorphizing reachable functions and types, covering `Box`, `Vec`, enums/niches, signed and floating-point numbers, closures, `dyn`, locks, and `Acquire`/`Release` atomics) into a standalone `unsafe` Rust crate that compiles on 64-bit and `wasm32`, enforces safe crate boundaries via Rattle-proved newtypes, matches Rattle's interpreter on every test case in debug (`ub_checks`) and release, leaks nothing under Miri/ASan, and retires `mir2c`.

## Plan

- Replaces the retired source-text `translate.md` and `unchecked.md`: translating MIR directly eliminates Rattle↔Rust semantic drift while matching hand-written unchecked AVX2 assembly (early benchmarks on `sum` hit 37.6 GB/s AVX2, 1.49× faster than baseline `mir2c`, with zero-overhead `noalias` recovery via inlined safe Rust wrappers).
- **Translation rules**: emit raw-pointer `unsafe` Rust (`*mut u8`, `ptr::read_unaligned`/`write_unaligned`, Strict Provenance `wrapping_byte_offset`, aligned `MaybeUninit` for `with_storage`, `unreachable_unchecked`, labeled `'b`/`'l` blocks). On 64-bit targets, lower `.strict` arithmetic to `unchecked_add`/`sub`/`mul` and divisors to `core::hint::assert_unchecked`. Refuse any unsupported MIR construct by name.
- **Target-generic 64-bit + safe `wasm32` lowering**: MIR encodes abstract field `order` and `Layout/Rules.antt` niche rules, not hardcoded byte offsets. Compute `MIR_SIZE`, `MIR_ALIGN`, and `OFF_F*` via target-generic `const` blocks from `size_of::<usize>()`, and emit a `compile_error!` on 32-bit for any crate pinned with `#![targets("x86_64-linux")]`. Because Rattle's `core`/`alloc` verdicts currently assume 64-bit `pointer_size`, **keep `.strict` arithmetic checked (aborting on overflow) on 32-bit targets** (`#[cfg(target_pointer_width = "32")]`) until a 32-bit `core` verdict exists, so a 32-bit `usize` capacity overflow in `Vec`/`Box` cannot become UB.
- **Semantics & runtime**: map Rattle's `Relaxed` atomics to `Acquire`/`Release`/`AcqRel` (matching `core/src/sync/atomic.rt`), `MaybeNan<f32>` to `f32`, and supply a minimal Rust runtime for allocation, locks (`Mutex<T, Leveled>` / raw lock intrinsics via `std::sync::Mutex` or atomic futex), aborts, and output; refuse thread spawning and other syscalls by name.
- **Safe Rust crate boundaries**:
  - Export crate interface/contract metadata alongside MIR (via `rattle/mirtext` or the driver) so `mir2rs` can refuse exporting public functions with `requires`, public fields mentioned in invariants, public `!Drop` (linear) types, or public generic/trait parameters whose laws a proof uses (unless sealed).
  - Guide boundary preconditions to Rattle-proved newtypes (`below!`-style macros with `TryFrom`/`Into` whose constructor checks Rattle proves automatically).
  - Wrap any call into caller-supplied Rust callbacks/closures so a panic there aborts the process (Rattle has no unwinding).
  - Support a stand-in manifest naming Rattle stand-in crates mapped to real Rust crates (such as `kio::clock`), with differential tests comparing both sides.
- **Verification & retirement**:
  - Translate and check `rattle/spike` (all 203 cases in debug `ub_checks`, release, and ASan/Miri) and Rattle's `tests/first_programs` (listing refused programs and why); confirm planted arithmetic and field-offset translator bugs fail `ub_checks`, ASan/Miri, or interpreter diffing.
  - Record source, translator, and output hashes beside committed generated Rust so `just ci` catches drift without running Rattle.
  - Retire `mir2c` and the C in `python/` (Python calls the `mir2rs` crate via `rust2-ffi` instead), **keeping `rattle/mirtext`** for MIR printing and the interpreter runner (`run.rt`).
  - State plainly in README that Rattle's proof covers MIR (64-bit `core`/`alloc`) while `mir2rs`, boundary wrappers, stand-ins, and `rustc`/LLVM are tested.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
