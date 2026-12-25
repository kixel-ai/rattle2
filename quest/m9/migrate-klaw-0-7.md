# [M] Migrate wait and generated model tests from klaw 0.6 to klaw 0.7

## Goal

Upgrade all `klaw` model-checking tests across [`wait`](/wait/Cargo.toml) and the six `generated/` crates ([`kuic_recovery`](/generated/kuic_recovery/Cargo.toml), [`qmux`](/generated/qmux/Cargo.toml), [`kuic_connection`](/generated/kuic_connection/Cargo.toml), [`moq_ietf_session`](/generated/moq_ietf_session/Cargo.toml), [`moq_session`](/generated/moq_session/Cargo.toml), [`moq_relay`](/generated/moq_relay/Cargo.toml)) from `klaw 0.6` to `klaw 0.7` once `klaw 0.7.0` is published on crates.io, preserving every existing safety, liveness, fairness, and state-space check without regressing test runtime or memory use.

Non-goals: changing any Rattle `.rt` source or AnTT proof, or altering the protocol invariants checked by the models.

## Plan

Decided 2026-12-25:
- ✅ Keep this quest blocked under `## Waiting` until `klaw 0.7.0` is published on crates.io ([kixel-ai/klaw#85](https://github.com/kixel-ai/klaw/pull/85)), then migrate all eight machines in seven crates in one coherent workspace bump (using the centralized workspace `klaw` dependency if [`manifest-and-flake-trims`](/quest/m9/dep-trim/manifest-and-flake-trims.md) has already landed) so `Cargo.lock` never carries two `klaw` major versions (rejected: pointing Cargo at a git commit of `klaw` before `0.7.0` publishes; rejected: migrating crates piecemeal across two `klaw` versions).

Implementation:

- **Bump dependency pins ([`Cargo.toml`](/Cargo.toml), [`wait/Cargo.toml`](/wait/Cargo.toml), and the six `generated/*/Cargo.toml` manifests):**
  - Update `klaw = "0.6"` (or `[workspace.dependencies] klaw` if centralized by [`manifest-and-flake-trims`](/quest/m9/dep-trim/manifest-and-flake-trims.md)) to `klaw = "0.7"`.
  - Keep `klaw` gated under `[target.'cfg(target_pointer_width = "64")'.dev-dependencies]` on the 64-bit `generated/` crates.
- **Port all eight `klaw` machines across seven crates (`wait/tests/{payload,tasks}.rs` plus the six `generated/` crates) to the 0.7 API (following [klaw's skill](https://github.com/kixel-ai/klaw/blob/main/skills/klaw/SKILL.md)):**
  - Move `Explore` methods into `impl Machine` and delete `type Output`.
  - Update `step` to `fn step(&self, event, cx: &mut Step<'_, Self>)`: refuse disabled transitions with `Err(Disabled)` before mutating `cx.mutate()` (or try on a clone and `cx.replace(next)`), convert `out.push(x)` to `cx.emit(|| x)`, and move output checks in `transition` to `cx.require`.
  - In [`generated/qmux/tests/endpoints.rs`](/generated/qmux/tests/endpoints.rs) (which calls `step` directly on a machine), extract an inherent stepping method called by both `Machine::step` and direct callers (or adopt the API settled by [kixel-ai/klaw#81](https://github.com/kixel-ai/klaw/issues/81)).
  - Update the six machines that declare fairness from `Fair::strong` to `Fair::fairness` returning `Fairness::{Unfair, Weak(class), Strong(class)}`, ensuring no `.live(&[])` call can panic.
  - Delete redundant `.exact()` calls (exact state matching is default in 0.7), opting into `.fingerprint()` explicitly only where a large model needs bounded memory.
  - Update history checks (`history(model).up_to(d)` or `.max_depth(d)`, `replay(&mut ReplayCx)`, `klaw::{Error, Violation, Exceeded}`), `Report` inspection (`.stats`, lazy `.witness(name)`), `.cover_quiet`/`.find_quiet`, `.parallel()`/`.threads(n)` placement before `.cover()`, `Violation::trace()` method calls, boxed `Error` payloads, and `TaskId::index()`.
- **Verification (proven vs tested):**
  - **Proven:** nothing new (no Rattle sources or MIR proofs change). **Tested only:** Rust `klaw` bounded model checkers in `wait` and `generated/*`.
  - Confirm `cargo tree --locked -d` shows a single `klaw 0.7.x` version across the workspace.
  - Run `rattle/snek.sh test` across all affected crates (`wait`, `kuic_recovery`, `qmux`, `kuic_connection`, `moq_ietf_session`, `moq_session`, `moq_relay`) in `debug`, `release`, and `asan` (verifying `moq_session`'s `model` stays well under `MOST_CPU`), and run `just ci`.

## Waiting

- kixel-ai/klaw: [chore!: release klaw 0.7.0](https://github.com/kixel-ai/klaw/pull/85) merges and `klaw 0.7.0` is published on crates.io. Check that PR `#85` is merged and `klaw 0.7.0` is available on crates.io before claiming this quest.

## Closes

- [Migrate to klaw 0.7](https://github.com/kixel-ai/rattle2/issues/324)

## Related

- [Trim Cargo features, Nix flake inputs, snek rustix, and workspace dep pins](/quest/m9/dep-trim/manifest-and-flake-trims.md) - centralizes `klaw` in root `[workspace.dependencies]` and adds the missing 64-bit cfg guard on `generated/moq_relay`
- [Bring moq_session debug range tests and release model tests under snek's CPU budget](/quest/m9/ci-speedup/moq-session-test-cpu.md) - also edits `generated/moq_session/tests/model.rs`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
