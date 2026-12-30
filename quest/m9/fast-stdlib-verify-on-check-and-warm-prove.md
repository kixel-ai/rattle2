# [S] Restore fast stamp-cached stdlib verification on snek check and warm prove no-ops

## Goal

Eliminate PR [#706](https://github.com/kixel-ai/snek/pull/706)'s unconditional 3 GB unpacked-stdlib SHA-256 re-hash (~17 CPU-seconds / 3.8–8.5 s wall per invocation) on warm 0-step `snek prove` no-ops and steady-state `snek check` trial loops (where all dependency steps are cached and only non-reusable `Kind::Trial` steps run), while **preserving fail-closed full byte verification before any reusable step executes (`Kind::is_reusable()`, including `Interface`/`Contracts` under `snek check`)**, whenever `--no-cache`/`--write`/`--upload` runs, or whenever `snek toolchain` / `snek cache verify` checks the bundle.

Non-goals: weakening `snek_runner`'s trust boundary for written/uploaded `proven` verdicts, letting unverified `snek check` runs write reusable cache receipts that `snek prove` could hit, removing `[rattle.hosts].manifest`, or skipping full byte verification in `snek toolchain` and `snek cache verify`.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Restore stamp-cached `Seen` stdlib checks on `snek check` and avoid full 3 GB stdlib re-hashing on warm 0-step `snek prove` no-ops, while keeping full byte verification whenever any reusable proof step executes, `--no-cache` / `--write` / `--upload` runs, or `snek toolchain` / `snek cache verify` checks the bundle (rejected: keeping unconditional 3 GB stdlib hashing on every `snek check` and warm `prove` invocation).

Verified baseline on `main`:
- [`snek/src/cmd/check.rs:11`](/snek/src/cmd/check.rs#L11) opens `Host::with(..., Policy::Reuse, ...)` and [`snek/src/main.rs:605-611`](/snek/src/main.rs#L605-L611) only passes `Some(&seen)` to `toolchain::verify_files` under `Policy::OnlyLook` (`snek status`).
- [`rattle/snek_runner/src/main.rt:71-73`](/rattle/snek_runner/src/main.rt#L71-L73) unconditionally runs `library::verify(&host.stdlib, host.manifest)` (spawning 16 threads to hash all 3 GB of the unpacked stdlib in 16 MiB pieces) whenever `!only_look` — even on `snek check` trials and on warm `snek prove` calls where every step hits the cache and zero steps execute.
- **Cache-poisoning invariant ([`snek/src/plan.rs:244`](/snek/src/plan.rs#L244), [`snek/src/seen.rs:1-5`](/snek/src/seen.rs#L1-L5)):** in `Mode::Trial`, `snek check` still plans reusable dependency steps (`Kind::Interface` and `Kind::Contracts`; `Kind::is_reusable()` excludes only `Kind::Trial` and `Kind::Time`), storing their receipts under the pinned stdlib hash where a subsequent `snek prove` can reuse them. Therefore `snek check` MUST NOT run any reusable step on stamps alone.

Implementation steps:

1. **Lazy full byte verification gated on reusable execution (both Rust and `snek_runner`):**
   - On `snek check` and `snek prove` (without `--no-cache`, `--write`, or `--upload`), check unpacked stdlib and compiler stamps up front via `Seen` (refusing immediately if any stamp changed and fails byte verification).
   - Trigger full byte verification (`library::verify(&host.stdlib, host.manifest)` in [`rattle/snek_runner/src/main.rt`](/rattle/snek_runner/src/main.rt) / `toolchain::verify_files(&pins, &pins.stdlib, None)` in [`snek/src/toolchain.rs`](/snek/src/toolchain.rs)) **before executing any step with `Kind::is_reusable() == true`** (including dependency `Interface`/`Contracts` cache misses under `snek check`), AND unconditionally whenever `--no-cache`, `--write`, or `--upload` is passed.
   - Allow the stamp-cached path to skip the 3 GB byte hash **only** when zero reusable steps will execute (warm 0-step `snek prove` no-ops without `--write`/`--upload`/`--no-cache`, and steady-state `snek check` loops where every dependency step is a cache hit and only non-reusable `Kind::Trial` steps run).
   - Keep `snek toolchain` and `snek cache verify` hashing every byte unconditionally.
2. **Update trust-boundary documentation:**
   - Update the **"What you trust"** paragraph in [`docs/proving.md`](/docs/proving.md) (line 109, which currently states *"Each run checks the unpacked library, every file of it"*) and the doc comment in [`snek/src/seen.rs:1-5`](/snek/src/seen.rs#L1-L5) so they accurately state that full byte verification runs before any reusable step executes, on `--no-cache`/`--write`/`--upload`, and on `snek toolchain`/`snek cache verify`, while read-only status, warm 0-step checks, and trial-only `snek check` steps go by file stamps.
3. **Verification & measurements (proven vs tested):**
   - **Proven:** re-prove [`rattle/snek_runner`](/rattle/snek_runner) (conditional on its 6 foreign axioms) for its lazy-verify startup/dispatch check, and upload updated MIR via `just mir --upload snek_runner`.
   - **Tested only:**
     - Add a cache-poisoning negative control: damage a stdlib file while preserving its `Seen` stamp (or stubbing `Seen`), run `snek check CRATE` with an uncached dependency `contracts` step, and assert it triggers full byte verification and fails **without** writing a reusable receipt that a repaired `snek prove --write` could reuse.
     - Add tests confirming a modified stdlib file (altered stamp) fails `snek check`, `snek prove`, `snek prove --write`, and `snek cache verify`, and that steady-state trial-only `snek check` and warm 0-step `snek prove` skip the 3 GB re-hash.
     - Record 5 alternating before/after wall & CPU measurements for trial-only `snek check` and warm 0-step `snek prove` on Linux (`x86_64` and `aarch64`), and run `just ci`.

## Related

- [Close runner trust-boundary, extern-skip, and stdlib bypasses](https://github.com/kixel-ai/snek/pull/706) - introduced the unconditional 3 GB stdlib re-hash on `Policy::Reuse`
- [Unify snek_runner across all proving hosts and retire duplicate Rust planning](/quest/m12/unify-snek-runner-and-retire-rust-decider.md) - sibling runner architecture quest

## Hosts

- linux - proves `snek_runner` and measures wall/CPU savings on x86-64 and ARM64
- x86_64
- aarch64
