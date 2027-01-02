# [XS] Add opt-in --size to snek ffi pack --lang web and harden web size controls

## Goal

Close the web packaging and test-control gaps left by [PR #926](https://github.com/kixel-ai/snek/pull/926):

1. **Expose opt-in `--size` on `snek ffi pack --lang web`** ([`snek/src/ffi/pack.rs:212-221`](/snek/src/ffi/pack.rs#L212-L221)) forwarding `--size` to `snek js` so callers who want the `< 40 kB` `Level::Size` (`-Oz`) bundle can select it while keeping `-O3` (`Level::Speed`, 2.5–8.4× vs 1.6–5.1× in [`docs/mir2llvm.md`](/docs/mir2llvm.md)) as the unchanged default.
2. **Delete the fragile `moq_wire` budget-overrun test (`a_package_over_the_budget_is_refused`, [`mir2llvm/tests/web.rs:1246-1338`](/mir2llvm/tests/web.rs#L1246-L1338)):** `messages_fit_their_budget` (`mir2llvm/tests/web.rs:1321`) already asserts that `total - 1` is refused with `"1 bytes over the budget"`. Deleting `a_package_over_the_budget_is_refused` (and optionally moving the `total - 1` refusal check onto a permanent fixture) removes a redundant `-Oz` web build and stops future code-size improvements or `moq_wire` graduation from breaking the test.
3. **Harden `snek_ts::stripped`** ([`snek-ts/src/lib.rs:146-184`](/snek-ts/src/lib.rs#L146-L184)) so string literals, regex literals, or trailing `//` comments containing `` ` `` or `/*` cannot trigger false refusals on future edits to `web.mjs`/`shared.mjs`.

Non-goals: adding a full JS minifier to `snek js`, retiring `rattle/moq_wire` (owned by [`m14`](/quest/m14/README.md)), or changing `snek.index` custom-section format.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Expose opt-in `--size` on `snek ffi pack --lang web` (preserving `-O3` default so speed-sensitive consumers are unaffected), delete the redundant fragile `moq_wire` budget-overrun test in favor of `web.rs:1321`'s `total - 1` assertion, and harden `snek_ts::stripped` as a tiny standalone `[XS]` `m9` quest (rejected: unconditionally switching packed web defaults from `-O3` to `-Oz` without a maintainer trade-off; bundling unrelated `snek-ffi` and `snek-ts`/`mir2llvm` changes).

Implementation steps:

1. Add an opt-in `--size` flag to `snek ffi pack` forwarding `--size` to `snek js` when `--lang web` is selected (`snek/src/ffi/pack.rs:212-221`), keeping `-O3` (`Level::Speed`) as the default, with a unit/integration check confirming `--size` selects `Level::Size` and omitting it preserves `Level::Speed`.
2. Delete `a_package_over_the_budget_is_refused` in `mir2llvm/tests/web.rs` (keeping the existing `total - 1` budget refusal assertion in `messages_fit_their_budget` at line 1321, or moving that refusal check onto a permanent fixture so it does not depend on shadow-port `rattle/moq_wire`).
3. Make `snek_ts::stripped` scan string literals and `//` comments properly (instead of naive per-line `matches('`')` / `rfind("/*")`), with unit tests in `snek-ts` covering `` // don't use `foo` `` and `"/*"` strings.
4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `cargo test -p snek-ts -p mir2llvm --test web -p snek`, `just fix`, and `nix develop --command just ci`.

## Related

- [PR #926](https://github.com/kixel-ai/snek/pull/926) - introduced `Level::Size` web builds, `snek.index` custom section, and `snek_ts::stripped`

## Hosts

- linux - runs `mir2llvm/tests/web.rs` (Node/Bun/Chromium), `snek-ts`, and `just ci`
- x86_64
- aarch64
