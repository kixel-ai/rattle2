# [M] Harden snek_runner process.c C-axioms, input sealing, and symlink checks

## Goal

Close verified C-axiom UB, staging-leak, panic, and sealing trust-boundary bugs in [`rattle/snek_runner`](/rattle/snek_runner) and its host setup:

1. **Fix [`rattle/snek_runner/process.c`](/rattle/snek_runner/process.c) C-axiom bugs:**
   - Eliminate the 1 MiB stack overflow (`stack = 1048576` in [`rattle/snek_runner/snek.toml`](/rattle/snek_runner/snek.toml#L8)) caused by recursive `char path[4096]` frames in `freeze_proof_files`, `freeze_inputs_inner`, and `thaw_inputs` (`process.c:52-123`) by switching to iterative directory traversal (heap worklist / `openat`/`fstatat`).
   - Fix `snek_runner_link` (`process.c:291-334`): reject embedded NUL bytes (`memchr`), refuse nonexistent source paths instead of succeeding with a dangling symlink, copy writable regular files (e.g. `0644`) instead of symlinking them writable into the staging dir, avoid creating an empty orphan `b` when `open(a)` fails in the `EXDEV` fallback, and retry `read`/`write` on `EINTR`.
   - Fix `start_at_direct` (`process.c:147-170`): reset `SIGPIPE` and signal mask to defaults (matching `start()`) and open `/dev/null` with `O_CLOEXEC` (closing the raw fd if `fd > 2`) so no leaked descriptors cross `execvpe`.
   - Guarantee `thaw` runs on post-freeze `snek_runner_spawn_at` / `process::run_at` failures (`process.rt:70-76`, `job.rt:126-143`) and before [`Store::scratch`](/snek/src/store.rs#L102-L123) drops (reordering fields or thawing explicitly in `Drop`) so `0555` `runs/<lease>/` directories never leak permanently.
2. **Fix [`rattle/snek_runner`](/rattle/snek_runner) sealing, symlink, and wire-framing gaps:**
   - Validate `records.len() == asks.len()` and no unexpected trailing bytes in [`rattle/snek_runner/src/main.rt`](/rattle/snek_runner/src/main.rt#L166-L175) before `ask::explain` (`ask.rt:345`) indexes `&records[i]`.
   - Reject symlinked `.axioms` files in [`rattle/snek_runner/src/ask.rt`](/rattle/snek_runner/src/ask.rt#L251) and [`snek/src/repo.rs`](/snek/src/repo.rs#L462) via `lstat` / `symlink_metadata().is_file()`.
   - Key `Toolchain.stdlib` in [`rattle/snek_runner/src/main.rt`](/rattle/snek_runner/src/main.rt#L135-L138) from the verified `host.manifest` digest rather than the directory-name-only `host.stdlib_hash`, verify `host.source`/`image_tools`/`checkout` bytes (or hash them directly inside `snek_runner`), and refresh `checkout/rattle/build/rattle` in [`snek/src/toolchain.rs`](/snek/src/toolchain.rs#L111-L120) whenever the stdlib bundle changes for the same Rattle commit.

Non-goals: replacing `snek_runner`'s wire protocol or retiring the Rust planner (tracked in [`/quest/m12/unify-snek-runner-and-retire-rust-decider.md`](/quest/m12/unify-snek-runner-and-retire-rust-decider.md)), or adding `Allows.antt`/`Guarantee.antt` (tracked in [`/quest/m12/allows-and-guarantee-permanent-crates.md`](/quest/m12/allows-and-guarantee-permanent-crates.md)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Rewrite `process.c` freeze/thaw iteratively, make `snek_runner_link` fail closed on nonexistent/NUL/writable regular inputs, reset `SIGPIPE` + close `/dev/null` in `start_at_direct`, thaw on error/drop, validate `records.len()`, refuse symlinked `.axioms`, and verify stdlib/checkout/sandbox digests in `snek_runner` (rejected: raising `stack` size in `snek.toml` while keeping recursive `char path[4096]`, which still overflows on deep trees; keeping `snek_runner_link`'s dangling-symlink behavior).

1. **Iterative freeze/thaw and `snek_runner_link`/`start_at_direct` fixes ([`rattle/snek_runner/process.c`](/rattle/snek_runner/process.c), [`rattle/snek_runner/process_test.c`](/rattle/snek_runner/process_test.c)):**
   - Replace recursive `char path[4096]` in `freeze_proof_files`, `freeze_inputs_inner`, and `thaw_inputs` with a heap-allocated path stack (or `openat`/`fstatat` worklist) so stack usage is `O(1)` regardless of directory depth.
   - In `snek_runner_link`, reject embedded NULs (`memchr`), call `lstat(a, &source)` and fail with `-errno` if it fails (`ENOENT` etc.); only symlink directories/symlinks, hard-link immutable `0444`/`0555` regular files, and copy writable regular files to `0444`/`0555` (matching [`snek/src/sandbox.rs`](/snek/src/sandbox.rs#L442-L463)). In the copy / `EXDEV` path, open `input` and verify `input >= 0` *before* creating `output`, retry `read`/`write` on `EINTR`, and unlink `b` on any error.
   - In `start_at_direct`, restore default `SIGPIPE` (`signal(SIGPIPE, SIG_DFL)`) and unblock signals (`sigprocmask(SIG_SETMASK, &none, NULL)`), and open `/dev/null` with `O_CLOEXEC` (closing `fd` after `dup2` if `fd > 2`).
   - Update `process_test.c` (replacing the existing test at line 66 that asserted dangling-symlink success) to test: deep directory freeze/thaw (>300 levels), `SIGPIPE` default in `SPAWN_AT`, `snek_runner_link` refusing nonexistent paths and copying `0644` regular files read-only, embedded NUL refusal, and `EXDEV`/copy error cleanup.

2. **Staging cleanup on spawn error & `Store` drop ([`rattle/snek_runner/src/process.rt`](/rattle/snek_runner/src/process.rt#L70-L76), [`rattle/snek_runner/src/job.rt`](/rattle/snek_runner/src/job.rt#L126-L143), [`snek/src/store.rs`](/snek/src/store.rs#L102-L123)):**
   - Ensure `snek_runner_spawn_at` thaws `cwd` before returning an error after `freeze_inputs(cwd)` succeeds, and ensure `Job::direct` thaws and removes `root` even when `process::run_at` fails.
   - In `Store::drop` (or via a wrapper around `scratch`), thaw `self.scratch.path()` before removing it and *before* releasing `_lock`, preventing orphaned `0555` `runs/<lease>/` directories.

3. **Sealing, `.axioms`, `records.len()`, and `checkout` freshness ([`rattle/snek_runner/src/seal.rt`](/rattle/snek_runner/src/seal.rt#L12-L79), [`rattle/snek_runner/src/main.rt`](/rattle/snek_runner/src/main.rt#L135-L175), [`rattle/snek_runner/src/ask.rt`](/rattle/snek_runner/src/ask.rt#L235-L256,L345), [`snek/src/main.rs`](/snek/src/main.rs#L705-L707), [`snek/src/repo.rs`](/snek/src/repo.rs#L462), [`snek/src/toolchain.rs`](/snek/src/toolchain.rs#L111-L120,L201)):**
   - Validate `records.len() == asks.len()` and end-of-stream in `main.rt` (returning an explicit exit-2 protocol error instead of panicking in `ask::explain`).
   - Refuse symlinked `.axioms` files in `ask.rt::foreign` and `repo.rs::foreign`.
   - Key `Toolchain.stdlib` identically in **both** [`rattle/snek_runner/src/main.rt:135-138`](/rattle/snek_runner/src/main.rt#L135-L138) and [`snek/src/main.rs:705-707`](/snek/src/main.rs#L705-L707) (required by `runner.rs:1005-1010` replay agreement) from the verified `manifest` digest when present, falling back to `stdlib_hash` only when a brand-new pin has no pre-recorded `manifest` (`toolchain.rs:201`, documenting that switching existing pins to `manifest` causes a one-time proof-receipt cache invalidation). Verify `host.checkout` (and refresh `checkout/rattle/build/rattle` in `toolchain::fetch` whenever the stdlib compiler binary differs), and verify `host.source`/`image_tools` digests rather than trusting raw stdin strings.
   - Re-prove `rattle/snek_runner`, refresh `mir/` with `just mir --upload`, and add negative tests in [`snek/src/runner/test.rs`](/snek/src/runner/test.rs) for truncated `records`, symlinked `.axioms`, and forged/stale sealing digests.

## Related

- [`/quest/m12/harden-seed-cache-and-plan-test-claims.md`](/quest/m12/harden-seed-cache-and-plan-test-claims.md) - sibling `SNEK_SEED_CACHE` and `covers::tests` hardening
- [`/quest/m12/allows-and-guarantee-permanent-crates.md`](/quest/m12/allows-and-guarantee-permanent-crates.md) - permanent crate `Allows.antt` / `Guarantee.antt` locks


## Required

- [`/quest/m12/harden-seed-cache-and-plan-test-claims.md`](/quest/m12/harden-seed-cache-and-plan-test-claims.md) - land the overlapping `snek_runner` proof and `mir/` refresh serially with this quest.

## Hosts

- x86_64 - required for the `snek_runner` proof and MIR refresh.
