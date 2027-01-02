# [M] Adopt incremental per-function verdicts and evaluate committed mir/ retirement

## Goal

Wire `kixel-ai/rattle`'s incremental per-function verdict artifacts through the proved kernel crates ([`rattle/snek_ledger`](/rattle/snek_ledger), [`rattle/snek_plan`](/rattle/snek_plan), [`rattle/snek_standing`](/rattle/snek_standing)), `snek_runner`, and `snek`'s store without weakening `nothing_is_stale` / `nothing_else_is_read`, verify direct-vs-cached verdict parity plus stale/corrupt artifact negative controls, benchmark cold and incremental proving across `azure-x64`, `azure-arm`, and macOS, and evaluate reversible retirement of committed `mir/` hashes (accounting for `x86_64-windows` `--from-mir` builds).

Non-goals: deleting committed `mir/` hashes before upstream incremental verdicts land and cross-host proving budgets are measured, breaking `x86_64-windows` `--from-mir` builds that cannot run AnTT, or weakening `snek_plan` / `snek_standing`'s proved certificate checks.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#905`](https://github.com/kixel-ai/snek/issues/905)):
- ✅ Plan as a `[M]` `Waiting` quest in `m19` gated on upstream `kixel-ai/rattle` landing incremental per-function verdicts and [`authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) (PR [`#988`](https://github.com/kixel-ai/snek/pull/988)), coordinating with [`rattle-snek-cli-proving-and-store.md`](/quest/m24/rattle-snek-cli-proving-and-store.md) so incremental caching is not implemented twice across Rust and native Rattle, and splitting any actual deletion of committed `mir/` into a reversible follow-up once cross-host measurements and Windows `--from-mir` handoff are settled (rejected: closing `#905` and dropping `VISION.md`'s anti-goal against hiding slow proofs behind committed MIR; retiring committed `mir/` ahead of upstream incrementality and Windows handoff).

Verified baseline on `main`:
- [`VISION.md`](/VISION.md) (line 32) explicitly lists *"No hiding slow proofs behind committed MIR"* as an Anti-goal.
- [`snek.toml:8`](/snek.toml#L8) points `mir-url` at `https://mir.moq.dev` for committed `rattle/*/mir/{rpkg,sources}.sha256` handoff.
- [`snek/src/store.rs:84-96`](/snek/src/store.rs#L84-L96) (`Entry`) and [`snek/src/plan.rs:1196-1237`](/snek/src/plan.rs#L1196-L1237) (`verdict()`) cache and run whole-crate / whole-program `verdict` steps only.
- [`quest/m24/README.md`](/quest/m24/README.md) (line 9) and [`quest/m24/self-host-bootstrap-and-retire-rust-snek.md`](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) (line 16) confirm `x86_64-windows` cannot run AnTT and depends on `snek fetch` + `snek build --hosted --from-mir`, so retiring committed `mir/` still requires CI-published or fetchable authenticated MIR for Windows builds.

Implementation steps:

1. **Wire incremental per-function verdict artifacts into the proved kernel (`snek_ledger`, `snek_plan`, `snek_standing`), `snek_runner`, and `snek`'s store:**
   - Once upstream [`kixel-ai/rattle` `quest/m2/incremental-per-fn-verdicts.md`](https://github.com/kixel-ai/rattle/blob/main/quest/m2/incremental-per-fn-verdicts.md) ships incremental per-function verdicts and [`authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) lands, update the step rules and theorems in [`rattle/snek_ledger`](/rattle/snek_ledger), [`rattle/snek_plan`](/rattle/snek_plan) (`nothing_is_stale` and `nothing_else_is_read` in [`rattle/snek_plan/lemmas/Current.antt`](/rattle/snek_plan/lemmas/Current.antt)), and [`rattle/snek_standing`](/rattle/snek_standing) (`nothing_is_stale` in [`rattle/snek_standing/lemmas/Current.antt`](/rattle/snek_standing/lemmas/Current.antt)), plus `rattle/snek_runner` and `snek`'s store/planner (coordinating with [`rattle-snek-cli-proving-and-store.md`](/quest/m24/rattle-snek-cli-proving-and-store.md)) to cache and reuse per-function verdict artifacts safely.
2. **Verify direct-vs-cached parity and fail-closed negative controls:**
   - Confirm identical verdicts and byte-identical MIR between cold direct proving and warm incremental proving across `snek`'s permanent crates.
   - Add negative controls proving stale, truncated, tampered, or wrong-commit per-function verdict artifacts are rejected fail-closed by `snek_runner` and `snek`.
3. **Benchmark cross-host proving and evaluate committed `mir/` retirement:**
   - Measure cold and single-function-edit incremental proving wall-clock, CPU, and peak RSS across `azure-x64`, `azure-arm`, and macOS (`aarch64-darwin`) on representative `snek`, `moq`, and `kodecs` crates.
   - Record a concrete, reversible decision on retiring committed `mir/` hashes — including the authenticated MIR delivery mechanism for `x86_64-windows` `--from-mir` builds — and spin off any committed-`mir/` deletion as a separate reversible PR once budgets pass.
4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `nothing_is_stale` and `nothing_else_is_read` in `rattle/snek_plan` and `rattle/snek_standing` (over `rattle/snek_ledger`) and Rattle MIR proofs remain **proven** by AnTT (refresh committed MIR via `just mir --upload` for modified kernel crates `snek_ledger`, `snek_plan`, `snek_standing`).
   - **Tested only:** `snek_runner` execution, store caching, direct-vs-cached parity, stale/corrupt negative controls, cross-host benchmarks, `just fix`, and `nix develop --command quest gate just ci`.

## Closes

- [Adopt incremental per-function verdicts and plan retirement of committed mir/ once CI proves directly](https://github.com/kixel-ai/snek/issues/905)

## Required

- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - prerequisite authenticated MIR handoff

## Waiting

- kixel-ai/rattle: incremental per-function verdict artifacts land on `kixel-ai/rattle` `main`, tracked in [`quest/m2/incremental-per-fn-verdicts.md`](https://github.com/kixel-ai/rattle/blob/main/quest/m2/incremental-per-fn-verdicts.md). Check `gh api repos/kixel-ai/rattle/contents/quest/m2/incremental-per-fn-verdicts.md` (404 once retired upon landing) and merged PRs referencing `incremental-per-fn-verdicts`.

## Related

- [Port snek CLI proving, runner, and store to Rattle](/quest/m24/rattle-snek-cli-proving-and-store.md) - coordinate incremental verdict store integration to avoid duplicate Rust and native-Rattle implementations
- [Self-host bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - tracks `x86_64-windows` `--from-mir` MIR handoff requirements

## Hosts

- linux - benchmarks `azure-x64` and `azure-arm`, proves `snek_runner`, and runs `just ci`
- macos - benchmarks `aarch64-darwin` cold and incremental proving
- x86_64
- aarch64
