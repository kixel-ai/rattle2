# [M] Add Linux io_uring shims to mir2llvm hosted runtime

## Goal

Implement Linux `io_uring` hosted runtime shims — `io_uring_setup` (including `IORING_SETUP_SINGLE_ISSUER | DEFER_TASKRUN | COOP_TASKRUN | TASKRUN_FLAG | CQSIZE`), `io_uring_enter`, `io_uring_register` (`IORING_REGISTER_PBUF_RING` / `IORING_UNREGISTER_PBUF_RING`), ring `mmap`/`munmap`, and opcodes `IORING_OP_NOP`, `IORING_OP_SENDMSG`, `IORING_OP_RECVMSG`, `IORING_OP_RECVMSG_MULTI`, `IORING_OP_POLL_ADD`, `IORING_OP_TIMEOUT`, `IORING_OP_ASYNC_CANCEL`, and `IORING_OP_FUTEX_WAIT` — in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) and [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), verified end-to-end on real `x86_64-linux` (using [[PR #672](https://github.com/kixel-ai/snek/pull/672)](/quest/m21/snek-opt-in-x64-hosted-runner.md)) and `aarch64-linux` hosts for loopback UDP, cancellation-before-unmap, and CQ reaping.

Non-goals: Linux sockets and `SCM_RIGHTS` (Part 1a of [#597](https://github.com/kixel-ai/rattle2/issues/597), split into `/quest/m21/hosted-linux-sockets-and-cmsg.md`), `seccomp` (Part 1b, [`/quest/m21/hosted-linux-seccomp-and-sockopts.md`](/quest/m21/hosted-linux-seccomp-and-sockopts.md)), the opt-in `x86_64-linux` `snek` hosted runner (split out into immediately unblocked [[PR #672](https://github.com/kixel-ai/snek/pull/672)](/quest/m21/snek-opt-in-x64-hosted-runner.md)), `std::process::Command` child-process spawning (Part 3 of [#597](https://github.com/kixel-ai/rattle2/issues/597), covered by open draft PR [#603](https://github.com/kixel-ai/rattle2/pull/603)), silently emulating unsupported `io_uring` kernel features on older Linux kernels or Darwin/macOS, modeling async kernel-shared `io_uring` ring memory in Lean+AnTT `x86-model`/`x86-user`, folding `io_uring` into [`/quest/m16/native-quic-relay.md`](/quest/m16/native-quic-relay.md), or claiming Rattle's MIR ownership proofs cover `mir2llvm` lowering or `hosted.c` C shims.

## Plan

Decided 2026-12-28 (maintainer triage of [#597](https://github.com/kixel-ai/rattle2/issues/597) and `/quest-plan` split):
- ✅ Split the opt-in `x86_64-linux` `snek` hosted-LLVM runner into standalone [[PR #672](https://github.com/kixel-ai/snek/pull/672)](/quest/m21/snek-opt-in-x64-hosted-runner.md) (`[M]`, unblocked immediately) and narrow this quest to `[M]` Linux `io_uring` shims + dual-arch verification (owning `## Closes #597` after Part 1a `hosted-linux-sockets-and-cmsg.md` and Part 3 PR [#603](https://github.com/kixel-ai/rattle2/pull/603)) (rejected: keeping the x86-64 hosted runner blocked inside an `[L]` `io_uring` quest waiting on 0-file draft PR `kixel-ai/rattle#57`; folding `io_uring` into [`/quest/m16/native-quic-relay.md`](/quest/m16/native-quic-relay.md)).
- ✅ Refuse `io_uring` syscalls at translation time on `Target::MacArm64` (matching `pipe2` in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs#L237-L238) and Part 1a's Linux-only syscalls) and surface raw Linux kernel errors (`-ENOSYS`, `-EINVAL`, `-EOPNOTSUPP`) on older Linux kernels without silent emulation (rejected: runtime `-ENOSYS` stubs on macOS; userspace fallback emulation for missing `io_uring` opcodes or flags).

Implementation steps once `Waiting` and `Required` clear (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain [`kixel-ai/rattle#57`](https://github.com/kixel-ai/rattle/pull/57)'s merge commit: if [`kixel-ai/rattle#56`](https://github.com/kixel-ai/rattle/pull/56) is already an ancestor of `#57`'s merge commit and [`/quest/m21/lower-relaxed-atomics-and-fences.md`](/quest/m21/lower-relaxed-atomics-and-fences.md) has not yet landed, land `lower-relaxed-atomics-and-fences.md` first; otherwise bump `[rattle]` in [`snek.toml`](/snek.toml) to `#57`'s merge commit and rebuild/upload per-arch `stdlib` bundles in this PR):

1. **MIR syscall dispatch & target refusal ([`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs)):**
   - Add the exact MIR syscall names and scalar signatures exported by the pinned `kixel-ai/rattle` `std::os::linux::io_uring` implementation (`io_uring_setup`, `io_uring_enter`, `io_uring_register`, plus the exact ring `mmap`/`munmap` syscall(s) decided by `kixel-ai/rattle`'s `quest/m2/linux-io-uring.md` shared-ring design gate) to `CALLS`, matching Part 1a's conventions.
   - Refuse every `io_uring` and Linux-only ring-mapping syscall at translation time on `Target::MacArm64`, naming the syscall.

2. **Linux C syscall shims & raw kernel error passthrough ([`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c)):**
   - Implement direct `result(syscall(SYS_io_uring_setup, ...))`, `result(syscall(SYS_io_uring_enter, ...))`, `result(syscall(SYS_io_uring_register, ...))`, and fd-backed ring `mmap`/`munmap` shims in the Linux `#else` block of [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c) (passing exact kernel return values and negative errno through untouched). Keep `hosted.c` strictly passthrough-only without hiding teardown logic inside `munmap`/`close` — the proven `std::os::linux::io_uring` library and `test.c` own the cancel (`IORING_OP_ASYNC_CANCEL`) → CQ reap → `munmap` → `close` sequence.
   - Pass raw kernel `-ENOSYS`, `-EINVAL`, `-EOPNOTSUPP`, and `-EPERM` (e.g. `kernel.io_uring_disabled` or seccomp-restricted containers) through cleanly for runtime feature probing — **never** silently emulate unsupported kernel features (`IORING_OP_FUTEX_WAIT` requires Linux ≥6.7, `IORING_SETUP_DEFER_TASKRUN` ≥6.1, `IORING_OP_RECVMSG_MULTI` ≥6.0, `IORING_REGISTER_PBUF_RING` / `IORING_UNREGISTER_PBUF_RING` ≥5.19).
   - Audit every `io_uring` setup/enter/register/`mmap` flag constant across x86-64 and aarch64 Linux headers (translating only bits that genuinely differ; never adding identity allowlists that break probing). Keep `<linux/io_uring.h>` `_Static_assert` checks (`io_uring_params`, `io_sqring_offsets`, `io_cqring_offsets`, `io_uring_sqe`, `io_uring_cqe`, `io_uring_buf_reg`, `io_uring_buf_ring`) in [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) rather than `hosted.c` so unrelated hosted programs still compile on hosts with older (<5.19) kernel headers.

3. **Verification on real dual-arch Linux hosts (`x86_64-linux` + `aarch64-linux`):**
   - **Proven:** 64-bit Rattle MIR buffer/ring ownership, opcode/argument guards, and teardown contracts in the pinned `kixel-ai/rattle` `std::os::linux::io_uring` and proved caller crates. Keep MIR ownership proofs strictly distinct from `mir2llvm` translation and `hosted.c` behavior.
   - **Tested only:**
     1. **Translation & refusal ([`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs)):** verify LLVM IR emission for every `io_uring` and ring-mapping syscall on `LinuxX64` and `LinuxArm64`, operand-mismatch rejection, and translation-time refusal on `MacArm64`.
     2. **C ABI, layout, and kernel lifecycle ([`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c), run via `just llvm hosted` in C17, C23, and C23 + ASan/UBSan where compatible with kernel-shared ring `mmap`):**
        - `_Static_assert` layout verification against `<linux/io_uring.h>` for `io_uring_params`, `io_sqring_offsets`, `io_cqring_offsets`, `io_uring_sqe`, `io_uring_cqe`, `io_uring_buf_reg`, and `io_uring_buf_ring` on both `x86_64-linux` and `aarch64-linux`.
        - Kernel-capability-gated exercises of `io_uring_setup` (`IORING_SETUP_SINGLE_ISSUER | DEFER_TASKRUN | COOP_TASKRUN | TASKRUN_FLAG | CQSIZE`), `NOP`, `TIMEOUT`, `POLL_ADD`, loopback UDP `SENDMSG`/`RECVMSG`/`RECVMSG_MULTI` + `PBUF_RING` replenishment, `FUTEX_WAIT` (run live on Linux ≥6.7; verify raw `-ENOSYS`/`-EINVAL` probe passthrough on older kernels), `ASYNC_CANCEL` + full CQ reaping of in-flight and multishot SQEs before ring `munmap` and fd close, and concurrent failure cleanup (partial setup/registration failures and cancellation under traffic with zero fd or mapping leaks), handling `-EPERM` (`kernel.io_uring_disabled` / seccomp) as an explicit visible skip rather than silent emulation.
        - Report which kernel features actually executed live and keep live kernel-dependent `io_uring` runs in an uncached gate (`cache = false` in `quest.toml`) so a cached pass from an older or restricted kernel cannot mask skipped checks on a 6.7+ host.
     3. **End-to-end hosted Rattle binary:**
        - Build and run an end-to-end hosted Rattle `io_uring` loopback UDP fixture (`hosted = true` in its `snek.toml`, exercising [[PR #672](https://github.com/kixel-ai/snek/pull/672)](/quest/m21/snek-opt-in-x64-hosted-runner.md) on `x86_64-linux` and confirming default native x86-64 refuses `io_uring` without silent fallback) on both `x86_64-linux` and `aarch64-linux`.
        - Update [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md) with the `io_uring` calls and kernel version requirements, and run `just ci` on both `x86_64-linux` and `aarch64-linux`.

## Waiting

- kixel-ai/rattle: `quest/m2/linux-io-uring.md` ([`kixel-ai/rattle#57`](https://github.com/kixel-ai/rattle/pull/57)) lands on `kixel-ai/rattle` `main` (with its upfront MIR shared-ring design gate resolved, which makes the exact MIR syscall names and scalar signatures provisional until it lands). Check `gh pr view 57 --repo kixel-ai/rattle --json state,mergeCommit` (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain that merge commit, bumping `snek.toml` and rebuilding per-arch `stdlib` bundles is part of this quest's Plan).

## Required

- [Add explicit opt-in x86-64 snek hosted-LLVM runner](/quest/m21/snek-opt-in-x64-hosted-runner.md) - provides the `--hosted` / `hosted = true` `x86_64-linux` hosted execution path for end-to-end `io_uring` verification

## Closes

- https://github.com/kixel-ai/rattle2/issues/597

## Related

- [Add Linux seccomp and fork-added sockopts to mir2llvm hosted runtime](/quest/m21/hosted-linux-seccomp-and-sockopts.md) - Part 1b of #597 (`seccomp` waiting on `kixel-ai/rattle#53`)
- [Run child processes in mir2llvm's hosted runtime](https://github.com/kixel-ai/rattle2/pull/603) - Part 3 of #597 (`std::process::Command`)
- [`kixel-ai/rattle#10`](https://github.com/kixel-ai/rattle/issues/10) - upstream `io_uring` MIR modeling and `std::os::linux::io_uring` wrappers (`quest/m2/linux-io-uring.md`)
- [Build an experimental native x86-64 Rattle QUIC relay](/quest/m16/native-quic-relay.md) - separate `x86_64` verified-native benchmark over `native_ffi`, kept distinct from `mir2llvm` hosted `io_uring`

## Hosts

- linux
- x86_64 - verifies x86-64 `io_uring` ABI/lifecycle and end-to-end opted-in hosted execution
- aarch64 - verifies aarch64 `io_uring` ABI/struct layouts, loopback UDP, cancellation-before-unmap, and CQ reaping on real ARM64 Linux
