# [M] Move snek's proof kernel to a native Rattle runner

## Goal

The part of `snek` that decides what is `proven` or `conditional` runs as a native Rattle x86-64 binary (`snek-runner`) over the 6 proven kernel crates (`snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, `snek_standing`), directly building each `Subject` and `Role`, hashing disk files, computing `is_foreign` and `is_of_program`, and executing `bwrap` sandboxes so no bug in the untrusted Rust planner or TOML parser can ever report a `trial`, `stale`, or unhashed crate as `proven`.

## Plan

Decided 2026-12-25:
- ✅ Trim the verified native-Rattle TCB to ONLY the 6 proven kernel crates (`snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, `snek_standing`) plus the proven `declares_foreign` and `modules::of_program` checks (cherry-picked from `94d15b46`), keeping TOML parsing, DAG planning, goal formatting, and external Git dep resolution in the untrusted Rust `snek` shell (rejected: keeping `snek_toml`/`snek_tables`/`snek_file`/`snek_manifest`/`snek_maker`/`snek_goals`/`snek_reads`; writing a brand-new `verdict-check` crate from scratch).
- ✅ Have the verified native Rattle `snek-runner` itself hash disk files, compute `is_foreign` and `is_of_program`, build `Subject` and `Role`, execute `bwrap` sandboxes, record step receipts in `snek_ledger`, and settle verdicts via `snek_plan` + `snek_standing` (rejected: trusting the untrusted Rust shell to execute `bwrap` and supply step receipts to a read-only verifier).
- ✅ Run `snek-runner` outside the sandbox and spawn `bwrap` directly for each step (mirroring [snek-direct-bwrap.md](/quest/m9/snek-direct-bwrap.md) so native and Rust `snek` share identical canonical sealed-spec digests and cache entries, using ~40 lines of C around `posix_spawn` and `waitpid` until Rattle has `std::process`, since [the pinned Rattle is trusted](/AGENTS.md)) (rejected: running a native decider inside a sandbox beside a Rust runner outside; running through `mir2rs`).
- ✅ Upgrade the kept kernel crates (`snek_schedule`, `snek_plan`, `snek_ledger`) off quadratic scans and deep clones in [snek-rattle-scale.md](/quest/m12/snek-rattle-scale.md) before switching the default binary so native `snek` scales cleanly to 500+ crates (rejected: switching the default first with `O(S^2)`/`O(C^2 * I^2)` loops intact).

- **Clean trust boundary (untrusted Rust planner → verified 6-crate `snek-runner`):**
  - The untrusted Rust `snek` CLI parses `snek.toml` (including `[external.*]`, `crates_dir`, `mir_url`, `[rs]`/`[js]`/`[c]`/`[oracle]`), resolves transitive crate folders, builds the candidate step plan, formats Rattle error goals (`report.rs`), and invokes `snek-runner` with the candidate plan and the user's requested command/mode and target crates.
  - **`snek-runner` builds `Subject` and `Role` itself and trusts nothing from the candidate plan:**
    1. Reads and SHA-256-hashes every crate's actual files under `src/`, `specs/`, `lemmas/`, and `proofs/` directly from disk, runs the proven `declares_foreign` check (setting `is_foreign`) and proven `modules::of_program` check (setting `File.is_of_program`, refusing the flag for any file outside `src/` or any file the library names), assembles each `Crate` (`files`, `below`, logic names) into `Subject`, and takes `Role` solely from the requested CLI mode — never from the candidate plan or its claims.
    2. Drives `snek_schedule::Schedule` (with weighted concurrency budgets matching [snek-scale-status.md](/quest/m9/snek-scale-status.md)) and executes each uncached step directly via `bwrap` (matching [snek-direct-bwrap.md](/quest/m9/snek-direct-bwrap.md)'s atomic `ld.so.cache` publication and canonical sealed-spec digest, resetting ignored signals in the ~40-line `posix_spawn`/`waitpid` C shim whose contract is an audited axiom), writing outputs to its content-addressed cache and recording receipts in `snek_ledger`.
    3. Settles every requested `(Subject, Role)` strictly via `snek_standing::settle` (for `prove`) or `snek_standing::with_record` (for `status`), exiting with 2 on `Wrong` (a bug in the untrusted Rust planner) and never recording an invalid plan.
- **Performance & coexistence:**
  - Keep hashing and cache unpacking fast in Rattle (`snek_schedule`, `snek_plan`, and `snek_ledger` scale to 500+ crates via [snek-rattle-scale.md](/quest/m12/snek-rattle-scale.md)).
  - `mir2rs`, `snek rs`, `snek test`, `snek bench`, `snek ffi`, `snek js`, `snek fetch`/`upload`, and non-x86-64 hosts stay in Rust. On x86-64 Linux, `snek` dispatches `prove`, `check`, `status`, and `explain` verdict settlement through `snek-runner`.
- **Proven vs tested & verification:**
  - **Proven** by Rattle (about its MIR, given the audited `posix_spawn`/`waitpid` C shim axiom): `snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, `snek_standing`, `declares_foreign`, and `modules::of_program` never report a `trial`, `stale`, foreign-without-axioms, or unhashed crate (including any library file falsely marked program-only) as `proven`.
  - **Tested only:** the untrusted Rust planner, `posix_spawn` C shim, `bwrap` invocation, cache/record JSON I/O, and end-to-end parity between Rust `snek` and Rattle's compiled x86-64 `snek-runner` binary on recorded and adversarial lying-planner inputs (omitted file, mislabeled `is_of_program`, swapped hash, disguised `extern`, `trial` substituted for `prove`). Switch the default on x86-64 Linux only once answers match and unchanged runs are no slower.

## Required

- [Direct bwrap sandbox launcher and decoupled sealed-spec cache key](/quest/m9/snek-direct-bwrap.md) - establishes the canonical direct `bwrap` invocation and sealed-spec digest that the native runner must match to share cache entries
- [Trim m12 native Rattle TCB to the 6 proven kernel crates](/quest/m12/snek-kernel-trim.md) - retires the 6 non-TCB `snek_*` crates and folds proven `declares_foreign` + `modules::of_program` into the 6-crate kernel
- [Eliminate quadratic loops in proven snek kernel crates](/quest/m12/snek-rattle-scale.md) - removes `O(S^2)`/`O(C^2 * I^2)` bottlenecks and adds weighted budgets before switching the default binary

## Related

- [Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - fast metadata `status` and `O(V + E)` weighted Rust baseline
- [Foreign calls](/README.md#foreign-calls) - how a verdict with foreign code is built and audited
- [Decide in Rattle what snek reads before a plan](https://github.com/kixel-ai/rattle2/pull/278) - superseded by the 6-crate kernel split

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
