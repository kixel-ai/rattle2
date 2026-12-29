# [M] Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle

## Goal

Update [`rattle/mirtext`](/rattle/mirtext/src/main.rt), [`rattle/hosted`](/rattle/hosted/src/main.rt), [`rattle/corpus/join`](/rattle/corpus/join/src/main.rt), [`rattle/lines`](/rattle/lines/src/main.rt), [`rattle-ir`](/rattle-ir/src/pkg.rs), [`snek`](/snek) (`plan.rs`, `hosted_llvm.rs`, `ledger.rs`, and proven `snek_ledger`/`snek_plan`/`snek_builds`/`snek_standing`/`snek_runner`), [`mir2rs`](/mir2rs), and [`mir2llvm`](/mir2llvm) to parse and enforce `kixel-ai/rattle`'s authenticated `MirFile` header (`ProvedMir`/`ConditionalMir`/`UnprovedMir`), refuse `UnprovedMir` on proved builds (across both `mir2rs` and `mir2llvm`), consume `rattle verdict --mir` for conditional FFI/`asm fn` programs without requiring an x86-64 `--image`, and handle upstream `--unproved` CLI flags when bumping `[rattle].commit`.

Non-goals: implementing the upstream `MirFile` header or conditional `verdict --mir` inside `kixel-ai/rattle` (tracked in [`kixel-ai/rattle#88`](https://github.com/kixel-ai/rattle/pull/88)), consuming MIR optimization metadata (`noalias`/`inbounds`/scalarization, tracked in [`/quest/m21/mir2llvm-consume-mir-opt-metadata.md`](/quest/m21/mir2llvm-consume-mir-opt-metadata.md)), or claiming Rattle MIR proofs over unproved tools (`mirtext`, `hosted`, `corpus/join`, `lines`) or `mir2llvm`/`mir2rs` lowering.

## Plan

Decided 2026-12-28 (maintainer, `/quest-import` for [`#658`](https://github.com/kixel-ai/snek/issues/658)):
- ✅ Plan as a `[M]` `Waiting` quest in `quest/m21/` blocked on `kixel-ai/rattle#88`'s implementation landing, accurately scoping binary `MirFile` readers/writers (`rattle/mirtext`, `rattle/hosted`, `rattle/corpus/join`) plus `rattle-ir`, `snek`, proven `snek_ledger`/`snek_plan`/`snek_runner`, and `mir2llvm`, and flagging the verified `rattle bodies --unproved` vs proven `snek_ledger` conflict for `kixel-ai/rattle#88` (rejected: closing #658 as unready; folding into `mir2llvm-consume-mir-opt-metadata.md`).

Verified baseline and critical conflict to check when `Waiting` clears:
- **Where binary `MirFile` is read/written:** Binary `MirFile` parsing/writing lives in [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt#L25-L60), [`rattle/hosted/src/main.rt`](/rattle/hosted/src/main.rt#L24-L54), [`rattle/corpus/join/src/main.rt`](/rattle/corpus/join/src/main.rt#L18-L45), and [`rattle/lines/src/main.rt`](/rattle/lines/src/main.rt#L26) (written at [`L90`](/rattle/lines/src/main.rt#L90) and consumed by `mirtext program tmp/marked` in `snek/src/sandbox/marks.rs`) — **not** directly in `mir2llvm` or `mir2rs` (`rattle-ir/src/pkg.rs` and `rattle-ir/src/pkg/hosted.rs` read JSON produced by `mirtext` and `rattle/hosted`).
- **Critical `rattle bodies --unproved` vs proven `snek_ledger` conflict:** [`rattle/snek_ledger/src/command.rt`](/rattle/snek_ledger/src/command.rt#L43-L68) (`proves()`, `is_known()`) and [`snek/src/ledger.rs`](/snek/src/ledger.rs#L440-L490) (`OPTIONS`, `check_proof()`) treat `rattle bodies` **without** `--unproved` as a proof step and reject any unknown flag, while [`rattle/snek_plan/src/steps.rt`](/rattle/snek_plan/src/steps.rt#L310) (`bodies`) and [`snek/src/plan.rs`](/snek/src/plan.rs#L1087) (`bodies`) emit `rattle bodies` for every proved crate (verifying `.rtb` later inside `rattle verdict`).
  - When `kixel-ai/rattle#88`'s implementation lands, check whether `rattle bodies` requires `--unproved`:
    - **Preferred:** `kixel-ai/rattle#88` keeps `rattle bodies` free of `--unproved` (since `.rtb` is an intermediate artifact verified by `rattle verdict`, unlike `rattle mir` or `rattle object`).
    - **Otherwise:** update [`rattle/snek_ledger/src/command.rt`](/rattle/snek_ledger/src/command.rt), its AnTT specs/proofs (`rattle/snek_ledger/specs/Commands.antt`, `proofs/Commands.antt`), [`snek/src/ledger.rs`](/snek/src/ledger.rs), [`rattle/snek_plan/src/steps.rt`](/rattle/snek_plan/src/steps.rt), and [`snek/src/plan.rs`](/snek/src/plan.rs) to allow `--unproved` **strictly** on `bodies` and **never** on `interface`, `contracts`, `theorem`, `typing`, or `verdict`.

Implementation steps once `Waiting` clears (coordinate any `[rattle].commit` pin bump in [`snek.toml`](/snek.toml) and per-arch `stdlib` bundle rebuild with [`/quest/m21/lower-relaxed-atomics-and-fences.md`](/quest/m21/lower-relaxed-atomics-and-fences.md), [`/quest/m21/mir2llvm-consume-mir-opt-metadata.md`](/quest/m21/mir2llvm-consume-mir-opt-metadata.md), and [`/quest/m21/snek-opt-in-x64-hosted-runner.md`](/quest/m21/snek-opt-in-x64-hosted-runner.md) — if `kixel-ai/rattle#56` is already an ancestor of the bumped commit, land `lower-relaxed-atomics-and-fences.md` first):

1. **Binary `MirFile` header support in unproved tools ([`rattle/mirtext`](/rattle/mirtext/src/main.rt), [`rattle/hosted`](/rattle/hosted/src/main.rt), [`rattle/corpus/join`](/rattle/corpus/join/src/main.rt), [`rattle/lines`](/rattle/lines/src/main.rt)):**
   - Update `rattle/mirtext/src/main.rt` to split and validate `kixel-ai/rattle`'s `file_header::Header` (`ProvedMir`, `ConditionalMir`, `UnprovedMir`) before decoding `MirFile`, propagate the exact provenance kind (plus conditional axiom metadata if present) into the emitted `mirtext` JSON, and refuse unknown/corrupt headers loudly.
   - Update `rattle/hosted/src/main.rt` to parse the `MirFile` header (accepting `UnprovedMir` as well as proved/conditional inputs for hosted compiler/helper packages) and record provenance explicitly in hosted JSON.
   - Update `rattle/corpus/join/src/main.rt` and `rattle/lines/src/main.rt` ([`L90`](/rattle/lines/src/main.rt#L90)) to write the `UnprovedMir` header on joined `.whole` and marked `MirFile` outputs so `mirtext` and `hosted_mir` never confuse an unproved join or marked file with `ProvedMir` (and never reject `lines`'s output during `marks`).
   - Update all scripts and helpers calling `rattle mir`, `rattle bodies`, or `rattle object` for any newly required `--unproved` flag: [`rattle/hosted/pack.py`](/rattle/hosted/pack.py), [`rattle/hosted/compiler.py`](/rattle/hosted/compiler.py), [`snek/src/sandbox/tool.rs`](/snek/src/sandbox/tool.rs), [`rattle/steps.py`](/rattle/steps.py#L141), [`rattle/corpus/helpers.py`](/rattle/corpus/helpers.py#L32), [`rattle/corpus/answers.py`](/rattle/corpus/answers.py#L205) (and [`L316`](/rattle/corpus/answers.py#L316)), [`rattle/corpus/prove.py`](/rattle/corpus/prove.py#L93), [`rattle/kuic_packets_script/interpret.py`](/rattle/kuic_packets_script/interpret.py#L36), [`mir2llvm/bench/bench.py`](/mir2llvm/bench/bench.py#L308), and [`mir2llvm/tests/hosted/generate.sh`](/mir2llvm/tests/hosted/generate.sh#L13).

2. **Schema & fail-closed provenance enforcement in [`rattle-ir`](/rattle-ir/src/pkg.rs), [`mir2rs`](/mir2rs), and [`mir2llvm`](/mir2llvm):**
   - Bump `SCHEMA_VERSION` in [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs#L40) (and [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt#L28)) so `Package` and `pkg::program` surface the `MirFile` provenance (`ProvedMir` / `ConditionalMir` / `UnprovedMir`) and refuse missing/unknown provenance values.
   - Enforce `UnprovedMir` refusal by default in the shared `rattle-ir` package reader (`Package::read` / `pkg::program`) — providing an explicit opt-in reader (e.g., `pkg::unproved_program`) only for explicitly unproved callers (`snek rs emit --entries`, unproved hosted helper builds, `rattle/hosted` JSON). This guarantees **both** [`mir2rs`](/mir2rs) (`snek rs`, which relies on MIR proofs for 64-bit `unchecked_*` arithmetic per [`docs/mir2rs.md`](/docs/mir2rs.md)) and [`mir2llvm`](/mir2llvm) (proved FFI, web, and hosted builds) fail closed on `UnprovedMir`.
   - **Reconcile proved hosted builds (`hosted_package` + `check_proven`):** `Plan::hosted_package()` ([`snek/src/plan.rs`](/snek/src/plan.rs#L1888)) compiles `.hosted.json` from the joined `.whole` file (tagged `UnprovedMir` by `join`, because a verdict's MIR omits `os::thread_local::destroy_all`) and prints `HOSTED_JOINED` from `.whole` alongside `HOSTED_PROVEN` from the verdict's `ProvedMir`/`ConditionalMir`. Update `hosted_llvm::check_proven()` ([`snek/src/hosted_llvm.rs`](/snek/src/hosted_llvm.rs#L264)) so it:
     1. Parses `HOSTED_PROVEN` and requires its provenance to be `ProvedMir` (or `ConditionalMir` when conditional verdicts are requested) — never `UnprovedMir`.
     2. Compares the decoded `program` items (not raw JSON bytes including the provenance tag) of `HOSTED_JOINED` and `HOSTED_PROVEN` for exact equality.
     3. Only after that match passes, promotes the joined `.hosted.json` package's attested provenance to the verdict's provenance for `mir2llvm::Facts::ALL` — while still refusing any standalone `UnprovedMir` package without a matching verdict.

3. **Conditional `verdict --mir` without x86-64 `--image` and `--unproved` CLI flags ([`snek/src/plan.rs`](/snek/src/plan.rs), [`snek/src/hosted_llvm.rs`](/snek/src/hosted_llvm.rs), proven `snek_ledger` / `snek_plan` / `snek_builds` / `snek_standing` / `snek_runner`):**
   - Update [`snek/src/plan.rs`](/snek/src/plan.rs) (`verdict` at [`L1149`](/snek/src/plan.rs#L1149), `hosted_linked` at [`L1218`](/snek/src/plan.rs#L1218), `object` at [`L1396`](/snek/src/plan.rs#L1396), `hosted_package` at [`L1888`](/snek/src/plan.rs#L1888)) to:
     - Pass `--unproved` on `rattle object` (and `rattle mir`/`bodies` if required by upstream) and update [`rattle/snek_builds/src/foreign.rt`](/rattle/snek_builds/src/foreign.rt#L41) to match.
     - Use conditional `rattle verdict --mir` (with `--axiom`, without requiring an x86-64 `--image`) for conditional FFI/`asm fn` programs (`HostedLinked`, including `snek_runner` on ARM64/macOS) so `hosted_llvm::check_proven` ([`snek/src/hosted_llvm.rs`](/snek/src/hosted_llvm.rs#L264)) verifies conditional verdicts against joined bodies instead of dropping to `Claim::Unproved` without a verdict.
   - Update [`rattle/snek_ledger`](/rattle/snek_ledger), [`rattle/snek_plan`](/rattle/snek_plan), [`rattle/snek_builds`](/rattle/snek_builds), [`rattle/snek_standing`](/rattle/snek_standing), and [`rattle/snek_runner`](/rattle/snek_runner) (re-proving all modified/dependent Rattle crates and keeping `snek/src/plan.rs` and `snek/src/ledger.rs` in lockstep).

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** re-proved `rattle/snek_ledger`, `rattle/snek_plan`, `rattle/snek_builds`, `rattle/snek_standing`, and `rattle/snek_runner` (conditional on its 6 C axioms in `rattle/snek_runner/snek_runner.verdict.axioms`) via `just prove` / `just mir --upload`.
   - **Tested only:** unproved tools (`rattle/mirtext`, `rattle/hosted`, `rattle/corpus/join`, `rattle/lines`), `rattle-ir`, `mir2rs`, `mir2llvm`, and `snek` Rust code:
     - Positive and negative tests verifying `ProvedMir`, `ConditionalMir`, and `UnprovedMir` header round-tripping through `join`/`lines`/`mirtext`/`hosted_mir`/`rattle-ir`.
     - Explicit refusal tests proving `UnprovedMir` is rejected on proved `mir2rs` (`snek rs`) and `mir2llvm` builds, that forged/unknown headers fail closed, and that `hosted_package` + `check_proven` accepts a joined `.whole` whose `program` matches its `ProvedMir`/`ConditionalMir` verdict while rejecting mismatches or `UnprovedMir` verdicts.
     - End-to-end conditional FFI/`asm fn` `rattle verdict --mir` test on Linux `x86_64` and `aarch64` without `--image`, `just prove --executable` on ARM64, `rattle/test_runner.sh`, and full `just ci`.

## Waiting

- kixel-ai/rattle: https://github.com/kixel-ai/rattle/pull/88 (authenticated-proved-mir-export quest) must land its implementation PR in kixel-ai/rattle; verify by checking merged PRs on kixel-ai/rattle for MirFile file_header::Header (ProvedMir/ConditionalMir/UnprovedMir) and conditional verdict --mir without --image.

## Closes

- https://github.com/kixel-ai/snek/issues/658

## Related

- [Consume proved kixel-ai/rattle MIR optimization metadata in mir2llvm](/quest/m21/mir2llvm-consume-mir-opt-metadata.md) - sibling `MirFile` / `mirtext` / `rattle-ir` metadata consumer
- [Lower Order::Relaxed and ordered fences in mir2llvm, mir2rs, and mir2llvm-tv](/quest/m21/lower-relaxed-atomics-and-fences.md) - coordinate pin bump if `kixel-ai/rattle#56` is an ancestor
- [Add explicit opt-in x86-64 snek hosted-LLVM runner](/quest/m21/snek-opt-in-x64-hosted-runner.md) - shares `snek/src/hosted_llvm.rs` (`check_proven`) and `snek/src/plan.rs` (`hosted_package`)

## Hosts

- linux
- x86_64 - proves `snek_ledger`/`snek_plan`/`snek_builds`/`snek_runner`, rebuilds `x86_64` `stdlib` bundle if bumping pin, and runs `just ci`
- aarch64 - verifies conditional `verdict --mir` without `--image` on ARM64 hosted runner and runs `just ci`
