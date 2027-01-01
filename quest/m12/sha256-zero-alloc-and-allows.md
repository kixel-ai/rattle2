# [S] Make rattle/sha256 zero-alloc with borrowed slice API and no_more Allows.antt

## Goal

Change `rattle/sha256`'s `pub fn sha256(message: &[u8]) -> [u8; 32]` directly to a proved zero-allocation borrowed-slice API matching `specs.sha256`, lock the entire crate with `rattle/sha256/specs/Allows.antt` (`allowances = [ ("", no_more) ]`), update all in-repo callers and dependent MIR ledgers, and add boundary `#[test]` vectors so downstream `[external.sha256]` consumers (`moq-dev/robots`, `moq-dev/metrics`) can drop vendored SHA-256 forks and inherit future hardware acceleration cleanly.

Non-goals: keeping an owning `Vec<u8>` compat shim alongside a `sha256_borrowed` alias (`AGENTS.md`: no compat shims; external consumers pin by 40-char commit SHA so nothing breaks until they bump `rev`), adding a buffered streaming `Hasher` before a consumer pulls it (`initial`/`compress`/`bytes` already cover whole-block streaming), or enabling hardware SHA-NI/SHA2 dispatch here (tracked in [`adopt-wave1-fork-stdlib.md`](/quest/m21/adopt-wave1-fork-stdlib.md)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#877`](https://github.com/kixel-ai/snek/issues/877)):
- ✅ Change `pub fn sha256(message: &[u8]) -> [u8; 32]` directly rather than keeping a `Vec<u8>` compat shim alongside `sha256_borrowed` (`AGENTS.md`: no compat shims; external consumers pin by 40-char commit SHA, and locking the entire crate with `allowances = [ ("", no_more) ]` avoids `Vec::drop` and prefix-matching traps), defer a buffered streaming `Hasher` until pulled, and remove `rattle/sha256` from [`allows-and-guarantee-permanent-crates.md`](/quest/m12/allows-and-guarantee-permanent-crates.md) so the two quests do not duplicate scope (rejected: keeping an owning `Vec<u8>` compat shim; adding a speculative buffered `Hasher` without a caller).

Verified baseline on `main`:
- [`rattle/sha256/src/lib.rt:30-50`](/rattle/sha256/src/lib.rt#L30-L50): `pub fn sha256(message: Vec<u8>) -> [u8; 32]` takes ownership and pushes padding bytes onto `Vec<u8>`, requiring heap allocation and forcing callers to copy/over-allocate.
- [`rattle/sha256/specs/Lib.antt:78-82`](/rattle/sha256/specs/Lib.antt#L78-L82): `specs.sha256 : List ℕ → List ℕ` already specifies SHA-256 over a byte list, so changing the parameter to `message: &[u8]` with `ensures { result ≡ specs.sha256 message.now }` preserves the exact specification.
- Internal callers of `sha256::sha256`:
  - [`rattle/snek_key/src/request.rt:51-66`](/rattle/snek_key/src/request.rt#L51-L66) (6 calls)
  - [`rattle/snek_ledger/src/ledger.rt:44`](/rattle/snek_ledger/src/ledger.rt#L44) (`Toolchain::digest`)
  - [`rattle/snek_standing/src/names.rt:21`](/rattle/snek_standing/src/names.rt#L21) (remove `copy(list)` and unused `snek_ledger::ledger::copy` import)
  - [`rattle/snek_runner/src/entry.rt:63,112`](/rattle/snek_runner/src/entry.rt#L63) (remove `.to_vec()` copies)
  - [`rattle/snek_runner/src/library.rt:88-108`](/rattle/snek_runner/src/library.rt#L88-L108) (remove `+ 128` padding over-allocation in `hash`, pass slices to `sha256`)
  - [`rattle/snek_runner/src/disk.rt:33,83`](/rattle/snek_runner/src/disk.rt#L33), [`rattle/snek_runner/src/job.rt:145,206`](/rattle/snek_runner/src/job.rt#L145), [`rattle/snek_runner/src/seal.rt:73`](/rattle/snek_runner/src/seal.rt#L73) (`compiler.rt` uses `initial`/`compress`/`bytes` directly and needs no signature change).
- Dependent translated programs and bootstrap: `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_standing`, and the bundled `snek_runner` bootstrap ([`snek/src/bundle.rs:73-79`](/snek/src/bundle.rs#L73-L79)).

Implementation steps:

1. **Rewrite `rattle/sha256/src/lib.rt` to zero-alloc borrowed-slice `sha256(&[u8])` and update proofs:**
   - Change `pub fn sha256(message: &[u8]) -> [u8; 32]` with `ensures { result ≡ specs.sha256 message.now }`.
   - Process `full = message.len() / 64` full blocks directly via `copy_chunk_at(message, 64 * n)` and `compress(state, &block)`.
   - Construct the padded tail in 1 or 2 fixed stack `[u8; 64]` arrays: copy the remaining `rem = message.len() % 64` bytes into `tail1`, write `0x80` at `tail1[rem]`, and write `(message.len() as u64).wrapping_mul(8).to_be_bytes()` into `tail1[56..64]` when `rem < 56` (compressing once) or compress `tail1` and write the 8-byte bit length into zeroed `tail2[56..64]` (compressing twice) when `rem >= 56`.
   - Update [`rattle/sha256/proofs/Invariants.antt`](/rattle/sha256/proofs/Invariants.antt), [`rattle/sha256/proofs/Hashing.antt`](/rattle/sha256/proofs/Hashing.antt), and [`rattle/sha256/proofs/Lib.antt`](/rattle/sha256/proofs/Lib.antt) to prove the full-block + 1-or-2 stack-tail implementation equals `specs.sha256 message.now`.
2. **Lock `rattle/sha256` with `specs/Allows.antt` (`no_more`) and run a negative control:**
   - Add `rattle/sha256/specs/Allows.antt` with `("", no_more)` locking every shipped function (`sha256`, `initial`, `compress`, `schedule`, `mix`, `round`, `bytes`) to zero heap allocations, zero futexes, zero syscalls, and zero panics. Because `no_more` also bans panics ([`rattle/lock_free/specs/Allows.antt:1`](/rattle/lock_free/specs/Allows.antt#L1)) and `#[test]` functions with unproved `assert!` need `#[partial]`, place `#[test]` vectors in a dedicated `tests` module with a longer-path test-only allowance entry (or `specs/ForTests.antt`, which is excluded from production `mir/sources.sha256`) if Rattle enforces `Allows.antt` under `snek prove --tests`, while keeping `("", no_more)` intact for all shipped code.
   - Run a negative control (then revert): temporarily add a `Vec::new()` allocation inside `sha256` and confirm Rattle's prover rejects the crate under `specs/Allows.antt`.
3. **Add boundary `#[test]` vectors and update all in-repo callers:**
   - Add `#[test]` vectors in `rattle/sha256` covering lengths `0`, `1`, `55`, `56`, `63`, `64`, `65`, `119`, `120`, `128`, and multi-block FIPS 180-4 vectors, verified with `snek prove --tests sha256`.
   - Update all internal callers (`snek_key/src/request.rt`, `snek_ledger/src/ledger.rt`, `snek_standing/src/names.rt` removing `copy(list)` and its unused import, and `snek_runner/src/{disk,entry,job,library,seal}.rt` removing `.to_vec()` copies and `+ 128` padding over-allocation) and adjust any affected caller proofs (`snek_key`, `snek_ledger`, `snek_standing`).
4. **Regenerate MIR, rebuild runner bootstrap, update docs, and file downstream follow-ups:**
   - Regenerate and upload dependent MIR (`just mir --upload snek_ledger snek_plan snek_schedule snek_standing`), rebuild/verify the `snek_runner` bootstrap ([`snek/src/bundle.rs:76`](/snek/src/bundle.rs#L76), `just toolchain`), update [`rattle/sha256/README.md`](/rattle/sha256/README.md) (`<!-- proven -->` row claiming both `specs/Lib.antt` functional equivalence and `specs/Allows.antt` `no_more` zero-alloc confinement, updating prose to describe `&[u8]`), run `just docs`, and pass `just ci` on x86-64/ARM64 Linux.
   - After landing, file follow-up issues in `moq-dev/robots` and `moq-dev/metrics` citing the landed `snek` commit SHA so they can pin `[external.sha256]` and delete their vendored SHA-256 copies.
   - **Verification tiers:** `specs.sha256` functional equivalence and `specs/Allows.antt` (`no_more`) effect bounds are **proven** by Rattle/AnTT on 64-bit MIR; `snek prove --tests sha256` test-vector runs, the negative control, `mir2rs` translation of `snek_*` crates, and `just ci` are **tested only**.

## Closes

- [Add zero-alloc sha256_borrowed(&[u8]) and no_more Allows.antt to shared rattle/sha256](https://github.com/kixel-ai/snek/issues/877)

## Related

- [Lock permanent snek runtime and kernel guarantees with Allows.antt and Guarantee.antt](/quest/m12/allows-and-guarantee-permanent-crates.md) - covers the remaining permanent runtime/kernel crates after handing off `rattle/sha256` here
- [Adopt Wave 1 kixel-ai/rattle fork stdlib ops](/quest/m21/adopt-wave1-fork-stdlib.md) - downstream hardware SHA-NI/SHA2 acceleration path

## Hosts

- linux
- x86_64 - proves `sha256`, refreshes dependent MIR and `snek_runner` bootstrap, and runs `just ci`
- aarch64 - verifies ARM64 proving parity and `just ci`
