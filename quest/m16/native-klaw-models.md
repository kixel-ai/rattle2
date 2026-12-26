# [M] Pin external native-Rattle klaw and port relay/native harnesses

## Goal

Once `kixel-ai/klaw` ships its pure-Rattle safety + `Fair` liveness core ([kixel-ai/klaw#156](https://github.com/kixel-ai/klaw/issues/156)), pin it in root [`snek.toml`](/snek.toml) as `[external.klaw]`, port `moq_relay`'s two-relay socket handoff model ([`generated/moq_relay/tests/handoff.rs`](/generated/moq_relay/tests/handoff.rs)) to a native `.rt` `klaw` harness proving 1:1 state-count, safety, and fair-liveness parity with Rust `klaw`, and add one native-only Rattle harness (covering `native_relay` / `native_kuic_provider` lifecycle code that `mir2rs` cannot translate) running directly inside Rattle.

Non-goals: moving the `kixel-ai/klaw` repository into `rattle2`, porting Rust-only `klaw` features (`parallel`, `catch_unwind`, `Tasks`/`Future`, `unsafe` AES hashing, `klaw-trace`, `klaw::follow`), or inventing a separate spec-to-`.rt` codegen DSL.

## Plan

Decided 2026-12-26 (maintainer, `/quest-plan`):
- ✅ Keep `kixel-ai/klaw` standalone and consume its native-Rattle core here via `[external.klaw]` (rejected: moving `kixel-ai/klaw` into `rattle2` as a monorepo; prototyping a temporary `rattle/klaw` shadow port here; keeping `klaw` Rust-only).
- ✅ Target both safety and `Fair` Tarjan-SCC liveness in the native-Rattle `klaw` core (`kixel-ai/klaw#156`) so `moq_relay` handoff achieves 1:1 parity without a DSL layer (rejected: safety-only v1; custom spec-to-`.rt`/`.antt` codegen DSL).

Steps once [kixel-ai/klaw#156](https://github.com/kixel-ai/klaw/issues/156) lands on `kixel-ai/klaw` `main`:

- **1. Pin `[external.klaw]`:**
  - Add `[external.klaw]` in root [`snek.toml`](/snek.toml) pointing to the landed `kixel-ai/klaw` commit SHA and path, verifying `snek fetch` and `snek status` resolve it cleanly via [`snek/src/external.rs`](/snek/src/external.rs).
- **2. Port `moq_relay` handoff to native `.rt` `klaw` (1:1 parity anchor):**
  - Add a native `.rt` model crate depending on `moq_handoff` / `moq_drain` and `klaw` that implements `klaw::Machine + Fair` directly over the real `.rt` relay types (no `mir2rs` wrapper in between).
  - Verify exact 1:1 parity against [`generated/moq_relay/tests/handoff.rs`](/generated/moq_relay/tests/handoff.rs): identical reachable state count, identical passing liveness verdict under weak/strong fairness, and identical broken rule + shortest counterexample/lasso for every planted `Bug::*` variant (`BothClose`, `TookEarly`, `ServesSome`, `ExitsMidway`).
- **3. Add one native-only Rattle model harness:**
  - Model a native-only Rattle protocol/lifecycle boundary that `mir2rs` refuses (such as [`rattle/native_kuic_provider`](/rattle/native_kuic_provider) key-level ownership/retirement or [`rattle/native_relay`](/rattle/native_relay) shard/lockdown state transitions with mocked pure state) using native `.rt` `klaw::Machine + Fair`, proving exhaustive finite safety + liveness directly in Rattle alongside Rattle's unbounded MIR proofs.
- **4. Verification & trust boundary:**
  - Document explicitly what is proven (Rattle 64-bit MIR of the production `.rt` crates and the native-Rattle `klaw` BFS/Tarjan core) vs. what is tested (finite-state exhaustive search under bounded model parameters, 1:1 differential parity with Rust `klaw`, and compiled executables).
  - Run `just prove` and `just ci`, and measure native Rattle execution time vs. Rust `klaw` on the `moq_relay` handoff state space.

## Waiting

- kixel-ai/klaw: [Native-Rattle klaw core (safety + Fair liveness) via standalone snek](https://github.com/kixel-ai/klaw/issues/156) lands on `kixel-ai/klaw` `main` with `Machine`, `Fair`, exact BFS `checker`, `walk`, `cover`, and Tarjan-SCC `live` passing `klaw/src/oracle.rs` parity. Check that issue `#156` is closed on `kixel-ai/klaw`.

## Related

- [Lock klaw witness traces into mir/cases.txt](/quest/m16/klaw-witness-cases.md) - unblocked Rust-side witness-locking companion
- [Build an experimental native x86-64 Rattle QUIC relay](/quest/m16/native-quic-relay.md) - primary beneficiary of native-only `.rt` model checking

## Hosts

- linux - proving and running native Rattle binaries with `[external.klaw]` requires x86-64 Linux
- x86_64
