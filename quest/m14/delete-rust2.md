# [S] Remove rust2, and say what it still holds

## Goal

Nothing in this repository uses [rust2](https://github.com/kixel-ai/rust2), and the maintainer can see in one issue there whether it can be deleted.

Deleting the repository isn't part of this. That can't be undone, so it is the maintainer's own step.

## Plan

- **The web:** `rattle2-moq`'s TypeScript comes from `snek js`. Move [`ffi/test.ts`](/ffi/test.ts) and `ffi/measure.*` to it. Drop the `wasm32-wasip1` build of the bindings, and the facade in Rust that only rust2 still needed. [`snek ffi pack`](/quest/m13/ffi-release.md) packs it for npm.
- **The flake:** remove the `rust2` input and `rust2-ffi` from [`flake.nix`](/flake.nix), and what [`ffi`](/ffi) and [`snek-ffi/python/measure.sh`](/snek-ffi/python/measure.sh) still run of it. `git grep rust2` then finds only text about where code came from.
- Run `just ci` on Linux and on macOS, and build every package again.
- **The ledger:** go through [the table](/quest/m13/README.md#where-rust2s-parts-go) once more against rust2's `main`. Port or name whatever landed there since `4c9ccf9e`.
- **Who else uses it:** search the repositories of `kixel-ai`, `moq-dev` and `kixelated`. On 2026-12-23 these did:
  - `kixel-ai/code` exports `kcode-client` with `rust2-ffi`, and [plans to delete that](https://github.com/kixel-ai/code/blob/main/quest/m0/drop-wasm-client.md).
  - `moq-dev/moq` previously planned its 0.23 [bindings](https://github.com/moq-dev/moq/blob/main/quest/0.23/ffi-exporter.md) and [JavaScript](https://github.com/moq-dev/moq/blob/main/quest/0.23/rust2-wasm/README.md) on rust2. On 2026-12-25 the maintainer decided to replace both with `rattle2` ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)): `snek js` replaces `rust2-wasm` (with the web backend decision gated on [`mir2llvm-wasm32-spike.md`](/quest/m14/mir2llvm-wasm32-spike.md)), and `moq-ffi` stays on UniFFI until [`snek ffi` v2](/quest/m18/README.md) replaces UniFFI directly. Confirm those `0.23` rust2 quests are retired in `moq-dev/moq` when auditing remaining consumers.
  - `kixel-ai/quest` retired its `rust2-stable-releases.md` wait on 2026-12-25; `kixel-ai/rattle2` plans to port the lean core of `release/` (`rust2-release`) in [m20](/quest/m20/snek-release-rattle-and-publish.md) (if that quest is still open when this runs, list `release/` as still needed so the issue does not call `rust2` ready to delete before `m20` lands); our agents' rules still name `vango test`.
- File one issue in `kixel-ai/rust2` with the ledger, each user that is left, and what each needs. It calls rust2 ready to delete only if no user is left, and then recommends archiving it first, so that old pins and links still resolve.
- Update the root README index and [`docs/catalog.md`](/docs/catalog.md), which names rust2 in its table of what is trusted, and update [other languages](/docs/rust2.md#other-languages).

**Decisions**

- Decided 2026-12-23: ✅ move what we need of rust2 here, so that it can be deleted (rejected: keeping it as a dependency).
- Decided 2026-12-25: ✅ replace `moq` `0.23`'s `rust2-wasm` and `rust2-ffi` plans with `rattle2` (`snek js` now; UniFFI -> `snek ffi` v2 later) so `moq` never adopts `rust2` ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)) (rejected: decoupling while keeping `rust2` in `0.23`; blocking `0.23` bindings on `snek ffi` v2).

## Required

- [The packager](/quest/m13/ffi-release.md) - replaces rust2 for the eight native languages and provides the web npm pack target
- [Spike mir2llvm to wasm32 to replace mir2wasmgc](/quest/m14/mir2llvm-wasm32-spike.md) - settles the `snek js` web backend before porting `ffi/test.ts` and `ffi/measure.*` off rust2

## Related

- [Wire Rattle input/output checks and snek release publish](/quest/m20/snek-release-rattle-and-publish.md) - ports `rust2-release`'s lean core out of `kixel-ai/rust2`; while open, `rust2` is not ready to delete

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
