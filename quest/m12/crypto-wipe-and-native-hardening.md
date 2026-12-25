# [S] Fix native_crypto spare-capacity plaintext leak, volatile failed-seal wipes, constant-time tag check, and udp.c send hygiene

## Goal

Fix concrete cryptographic-wipe, constant-time, and C-boundary hygiene bugs across `rattle/native_crypto`, `native`, and `stand-ins` — avoiding plaintext copies into `Vec` spare capacity on failing seals, making failed-seal wipes volatile against LLVM DSE, hardening `stand-ins::provider::is_same` against branch synthesis, zeroing `CMSG_SPACE` padding and guarding `NULL + 0` in `native/src/udp.c` — and explicitly document that pure MIR `select_unpredictable` and `Bulk::Fill` are neither constant-time nor DSE-immune.

Non-goals: adding volatile-zeroize or constant-time intrinsics to Rattle's MIR (Rattle takes no upstream contributions), making general `Bulk::Fill` volatile across codecs, changing `kuic_packet::PacketKey::encrypt`'s `()` signature, or duplicating `native/src/udp.c` receive-cmsg checks (owned by [`native-udp-gro-cmsg.md`](/quest/m12/native-udp-gro-cmsg.md)) or `stand-ins` unwind/purity fixes (owned by [`stand-ins-contract-parity.md`](/quest/m12/stand-ins-contract-parity.md)).

## Plan

Culprit PRs: [PR #99](https://github.com/kixel-ai/rattle2/pull/99) (`rattle/native_crypto/src/packet.rt`, `native/src/tls.rs`, `native/src/udp.c`), [PR #304](https://github.com/kixel-ai/rattle2/pull/304) (`stand-ins/src/provider.rs`), and [PR #184](https://github.com/kixel-ai/rattle2/pull/184) (`mir2llvm/src/intrinsic.rs::select` docs).

Decided 2026-12-25:
- ✅ Check the minimum header-protection sample length in `rattle/native_crypto/src/packet.rt::seal` **before** appending `payload` to `out` so failing seals never write plaintext into `out`'s spare capacity (rejected: copying `payload` first and trying to wipe via non-volatile `slice::fill(0)` before `truncate`, which LLVM DSE can still eliminate).
- ✅ Keep `native` and `stand-ins` dependency-free using a small `write_volatile` + `compiler_fence(Ordering::SeqCst)` wipe helper and `#[inline(never)]` + per-byte volatile/`black_box` accumulation in `is_same`, and document pure-MIR non-CT/non-volatile boundaries explicitly rather than inventing Rattle MIR intrinsics (rejected: adding `zeroize`/`subtle` workspace deps for two small helpers; making all MIR `Bulk::Fill` volatile).

Implementation:

- **Eliminate spare-capacity plaintext leak in [`rattle/native_crypto/src/packet.rt`](/rattle/native_crypto/src/packet.rt):**
  - Check `payload.len().saturating_add(keys.seal.tag_len()) < 4 + keys.hide.sample_size()` (or the equivalent `partial.header_len` bound) **before** calling `out.extend_from_copies(payload)` so a packet too short for header protection returns `false` without ever copying cleartext `payload` into `out` (upholding its doc comment *"If not, none of its payload is left there"* and avoiding wasted writes).
  - Re-prove `rattle/native_crypto` via `just prove` on x86-64 Linux (`native_crypto` is a native-only crate with no `mir/` upload).
- **Volatile failed-seal wipes ([`native/src/tls.rs`](/native/src/tls.rs), [`stand-ins/src/provider.rs`](/stand-ins/src/provider.rs)):**
  - Replace ordinary `.fill(0)` on failed packet seals (`native/src/tls.rs::PacketKey::seal` and `stand-ins/src/provider.rs::seal`) with a small volatile wipe helper (`core::ptr::write_volatile` over the slice bytes followed by `core::sync::atomic::compiler_fence(Ordering::SeqCst)`) so LLVM dead-store elimination cannot remove the zeroization if callers drop or truncate the buffer on failure.
- **Harden Retry tag comparison ([`stand-ins/src/provider.rs`](/stand-ins/src/provider.rs)):**
  - Mark `is_same(a: [u8; 16], b: [u8; 16]) -> bool` as `#[inline(never)]` and prevent LLVM short-circuit/early-exit optimization across the 16-byte XOR-OR accumulation via a volatile accumulator or per-byte `core::hint::black_box` fold + branchless zero check, matching the contract's constant-time intent without adding a crate dependency.
- **Fix remaining `rattle2_udp_send` and `NULL + 0` hygiene in [`native/src/udp.c`](/native/src/udp.c):**
  - Zero-initialize `controls[i]` (`memset(&controls[i], 0, sizeof(controls[i]))`) in `rattle2_udp_send` before `put(...)` so uninitialized stack bytes in `CMSG_SPACE` padding are never passed to `sendmmsg`.
  - Guard `bytes + it->start` / `bytes + entries[i].start` against ISO C `NULL + 0` UB when `bytes == NULL && length == 0` (`bytes ? (void *)(bytes + it->start) : NULL`) in `rattle2_udp_send` and `rattle2_udp_receive`.
- **Document MIR non-CT and non-volatile lowering boundaries ([`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs), [`rattle/GUIDE.md`](/rattle/GUIDE.md)):**
  - State clearly on `mir2llvm/src/intrinsic.rs::select` and in `rattle/GUIDE.md` (alongside `select_unpredictable`) that `select_unpredictable` / LLVM `select ... !unpredictable` is a branch-prediction hint only, NOT a constant-time side-channel primitive, and that pure MIR `Bulk::Fill` / `slice::fill` is non-volatile and subject to LLVM DSE — secret comparisons and zeroization belong in audited foreign/volatile Rust boundaries.
- **Proven vs tested & verification:**
  - **Proven:** updated `rattle/native_crypto` 64-bit MIR via `just prove` on x86-64 Linux. **Tested only:** `native/src/{tls.rs,udp.c}`, `stand-ins/src/provider.rs`, and release-mode codegen/runtime behavior.
  - Add tests verifying: failing `native_crypto::packet::seal` does not write `payload` bytes into `out`'s spare capacity; volatile wipe zeroes failed-seal slices in `native` and `stand-ins`; `is_same` passes parity tests (and inspect/verify release-mode codegen has no early-exit mismatch branch); `native/tests/contracts/udp.rs` covers zero-length `NULL` buffer calls and initialized send control buffers under ASan/UBSan.
  - Run `just ci` on x86-64 Linux.

## Related

- [Align stand-ins/provider.rs and codec.rs with Rattle contracts](/quest/m12/stand-ins-contract-parity.md) - open PR editing `stand-ins/src/provider.rs`
- [Fix native/src/udp.c UDP_GRO out-of-bounds cmsg read](/quest/m12/native-udp-gro-cmsg.md) - open PR editing `native/src/udp.c`
- [Fix mir2llvm allocator elision, target-blind scalar ABI extensions, C crossing null slices, and checked funnel shifts](/quest/m12/mir2llvm-alloc-abi-and-crossing-soundness.md) - removing `allockind("free")` also prevents `@mir2llvm_deallocate` from acting as a DSE sink

## Hosts

- linux - `rattle/native_crypto` proofs run with Rattle on x86-64 Linux
- x86_64
