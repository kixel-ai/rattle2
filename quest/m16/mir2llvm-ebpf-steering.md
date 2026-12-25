# [L] Compile proven QUIC/SRT steering filters to Linux eBPF via mir2llvm

## Goal

Add a fail-closed `bpfel` target to `mir2llvm` that compiles proven, zero-heap Rattle QUIC/SRT packet parsers and CID routers (`kuic_packet`, `kuic_tokens`) into Linux `sk_reuseport` and XDP programs verified by the real Linux eBPF verifier and parity-tested against Rattle's interpreter, establishing a proven path to replace hand-assembled BPF in `moq-dev/moq` (`kuic-sock::shard`, parked `quic-af-xdp`) and `moq-dev/moq.pro` (`rs/edge-router`).

Non-goals: cutting `moq` or `moq.pro` over to the generated BPF objects yet; modeling stateful BPF map helpers inside Rattle; adding 32-bit MCU `mir2llvm` targets; or Linux-less / Firecracker PID-1 unikernel packaging.

## Plan

Settled decisions (2026-12-24, `/quest-plan`):

- **Scope:** ✅ focus on `mir2llvm --target bpfel` for proven QUIC/SRT `sk_reuseport` + XDP steering (rejected: prototyping before locking a quest; adding a PID-1 KVM/Firecracker `native_relay` measurement quest; 32-bit MCU `mir2llvm`; drop). Why: `bpfel` is a 64-bit target (`p:64:64`) so Rattle's 64-bit proofs hold unchanged, LLVM 23.1.5 already ships `bpfel` (`mcpu=v4`), and `moq`/`moq.pro` already maintain hand-assembled BPF steering filters that benefit directly.
- **Rattle-to-BPF boundary:** ✅ pure-compute proven Rattle leaf (`alwaysinline`, zero BPF helper axioms in Rattle) linked via `llvm-link` into a thin C `sk_reuseport` + `xdp` harness owning `SEC(...)`, BPF maps, `-g` `.BTF`, and BPF helper calls (rejected: planning Stage 2 stateful `unsafe extern "Rattle"` BPF helper models now; skipping the C harness for native BTF/section emission in `mir2llvm`). Why: keeps the Rattle core 100% pure and interpreter-testable while retiring the LLVM 23 + verifier risk at ~10× smaller scope.
- **Hooks and crates:** ✅ cover both `sk_reuseport` (QUIC CID shard/SRT + SipHash steering) and `xdp` (QUIC header parse + malformed/spoofed-CID `XDP_DROP`/`XDP_PASS`) from one shared proven Rattle crate over `kuic_packet` and `kuic_tokens` (rejected: `sk_reuseport` only; adding new `u64` token-bucket rate limiters or stateless Retry cookies now). Why: exercises both real downstream hooks (`edge-router`/`kuic-sock` and future `AF_XDP`) against already-proven zero-heap protocol code without inventing new crypto or rate-limit policies.
- **Real kernel verifier testing:** ✅ gate `just ci` on Linux hosts with `/dev/kvm` via a NixOS KVM VM test (modeled on `moq.pro`'s `cdn/relay/vm/edge-router.nix`, cached when `mir2llvm` and BPF inputs do not change), while running unprivileged `bpfel` compilation, symbol/stack checks, fail-closed refusal tests, and host-interpreter parity on all hosts (rejected: separate non-CI `just bpf` recipe only; privileged host `sudo`/`bpftool` only). Why: `unprivileged_bpf_disabled = 2` blocks unprivileged host `bpf(BPF_PROG_LOAD)`, and a cached KVM VM test catches verifier regressions automatically without requiring `sudo`.
- **Verifier-compatibility and fail-closed policy:** ✅ keep `mir2llvm --target bpfel` strictly fail-closed on unsupported MIR (allocations, panics/traps, dynamic `memcpy`/`memcmp`, `dyn` dispatch, floats, SIMD, 128-bit div/rem, mutable statics, thread-locals, non-inline calls past BPF's 5-arg ABI); use proven Rattle-side zero-copy wrappers calling unmodified `kuic_packet::read_layout` (or proven equivalent) without `ConnectionId::new`'s dynamic copy, and ban LLVM inline-asm verifier barriers (rejected: lowering dynamic `Bulk::CopyNonoverlapping`/`Compare` into bounded loops in `mir2llvm`). Why: upholds `AGENTS.md`'s fail-closed translator rule and avoids fragile LLVM BPF peephole hacks.

Architecture and deliverables:

1. **Fail-closed `bpfel` mode in [`mir2llvm`](/mir2llvm):**
   - Add a `bpfel` build path targeting `bpfel` (`e-m:e-p:64:64-i64:64-i128:128-n32:64-S128`, `-mcpu=v4`), keeping `Target::ALL` unchanged for the 10 shipping native FFI platforms so `just c --target all` and `just platforms` are unaffected.
   - Emit internal callees with `ccc` + `alwaysinline` (no `fastcc`, respecting BPF's 5-register `r1`–`r5` ABI).
   - Omit `crossing.rs`'s `inttoptr(align)` empty-slice null-select guard in BPF mode so `PTR_TO_MAP_VALUE` / packet pointers never degrade to `SCALAR_VALUE`; the C harness passes non-null map pointers.
   - Refuse by name any reachable allocation (`mir2llvm_allocate*`/`reallocate`/`deallocate`), `abort`/`llvm.trap`, futex/write runtime call, `@memcmp`, dynamic-length `llvm.memcpy`/`memmove`/`memset`, `dyn` dispatch/witness table, float, SIMD, 128-bit div/rem/itofp, mutable static, thread-local, or call exceeding BPF's ABI.
   - Link the Rattle IR with a C BPF harness bitcode via `llvm-link`, run `opt -passes=default<O2>,internalize,globaldce` keeping only the BPF entrypoint symbols/maps, and emit the ELF object with `llc -mtriple=bpfel -mcpu=v4 -filetype=obj`.
2. **Proven zero-heap Rattle steering crate (`rattle/kuic_bpf`):**
   - `#![total]`, `#![never_panics]`, and `specs/Allows.antt` banning heap allocations and system calls (`no_more`).
   - Calls unmodified [`kuic_packet::read_layout`](/rattle/kuic_packet/src/decode.rt) (or a thin wrapper proven equivalent to `read_layout` if verifier bounds tracking needs an explicit offset clamp) to parse QUIC short and long headers with zero copies.
   - Implements fixed-width, zero-copy CID steering and validation proven equivalent to [`kuic_tokens::RandomConnectionIdGenerator`](/rattle/kuic_tokens/src/generator.rt) (shard byte `cid[0] % period`, generation rotation, and `0x18` SRT demux marker in `cid[3]`) and [`kuic_tokens::HashedConnectionIdGenerator`](/rattle/kuic_tokens/src/generator.rt) / [`siphash24`](/rattle/kuic_tokens/src/siphash.rt) (fixed 5-byte nonce + 3-byte tag without `ConnectionId::new`'s dynamic `copy_from_slice`), returning a flat `#[repr(C)]` routing decision (target shard, SRT/fallback, drop, pass).
   - Records interpreter cases (`calls.txt`) spanning `kuic_wire` header edge cases and `kuic_ids` shard/SRT/SipHash cases.
3. **Thin C `sk_reuseport` + `xdp` harness:**
   - Compiled with pinned LLVM 23 `clang -target bpfel -mcpu=v4 -g -O2 -emit-llvm`, providing `SEC("sk_reuseport")`, `SEC("xdp")`, `SEC("license") = "GPL"`, `-g` `.BTF` metadata, a 128-byte `BPF_MAP_TYPE_PERCPU_ARRAY` packet scratch buffer, and a `BPF_MAP_TYPE_REUSEPORT_SOCKARRAY` map.
   - `sk_reuseport` copies the UDP payload prefix via `bpf_skb_load_bytes` into the per-CPU scratch map, calls the `alwaysinline` proven Rattle decision leaf, and steers via `bpf_sk_select_reuseport`.
   - `xdp` extracts the UDP payload offset (Ethernet + IPv4/IPv6 + UDP), copies the payload prefix via `bpf_xdp_load_bytes` into the per-CPU scratch map, calls the same Rattle decision leaf, and returns `XDP_DROP` / `XDP_PASS`.
4. **Verification, CI gating, and documentation:**
   - **All hosts (`just ci`, unprivileged):** compile both `bpfel` objects, assert `llvm-nm --undefined-only` is empty, assert max BPF stack frame `<= 512` bytes (`llvm-objdump`), check fail-closed refusals by name, run host-compiled differential parity against Rattle's interpreter, and verify planted `mir2llvm` mistakes (`LessOrEqual`, `FieldOffset`) fail parity.
   - **Linux KVM hosts (`just ci` gated, cached by inputs):** add a NixOS KVM VM test (`pkgs.testers.runNixOSTest` with `qemu.forceAccel = true`) that loads both `sk_reuseport` and `xdp` `.o` files through the real Linux kernel eBPF verifier (`< 1,000,000` verified instructions, exit 0), executes `BPF_PROG_TEST_RUN` over all recorded cases checking 100% parity with Rattle's interpreter, and confirms a planted `mir2llvm` mistake fails `BPF_PROG_TEST_RUN`. Skip cleanly on non-Linux or no-KVM hosts.
   - **Report-only calibration & trust base ([`README.md`](/README.md)):** record verified instruction counts, stack bytes, JIT size, and ns/packet under `BPF_PROG_TEST_RUN`, and state explicitly what is proven (MIR totality, panic/heap/syscall freedom, and equivalence to `kuic_packet`/`kuic_tokens` on 64-bit) vs. only tested (`mir2llvm`, LLVM 23 BPF backend, C harness, and kernel verifier/execution).

## Related

- [Build an experimental native x86-64 Rattle QUIC relay](/quest/m16/native-quic-relay.md) - multi-worker native QUIC relay that pairs with proven `sk_reuseport` CID steering

## Hosts

- linux - real kernel eBPF verifier and `BPF_PROG_TEST_RUN` KVM tests require Linux with `/dev/kvm` (and Rattle proofs require x86-64 Linux)
- x86_64
