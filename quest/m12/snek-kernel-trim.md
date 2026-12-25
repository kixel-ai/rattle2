# [M] Trim m12 native Rattle TCB to the 6 proven kernel crates

## Goal

Shrink `m12`'s verified native-Rattle proof kernel to **only** the 6 already-proven crates that `snek_standing` depends on ([`snek_key`](/rattle/snek_key), [`snek_ledger`](/rattle/snek_ledger), [`snek_plan`](/rattle/snek_plan), [`snek_schedule`](/rattle/snek_schedule), [`snek_builds`](/rattle/snek_builds), and [`snek_standing`](/rattle/snek_standing) = 9,577 LoC) plus the proven `declares_foreign` and `modules::of_program` checks (cherry-picked from commit `94d15b46`), and retire the 6 non-TCB manifest/TOML/planner/goals crates (`snek_toml`, `snek_tables`, `snek_file`, `snek_manifest`, `snek_maker`, `snek_goals` = 15,941 LoC, 4 `generated/snek_*` packages, and `parity/tests/{manifest,maker,goals}`), keeping every existing theorem of `snek_standing` while eliminating manifest-proof churn on every `snek.toml` schema addition.

Non-goals: writing the native I/O shell or switching the default binary (handled in [Move snek's proof kernel to a native Rattle runner](/quest/m12/snek-native-rattle.md)), or weakening what `snek_standing` proves about `proven` or `conditional` verdicts.

## Plan

Decided 2026-12-25:
- ✅ Keep ONLY the proven certificate-checker kernel (`snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, `snek_standing` — the exact transitive closure of `snek_standing`, plus proven `declares_foreign` and `modules::of_program`) and retire the non-TCB TOML/manifest/planner/goals/reads crates (`snek_toml`, `snek_tables`, `snek_file`, `snek_manifest`, `snek_maker`, `snek_goals`, plus closed [PR 278](https://github.com/kixel-ai/rattle2/pull/278)'s `snek_reads`) (rejected: rewriting a brand-new `verdict-check` crate from scratch; keeping all 13 `snek_*` crates and proving every future `snek.toml` field).
- ✅ Keep the untrusted Rust `snek` CLI for TOML parsing, DAG planning, goal formatting, and external Git dep resolution, handing a candidate plan to the verified native Rattle `snek-runner` that hashes disk files, computes `is_foreign` and `is_of_program`, builds each `Subject` and `Role`, runs `bwrap`, and settles verdicts through `snek_plan` + `snek_standing` (rejected: trusting an untrusted Rust shell to execute `bwrap` and supply receipts).

- **Retire the 6 landed non-TCB `rattle/snek_*` crates:**
  - Delete `rattle/snek_toml`, `rattle/snek_tables`, `rattle/snek_file`, `rattle/snek_manifest`, `rattle/snek_maker`, and `rattle/snek_goals` (keeping `snek_builds` and `snek_schedule`, which `rattle/snek_standing/snek.toml` directly depends on for `conditional` foreign builds and `recorded_run`).
  - Delete their 4 `generated/snek_{toml,manifest,maker,goals}` Cargo packages (keeping `generated/snek_{ledger,plan,schedule,standing}`), remove the deleted `[profile.dev.package.snek_*]` entries from root [`Cargo.toml`](/Cargo.toml), move `parity/tests/maker/checkout.rs` into `parity/tests/standing/` (where `standing/main.rs` includes it) before deleting `parity/tests/{manifest,maker,goals}` from [`parity/Cargo.toml`](/parity/Cargo.toml) and `parity/tests/` (keeping `parity/tests/{ledger,plan,schedule,standing}`), and remove the deleted `rattle/snek_*/mir/**` paths from [`quest.toml`](/quest.toml) (updating `[tests.plans]` to run `parity --test standing --test plan --test schedule --test ledger`).
  - Update [`README.md`](/README.md) to document the trimmed 6-crate verified kernel (`snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, `snek_standing`) and remove the retired crates' rows.
- **Keep proven `declares_foreign` and `modules::of_program` inside the kernel:**
  - Cherry-pick the already-proven `Foreign.*` (`foreign.rt`, 122 lines of `.rt`, `declares_foreign`), `Modules.*` (`of_program` and its helpers in `modules.rt`, proving no file named by the library or outside `src/` is ever marked program-only), `Words.*` (`words.rt`), and the `SLASH` constant from commit `94d15b46` (`rattle/snek_reads/` on the closed `quest/m12/snek-native-rattle` branch) into `snek_standing` (or `snek_plan`). Move `name_of` (from `snek_manifest`) and `Bytes` (from `snek_tables`) into the kernel and leave behind `given`, `left_out`, and the listing/image helpers that depend on retired `snek_maker::crates::Given` or `Listing`, so the kernel compiles with zero imports from the 6 retired crates while preventing an untrusted planner from disguising an `extern` declaration or omitting a library file via `File.is_of_program = true`.
  - Bring over the matching fixes from `94d15b46` (`snek/src/{repo,modules,sources}.rs` on that branch, applied to [`snek/src/repo.rs`](/snek/src/repo.rs) and [`snek/src/modules.rs`](/snek/src/modules.rs)) — treating any non-ASCII byte or vertical tab after `extern` as foreign rather than decoding Unicode letters, and returning an error instead of silently skipping a file that disappears while `snek` reads it — so Rust `snek` and the proven kernel agree on every byte.
- **Proven vs tested & verification:**
  - **Proven** by Rattle (64-bit MIR): all existing theorems of `snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, and `snek_standing`, plus the `declares_foreign` and `modules::of_program` soundness theorems.
  - **Tested only:** differential parity in `parity/tests/{ledger,plan,schedule,standing}` plus adversarial tests where a deliberately lying untrusted planner omits a source file, mislabels a library file as `is_of_program`, swaps a digest, hides an `extern "C"` block, or substitutes a `trial` step — confirming the kernel refuses every one.

## Related

- [Move snek's proof kernel to a native Rattle runner](/quest/m12/snek-native-rattle.md) - builds the native `snek-runner` shell over this trimmed 6-crate kernel
- [Support pinned external Git Rattle dependencies in snek.toml](/quest/m9/graduate/snek-external-deps.md) - unblocked from `snek_manifest` proof churn by this trim
- [Decide in Rattle what snek reads before a plan](https://github.com/kixel-ai/rattle2/pull/278) - closed in favor of this 6-crate kernel split (retaining only its proven `Foreign.*` and `Modules.*` modules)

## Hosts

- linux - proving the updated 6-crate kernel requires x86-64 Linux
- x86_64
