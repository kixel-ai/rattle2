# [L] Translate Rattle MIR to unsafe Rust and retire mir2c

## Goal

`mir2rs` translates proven Rattle MIR (monomorphizing reachable functions and types, covering `Box`, `Vec`, enums/niches, signed and floating-point numbers, closures, `dyn`, and `Acquire`/`Release` atomics) into a standalone `unsafe` Rust crate that compiles on 64-bit and `wasm32`, enforces safe crate boundaries via Rattle-proved newtypes, matches Rattle's interpreter on every test case in debug (`ub_checks`) and release, leaks nothing under Miri/ASan, and retires `mir2c`.

## Plan

- Replaces the retired source-text `translate.md` and `unchecked.md`: translating MIR directly eliminates Rattle↔Rust semantic drift while matching hand-written unchecked AVX2 assembly (37.6 GB/s on `sum`, 1.49× faster than baseline `mir2c`, and zero-overhead `noalias` recovery via inlined safe Rust wrappers, as `.tmp/neon-mir2rs` measured).
- **Translation rules**: emit raw-pointer `unsafe` Rust (`*mut u8`, `ptr::read_unaligned`/`write_unaligned`, Strict Provenance `wrapping_byte_offset`, aligned `MaybeUninit` for `with_storage`, `unchecked_add`/`sub`/`mul` for `.strict` ops, `core::hint::assert_unchecked` for divisors, `unreachable_unchecked`, labeled `'b`/`'l` blocks). Refuse any unsupported MIR construct by name.
- **Target-generic 64-bit + `wasm32` layouts**: MIR encodes abstract field `order` and `Layout/Rules.antt` niche rules, not hardcoded byte offsets. Compute `MIR_SIZE`, `MIR_ALIGN`, and `OFF_F*` via target-generic `const` blocks from `size_of::<usize>()`, and emit a `compile_error!` on 32-bit for any crate pinned with `#![targets("x86_64-linux")]`. Document honestly in README that 32-bit execution is function-level target-polymorphic and tested, while Rattle's `core` verdict currently assumes 64-bit `pointer_size`.
- **Semantics & runtime**: map Rattle's `Relaxed` atomics to `Acquire`/`Release`/`AcqRel` (matching `core/src/sync/atomic.rt`), `MaybeNan<f32>` to `f32`, and supply a minimal Rust runtime for allocation, aborts, and output; refuse threads and other syscalls by name.
- **Safe Rust crate boundaries**:
  - Refuse exporting public functions with `requires`, public fields mentioned in invariants, public `!Drop` (linear) types, or public generic/trait parameters whose laws a proof uses (unless sealed).
  - Guide boundary preconditions to Rattle-proved newtypes (`below!`-style macros with `TryFrom`/`Into` whose constructor checks Rattle proves automatically).
  - Wrap any call into caller-supplied Rust callbacks/closures so a panic there aborts the process (Rattle has no unwinding).
  - Support a stand-in manifest naming Rattle stand-in crates mapped to real Rust crates (such as `kio::clock`), with differential tests comparing both sides.
- **Verification & retirement**:
  - Translate and check `rattle/spike` (all 203 cases in debug `ub_checks` and release) and Rattle's `tests/first_programs` (listing refused programs and why); confirm planted translator bugs fail `ub_checks` or interpreter diffing.
  - Record source, translator, and output hashes beside committed generated Rust so `just ci` catches drift without running Rattle.
  - Retire `mir2c` and the C in `python/` (Python calls the `mir2rs` crate via `rust2-ffi` instead), **keeping `rattle/mirtext`** for MIR printing and the interpreter runner (`run.rt`).
  - State plainly in README that Rattle's proof covers MIR while `mir2rs`, boundary wrappers, stand-ins, and `rustc`/LLVM are tested.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
