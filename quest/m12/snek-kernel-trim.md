# [M] Trim m12 native Rattle TCB to the 4 proven certificate-checker crates

## Goal

Shrink `m12`'s verified native-Rattle proof kernel to **only** the 4 already-proven certificate-checker crates ([`snek_key`](/rattle/snek_key), [`snek_ledger`](/rattle/snek_ledger), [`snek_plan`](/rattle/snek_plan), and [`snek_standing`](/rattle/snek_standing), plus a small ~30-line proven `declares_foreign` ASCII scanner) and retire the 9 non-TCB manifest/TOML/planner/scheduler/goals/reads crates (`~22k` LoC, 5 `generated/snek_*` packages, and their `parity/tests/`), keeping the exact same end-to-end security theorem while eliminating manifest-proof churn on every `snek.toml` schema addition.

Non-goals: writing the native I/O shell or switching the default binary (handled in [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md)), or weakening what `snek_standing` proves about `proven` / `conditional` verdicts.

## Plan

Decided 2026-12-25:
- ✅ Keep ONLY the 4 already-proven certificate-checker crates (`snek_key`, `snek_ledger`, `snek_plan`, `snek_standing` = 6.7k LoC) as the verified kernel and retire the 9 TOML/manifest/planner/scheduler/goals/reads crates (`snek_toml`, `snek_tables`, `snek_file`, `snek_manifest`, `snek_builds`, `snek_maker`, `snek_schedule`, `snek_goals`, plus closing [PR 278](https://github.com/kixel-ai/rattle2/pull/278)'s `snek_reads`) (rejected: rewriting a brand-new `verdict-check` crate from scratch; keeping all 13 `snek_*` crates and proving every future `snek.toml` field).
- ✅ Keep the untrusted Rust `snek` CLI for TOML parsing, DAG planning, goal formatting, and external Git dep resolution, handing an untrusted plan to the verified 4-crate native Rattle `snek-runner` that hashes disk files directly, checks `declares_foreign`, runs `bwrap`, and settles verdicts through `snek_plan` + `snek_standing` (rejected: keeping `snek_reads`; trusting an untrusted Rust shell to execute `bwrap` and supply receipts).

- **Retire the 8 landed non-TCB `rattle/snek_*` crates:**
  - Delete `rattle/snek_toml`, `rattle/snek_tables`, `rattle/snek_file`, `rattle/snek_manifest`, `rattle/snek_builds`, `rattle/snek_maker`, `rattle/snek_schedule`, and `rattle/snek_goals`.
  - Delete their `generated/snek_{toml,manifest,maker,schedule,goals}` Cargo packages, remove their `[profile.dev.package.snek_*]` entries from root [`Cargo.toml`](/Cargo.toml), remove their `parity/tests/{manifest,maker,schedule,goals}` suites from [`parity/Cargo.toml`](/parity/Cargo.toml) and `parity/tests/`, and remove their `rattle/snek_*/mir/**` entries from [`quest.toml`](/quest.toml) (also simplifying `[tests.plans]` to cover only `snek_plan` + `snek_standing` + `snek_ledger`).
  - Update [`README.md`](/README.md) to document the smaller verified kernel (`snek_key`, `snek_ledger`, `snek_plan`, `snek_standing`) and remove the retired crates' rows.
- **Add the minimal proven `declares_foreign` check to the 4-crate kernel:**
  - Embed the ~30-line proven ASCII `extern` scanner (treating any `extern` not followed by `"Rattle"` or followed by a non-ASCII byte as foreign, matching Rust `snek`) inside `snek_standing` (or `snek_plan`) so an untrusted Rust planner can never trick the verified kernel into treating a foreign-calling crate as `proven` without axioms.
  - Note: `snek_plan` and `snek_standing` already verify that every file under `src/`, `specs/`, `lemmas/`, and `proofs/` (hashed directly by the native runner) matches the sandboxed step receipts in `snek_ledger`, so neither TOML parsing nor DAG planning sits in the TCB.
- **Proven vs tested & verification:**
  - **Proven** by Rattle (64-bit MIR): all existing theorems of `snek_key`, `snek_ledger`, `snek_plan`, and `snek_standing`, plus the `declares_foreign` soundness theorem (a source without `extern` outside `"Rattle"` is classified non-foreign only when every `extern` token is `"Rattle"`).
  - **Tested only:** differential parity in `parity/tests/{ledger,plan,standing}` plus adversarial tests where a deliberately lying untrusted planner omits a source file, swaps a digest, hides an `extern "C"` block, or substitutes a `trial` step — confirming `snek_plan` / `snek_standing` refuses every one.

## Related

- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - builds the native `snek-runner` shell over this trimmed 4-crate kernel
- [Support pinned external Git Rattle dependencies in snek.toml](/quest/m9/graduate/snek-external-deps.md) - unblocked from `snek_manifest` proof churn by this trim
- [Decide in Rattle what snek reads before a plan](https://github.com/kixel-ai/rattle2/pull/278) - closed in favor of this 4-crate kernel split

## Hosts

- linux - proving the updated 4-crate kernel requires x86-64 Linux
- x86_64
