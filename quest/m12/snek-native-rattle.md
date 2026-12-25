# [M] Move snek's proof kernel to a native Rattle runner

## Goal

The part of `snek` that decides what is `proven` or `conditional` runs as a native Rattle x86-64 binary (`snek-runner`) over the 4 proven certificate-checker crates (`snek_key`, `snek_ledger`, `snek_plan`, `snek_standing`), directly hashing disk files, checking `declares_foreign`, and executing `bwrap` sandboxes so no bug in the untrusted Rust planner or TOML parser can ever report a `trial`, `stale`, or unhashed crate as `proven`.

## Plan

Decided 2026-12-25:
- ✅ Trim the verified native-Rattle TCB to ONLY the 4 proven certificate-checker crates (`snek_key`, `snek_ledger`, `snek_plan`, `snek_standing`) plus a ~30-line proven `declares_foreign` check, keeping TOML parsing, DAG planning, goal formatting, and external Git dep resolution in the untrusted Rust `snek` shell (rejected: keeping all 13 `snek_*` crates including `snek_toml`/`snek_manifest`/`snek_maker`/`snek_schedule`/`snek_goals`/`snek_reads`; writing a brand-new `verdict-check` crate from scratch).
- ✅ Have the verified native Rattle `snek-runner` itself hash disk files, execute `bwrap` sandboxes, record step receipts in `snek_ledger`, and settle verdicts via `snek_plan` + `snek_standing` (rejected: trusting the untrusted Rust shell to execute `bwrap` and pass step receipts to a read-only verifier).
- ✅ Run `snek-runner` outside the sandbox and spawn `bwrap` for each step (since [the pinned Rattle is trusted](/AGENTS.md)), using ~40 lines of C around `posix_spawn` and `waitpid` until Rattle has `std::process` (rejected: running a native decider inside a sandbox beside a Rust runner outside; running through `mir2rs`).

- **Clean trust boundary (untrusted Rust planner → verified 4-crate `snek-runner`):**
  - The untrusted Rust `snek` CLI parses `snek.toml` (including `[external.*]`, `crates_dir`, `mir_url`, `[rs]`/`[js]`/`[c]`/`[oracle]`), resolves transitive crate folders, plans candidate steps, formats Rattle error goals (`report.rs`), and invokes `snek-runner` with the candidate plan and requested `(crate, Role)` targets.
  - **`snek-runner` trusts nothing from the Rust planner:**
    1. Reads and SHA-256-hashes every crate's actual files under `src/`, `specs/`, `lemmas/`, and `proofs/` directly from disk, running the proven ~30-line ASCII `declares_foreign` check on `.rt` sources (treating any `extern` not followed by `"Rattle"` or followed by a non-ASCII byte as foreign).
    2. Executes each uncached step itself via `bwrap` (`sandbox.sh --sealed` or direct `bwrap`, resetting ignored signals in the ~40-line `posix_spawn`/`waitpid` C shim whose contract is an audited axiom) and records outputs in its content-addressed cache and `snek_ledger`.
    3. Settles every requested `(Subject, Role)` strictly via `snek_standing::settle` (for `prove`) or `snek_standing::with_record` (for `status`), exiting with 2 on `Wrong` (a bug in the untrusted Rust planner) and never recording an invalid plan.
- **Performance & coexistence:**
  - Keep hashing and cache unpacking fast in Rattle (`snek_plan` and `snek_ledger` scale cleanly once their `O(C^2 * I^2)` scans and per-transition deep clones are removed).
  - `mir2rs`, `snek rs`, `snek test`, `snek bench`, `snek ffi`, `snek js`, `snek fetch`/`upload`, and non-x86-64 hosts stay in Rust. On x86-64 Linux, `snek` dispatches `prove`, `check`, `status`, and `explain` verdict settlement through `snek-runner`.
- **Proven vs tested & verification:**
  - **Proven** by Rattle (about its MIR, given the audited `posix_spawn`/`waitpid` C shim axiom): `snek_key`, `snek_ledger`, `snek_plan`, `snek_standing`, and `declares_foreign` never report a `trial`, `stale`, foreign-without-axioms, or unhashed crate as `proven`.
  - **Tested only:** the untrusted Rust planner, `posix_spawn` C shim, `bwrap` invocation, cache/record JSON I/O, and end-to-end parity between Rust `snek` and Rattle's compiled x86-64 `snek-runner` binary on recorded and adversarial lying-planner inputs (omitted file, swapped hash, disguised `extern`, `trial` substituted for `prove`). Switch the default on x86-64 Linux only once answers match and unchanged runs are no slower.

## Required

- [Trim m12 native Rattle TCB to the 4 proven certificate-checker crates](/quest/m12/snek-kernel-trim.md) - retires the 9 non-TCB `snek_*` crates and embeds `declares_foreign` in the 4-crate kernel

## Related

- [Foreign calls](/README.md#foreign-calls) - how a verdict with foreign code is built and audited
- [Decide in Rattle what snek reads before a plan](https://github.com/kixel-ai/rattle2/pull/278) - superseded by the 4-crate kernel split

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
