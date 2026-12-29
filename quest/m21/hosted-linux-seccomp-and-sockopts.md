# [S] Add Linux seccomp and fork-added sockopts to mir2llvm hosted runtime

## Goal

Add `seccomp` (and any new `seccomp_get_action_avail` or `setsockopt_*`/`getsockopt_*` MIR syscalls landed by [`kixel-ai/rattle#53`](https://github.com/kixel-ai/rattle/pull/53)) to [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) and [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), with `Target::MacArm64` translation-time refusal and explicit `Target::LinuxArm64` handling for architecture-specific `seccomp` BPF filters, verified on real `x86_64-linux` (and `aarch64-linux` if target-neutral lowering is provided) including a filtered hosted program exercising documented hosted-runtime syscalls.

Non-goals: basic Linux sockets, `sendmsg`/`recvmsg` `SCM_RIGHTS`, and `prctl_set_no_new_privs` (already split out and unblocked in `/quest/m21/hosted-linux-sockets-and-cmsg.md`), Linux `io_uring` ([`/quest/m21/hosted-linux-io-uring.md`](/quest/m21/hosted-linux-io-uring.md)), Darwin/macOS emulation, or claiming MIR proofs cover `hosted.c` shims or kernel behavior.

## Plan

Decided 2026-12-28 (triage of [#597](https://github.com/kixel-ai/rattle2/issues/597) and `/quest-plan` split):
- ✅ Refuse raw-BPF `seccomp` filter installation on `Target::LinuxArm64` at translation time unless the pinned `kixel-ai/rattle` stdlib provides a target-neutral structured allowlist that lowers per target with `AUDIT_ARCH_AARCH64` and aarch64 `SYS_*` numbers (rejected: forwarding x86-64 `AUDIT_ARCH_X86_64` / x86-64 `seccomp_data.nr` BPF bytecode to an aarch64 kernel, which either mismatches every syscall or filters unrelated syscall numbers).
- ✅ Refuse all Linux-only `seccomp` and sockopt syscalls at translation time on `Target::MacArm64`, matching `pipe2` in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs#L237-L238).

Steps once `Waiting` and `Required` clear (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain [`kixel-ai/rattle#53`](https://github.com/kixel-ai/rattle/pull/53)'s merge commit: if [`kixel-ai/rattle#56`](https://github.com/kixel-ai/rattle/pull/56) is already an ancestor of `#53`'s merge commit and [`/quest/m21/lower-relaxed-atomics-and-fences.md`](/quest/m21/lower-relaxed-atomics-and-fences.md) has not yet landed, land `lower-relaxed-atomics-and-fences.md` first; otherwise bump `[rattle]` in [`snek.toml`](/snek.toml) to `#53`'s merge commit and rebuild/upload per-arch `stdlib` bundles in this PR):

1. **MIR syscall dispatch & target refusal ([`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs)):**
   - Add the exact `seccomp` (and `seccomp_get_action_avail` or new `setsockopt_*`/`getsockopt_*`) MIR syscall names and scalar signatures landed by [`kixel-ai/rattle#53`](https://github.com/kixel-ai/rattle/pull/53) to `CALLS`.
   - Refuse every added Linux-only syscall at translation time on `Target::MacArm64`, naming the syscall.
   - For `seccomp`: if `#53`'s stdlib takes a raw x86-64 BPF `sock_fprog` filter, also refuse it at translation time on `Target::LinuxArm64` (naming the syscall and target). Emit `seccomp` on `LinuxArm64` only if `#53` exposes a target-neutral structured allowlist lowered to `AUDIT_ARCH_AARCH64` and aarch64 `SYS_*` numbers.

2. **Linux C syscall shims & hosted-runtime syscall inventory ([`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md)):**
   - Implement direct `result(syscall(SYS_seccomp, ...))` (and any new sockopt shims) in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), auditing any new constants/flags across x86-64 vs aarch64 kernel headers and passing raw kernel `-ENOSYS`/`-EINVAL`/`-EPERM` through unchanged.
   - Document in [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md) the extra syscalls the `mir2llvm` hosted runtime itself makes compared to Rattle's native x86-64 compiler (`SYS_mkdirat` in `mir2llvm_sys_mkdir`, libc `fstat`/`lstat`/`fstatat`, `mmap`/`mremap`/`munmap`, `pthread_create` (`clone`/`clone3`/`futex`) in `mir2llvm_spawn`, and `atexit`/`exit_group` teardown) so callers writing `seccomp` allowlists account for hosted-runtime syscalls.

3. **Verification (proven vs tested):**
   - **Proven:** 64-bit Rattle MIR typed filter-builder invariants in pinned `kixel-ai/rattle` `std`. MIR proofs remain strictly separate from `mir2llvm` translation and `hosted.c` behavior.
   - **Tested only:**
     - **Translation & refusal ([`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs)):** verify LLVM IR emission on `LinuxX64`, `LinuxArm64` translation-time refusal for raw-BPF `seccomp` (or structured lowering if provided), operand-mismatch rejection, and `MacArm64` refusal.
     - **C ABI & kernel enforcement ([`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c)):** `prctl_set_no_new_privs` + `seccomp` filter enforcement in a forked child on `x86_64-linux` (and `aarch64-linux` only if structured allowlist lowering is used), verifying allowed vs denied syscalls (`-EPERM`/`-ENOSYS`) and exercising a filtered hosted program that allocates, spawns a thread, calls `mir2llvm_sys_mkdir`, and exits cleanly.
     - Run `just ci` on both `x86_64-linux` and `aarch64-linux`.

## Waiting

- kixel-ai/rattle: `quest/m2/linux-seccomp-and-scm-rights.md` ([`kixel-ai/rattle#53`](https://github.com/kixel-ai/rattle/pull/53)) lands on `kixel-ai/rattle` `main`. Check `gh pr view 53 --repo kixel-ai/rattle --json state,mergeCommit` (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain that merge commit, bumping `snek.toml` and rebuilding per-arch `stdlib` bundles is part of this quest's Plan).

## Related

- [mir2llvm: hosted Linux runtime support for io_uring, SCM_RIGHTS, and std::process::Command](https://github.com/kixel-ai/rattle2/issues/597) - Part 1b alongside socket/`SCM_RIGHTS` shims
- [Add Linux io_uring shims to mir2llvm hosted runtime](/quest/m21/hosted-linux-io-uring.md) - Part 2 of #597

## Hosts

- linux
- x86_64 - verifies x86-64 `seccomp` enforcement and filtered hosted-runtime tests
- aarch64 - verifies `LinuxArm64` `seccomp` refusal or structured allowlist handling on real ARM64 Linux
