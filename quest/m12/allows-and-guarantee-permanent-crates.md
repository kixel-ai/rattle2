# [S] Lock permanent snek runtime and kernel guarantees with Allows.antt and Guarantee.antt

## Goal

Add `specs/Allows.antt` effect policies across `snek`'s permanent runtime and proof-kernel crates (`mir2llvm_wide`, `ffi_runtime`, `snek_key`..`snek_standing`; `rattle/sha256` is tracked separately in [`sha256-zero-alloc-and-allows.md`](/quest/m12/sha256-zero-alloc-and-allows.md)) and `proofs/Guarantee.antt` (`main-guarantee` equality checked by `refl`) across permanent confined program binaries (plus panic-freedom locks on `native_relay` and `lockdown/probe`), so allocation bounds, zero-syscall pure kernels, and exact `main` guarantees are proven at the MIR level and cannot silently regress.

Non-goals: touching frozen shadow ports (`moq_*`, `kuic_*`, `hls*`, `webrtc_*`, `kodecs_*`), modifying `rattle/snek_runner`'s C axioms (`process.c`), restructuring `rattle/ffi_runtime`'s `KeyedMutex` locking, or claiming `Guarantee.antt` locks worker syscall confinement on programs whose `main` is `#[unconfined]`.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, refined in PR `#660` round-1 review; updated 2026-12-31 to hand off `rattle/sha256` to [`sha256-zero-alloc-and-allows.md`](/quest/m12/sha256-zero-alloc-and-allows.md)):
- ✅ Lock `snek`'s own permanent TCB/runtime crates (`mir2llvm_wide`, `ffi_runtime`, `snek_key`..`snek_standing`, `lockdown/probe`, `native_relay`) with `specs/Allows.antt` and `proofs/Guarantee.antt`, stating accurately what `Guarantee.antt` covers on confined vs `#[unconfined]` `main` functions and distinguishing lock-free `no_more` paths from `KeyedMutex`-taking paths in `ffi_runtime` (rejected: adding `Allows.antt` to frozen shadow ports; overstating `Guarantee.antt` confinement on unconfined `main`s; applying `no_more` to `KeyedMutex` paths that perform `futexes` wait/wake).

1. **Add `specs/Allows.antt` to permanent runtime & kernel crates:**
   - [`rattle/mir2llvm_wide`](/rattle/mir2llvm_wide): `""` = `no_more`, proving every wide-arithmetic helper compiled into `mir2llvm` allocates zero heap memory, never waits/wakes, and makes zero syscalls. (Skip `Guarantee.antt` here because [`rattle/mir2llvm_wide/src/main.rt:249`](/rattle/mir2llvm_wide/src/main.rt#L249) is an empty `fn main() {}` that reaches none of the 10 exported helpers; rely on `Allows.antt`, `#![total]`, and `#![never_panics]`.)
   - [`rattle/ffi_runtime`](/rattle/ffi_runtime): because `no_more` also bans `wait`/`wake` (`futexes`), while node operations lock `KeyedMutex` ([`rattle/ffi_runtime/src/node.rt:274,298`](/rattle/ffi_runtime/src/node.rt#L274)), audit with `just check ffi_runtime` and separate three tiers cleanly:
     - **`no_more`** for lock-free fast-path functions (lane/gate/borrow checks that take no `KeyedMutex` and never allocate);
     - **`fallible_allocations`** (or per-function `limited_to` permitting `futexes` while banning `maps_pages`, `unmaps_pages`, and `runs_out_of_heap`) for `KeyedMutex`-taking node/lend/cross paths, proving they never abort on OOM or make syscalls (and never map pages if `limited_to` proves cleanly);
     - **`allocations`** only for explicit allocation/parking paths (such as `handle::Handle::new` at [`rattle/ffi_runtime/src/handle.rt:81`](/rattle/ffi_runtime/src/handle.rt#L81)).
   - Six proof-kernel crates (`rattle/snek_key`, `rattle/snek_ledger`, `rattle/snek_plan`, `rattle/snek_schedule`, `rattle/snek_builds`, `rattle/snek_standing`): add `specs/Allows.antt` banning syscalls, thread spawns, and IO (`no_more` for allocation-free functions/crates, `allocations` where `Vec`/`String` are constructed).

2. **Add `proofs/Guarantee.antt` (`main-guarantee` checked by `refl`) to permanent binaries with accurate scope:**
   - Following `$R/tests/programs/allowing/frugal/proofs/Guarantee.antt` and `$R/docs/THREAT_MODEL_DETAILS.md`:
     - **Confined binaries (`rattle/snek_ledger`, `rattle/snek_plan`, `rattle/snek_schedule`, `rattle/snek_standing`):** add `proofs/Guarantee.antt` asserting `main-guarantee {𝓁} ≡ ...` by `refl`, locking exact `always = NoIo`, `may_panic`, `total`, and `limit` (`allocations` / `no_more`).
     - **`#[unconfined]` binaries ([`rattle/lockdown/probe`](/rattle/lockdown/probe), [`rattle/native_relay`](/rattle/native_relay)):** add `proofs/Guarantee.antt` locking **`may_panic = false`** only — explicitly documenting that because `main` is `#[partial] #[unconfined]`, `main-guarantee` says nothing about `setup`'s `Allows` or worker syscalls, whose confinement remains proven by the `always io` clauses (`relay::run` / `lockdown::lock`).
   - Run two negative controls (then revert): (a) loosen `#![never_panics]` or `Allows.antt` on a confined `snek_*` binary and confirm `Guarantee.antt`'s `refl` fails; (b) widen a syscall in `native_relay`'s `relay::run` `always io` proof and confirm its `io` theorem fails.

3. **Regenerate MIR, docs, and verify:**
   - Because `specs/Allows.antt` changes `sources.sha256` without changing MIR semantics, run `just mir --upload` for every affected program, update crate `README.md` `<!-- proven -->` rows accurately (never overstating `Guarantee.antt` on unconfined `main`s), run `just docs`, and pass `just ci` on Linux.
   - **Proven vs tested:** `Allows.antt` / `limited_to` effect bounds, `always io` confinement clauses, and `Guarantee.antt` `main-guarantee` equalities are **proven** by Rattle/AnTT on 64-bit MIR; `mir2rs`/`mir2llvm` translation, negative-control checks, and `just ci` execution are **tested only**.

## Related

- [Make rattle/sha256 zero-alloc with borrowed slice API and no_more Allows.antt](/quest/m12/sha256-zero-alloc-and-allows.md) - owns `rattle/sha256`'s zero-alloc API and crate-wide `no_more` `Allows.antt`
- [Spike direct mir2llvm FFI trampolines over pre-proved ffi_runtime](/docs/direct-mir2llvm-ffi-spike.md) - benefits from `ffi_runtime`'s proven lock-free `no_more` and zero-OOM-abort locked hot paths under either glue architecture
- [Build an experimental native x86-64 Rattle QUIC relay](/quest/m16/native-quic-relay.md) - uses `Guarantee.antt` for `may_panic = false` alongside `always io` worker confinement

## Hosts

- linux
- x86_64 - proves crates, checks `Guarantee.antt`, and uploads MIR
- aarch64 - verifies ARM64 proving parity and `just ci`
