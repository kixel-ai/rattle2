# [M] Expose borrowing Kept values in Node-API and React Native JSI

## Goal

Expose borrowing values (`Kept<U, R>`, such as `Reader<'a>` and `Label<'a>`) across the shared Node-API / React Native JSI binding under one documented, deterministic `[Symbol.dispose]()` borrow-lifetime contract, verified by Rattle proofs on `kept_node` and parity/GC/lifecycle/concurrency tests across Node 24, Bun, Deno, and Hermes.

Non-goals: weakening safety for ephemeral JS `Uint8Array` regions, adding `snek js` WasmGC support, or removing refusals without the full contract and test bar.

## Plan

Define and document the cross-language borrow-lifetime contract first so Node/Bun/Deno and React Native/Hermes observe identical, deterministic behavior without relying on GC finalizers for explicit disposal. Ensure no borrowed view can read freed/invalid storage, make double-dispose and use-after-dispose deterministic, and prove the runtime and generated Node-API glue in Rattle.

1. **Cross-language borrow-lifetime contract ([`docs/snek-ffi.md`](/docs/snek-ffi.md))**
   - Decided 2026-12-27 (afk, /quest-afk): Explicit `[Symbol.dispose]()` on a lender while a `Kept` holds an active borrow throws `TypeError` (`Status::Borrowed`) identically in Node/Bun/Deno and React Native/Hermes — matching Python and the existing `::free` path in [`snek-ffi/src/rattle/node.rs:719-726,776-784`](/snek-ffi/src/rattle/node.rs#L719-L726) (`call::take`). (Alternatives rejected: retiring `&Handle<T>` to `Outlived` on explicit dispose like C/Go would require redesigning `ffi_runtime`'s proven `Gate`/`Object`/`Handle` state machine and re-proving ~15 downstream FFI crates; keeping the lender readable after explicit dispose contradicts PR #477's settled decision.)
   - Dropping JS references without explicit dispose keeps the lender alive via `Handle.#item.keep` until all borrowers are disposed or finalized.
   - Double-dispose (`[Symbol.dispose]()` called twice) is a deterministic no-op; use-after-dispose throws `TypeError`; if a raw caller lets GC finalize a lender while a `Kept` lives, `ffi_runtime` retires and parks the lender's storage so later reads throw `Outlived` with zero UAF.
   - Document this contract in [`docs/snek-ffi.md`](/docs/snek-ffi.md) before lifting the refusals.

2. **Runtime: add proven `Kept::dispose` in [`rattle/ffi_runtime/src/retained.rt`](/rattle/ffi_runtime/src/retained.rt)**
   - Decided 2026-12-27 (afk, /quest-afk): Add proven `Kept::dispose(&self) -> Result<(), Status>` to [`rattle/ffi_runtime/src/retained.rt`](/rattle/ffi_runtime/src/retained.rt) that checks `users == 0` under the lock, transitions `Phase::Here(parts) -> Phase::Moved`, and calls `parts.end()` without calling `items.again()` (unlike `Kept::take`, which calls `items.again()` and would fail with `Status::Outlived`, leaking a parked lender if a raw caller let GC retire the lender before disposing the `Kept`). Return `Err(Status::Borrowed)` when `users != 0`, `Err(Status::Exclusive)` on `Phase::Used`, and `Err(Status::Moved)` on `Phase::Moved`. (Alternative rejected: reusing `Kept::take` for `::free`, which fails to release parked storage once the lender is already retired.)
   - Re-prove `ffi_runtime` and any affected downstream crates on `x86_64` Linux.

3. **Surface: lift `Kept` refusals selectively in [`snek-ffi/src/native.rs`](/snek-ffi/src/native.rs)**
   - Decided 2026-12-27 (afk, /quest-afk): Lift the blanket `function.holds` ([`snek-ffi/src/native.rs:236-238`](/snek-ffi/src/native.rs#L236-L238)) and `api.objects[*i].lifetimes > 0` ([`snek-ffi/src/native.rs:484-486`](/snek-ffi/src/native.rs#L484-L486)) refusals while keeping refusals for unsupported shapes (`Kept` inside `Option`/`Result`/compound types, non-`Sync` `Kept`, changing two `Kept`s in one call, changing a `Kept` while returning a borrow or another `Kept`, and `lifetimes > 1`).
   - For `function.keeps() == Some(arg)` when the parameter is `&[u8]` or `&str`, accept a `Vec<u8>` / `String` handle (`Use::Shared`, matching [`snek-ffi/src/abi.rs:228-235`](/snek-ffi/src/abi.rs#L228-L235)) instead of an ephemeral/detachable `Use::Region` (`Uint8Array`), so no `Kept` can ever borrow transient JS memory. Document this intentional exception to `Region` signature parity with `snek js` ([`mir2wasmgc/src/typescript.rs:83`](/mir2wasmgc/src/typescript.rs#L83)) in [`snek-ffi/src/native.rs:56`](/snek-ffi/src/native.rs#L56) and [`docs/snek-ffi.md`](/docs/snek-ffi.md). (Alternative rejected: accepting `Use::Region` for retained borrows, which is unsound once JS detaches or mutates the `ArrayBuffer`.)
   - For `Form::Struct` / `Form::Enum` `Kept` types (such as `kept::Label<'a>`), expose `split` (consuming the `Kept` into plain fields + `Slice` handle with `keep` propagated) with `Handle { make: None, split: Some(...), write: None }` and `can_make: false` in `Native::typescript` ([`snek-ffi/src/native.rs:554-555`](/snek-ffi/src/native.rs#L554-L555)) so `index.d.ts` never declares a nonexistent `make()` and `Access::Get` / `Access::New` / `Access::Clone` remain closed on [`snek-ffi/src/native.rs:172-174`](/snek-ffi/src/native.rs#L172-L174). Expose `is_kept` per type in `index.json` ([`snek-ffi/src/native.rs:609-635`](/snek-ffi/src/native.rs#L609-L635)).

4. **Proven Node-API glue in [`snek-ffi/src/rattle/node.rs`](/snek-ffi/src/rattle/node.rs)**
   - Decided 2026-12-27 (afk, /quest-afk): Reuse `Writer::retained` ([`snek-ffi/src/rattle/retained.rs`](/snek-ffi/src/rattle/retained.rs)), store `Kept<{item}, {key}_rest>` in `{raw}::Value`, set `self.writer.has_kept = true` and pass `self.writer.has_kept` to `invariants(&name, &self.writer.generics, self.writer.has_kept)` ([`snek-ffi/src/rattle/node.rs:860-863`](/snek-ffi/src/rattle/node.rs#L860-L863)), and emit `Kept` `share`/`take`/`change`/`retain`/`parts`/`viewed` paths plus `::free` calling `it.dispose()` and `end` dropping `it`. Requires zero new Node-API axioms and zero changes to [`snek-ffi/src/native/react/cpp/snek_jsi.hpp`](/snek-ffi/src/native/react/cpp/snek_jsi.hpp).

5. **JS wrapper fixes in [`snek-ffi/src/native/native.mjs`](/snek-ffi/src/native/native.mjs)**
   - Decided 2026-12-27 (afk, /quest-afk): Fix the disposal-order bug at [`snek-ffi/src/native/native.mjs:56-62`](/snek-ffi/src/native/native.mjs#L56-L62): call `free(of, raw)` BEFORE `Handle.end(this)` so a refused `Status::Borrowed` disposal leaves the lender handle intact and usable instead of permanently poisoning it (while a successful disposal still clears `#item` so double-dispose is a deterministic no-op and use-after-dispose throws `TypeError`).
   - Include `is_kept` types in both `owns` and `lends` ([`snek-ffi/src/native/native.mjs:39-40,81-95,124-137`](/snek-ffi/src/native/native.mjs#L39-L40)) so `[Symbol.dispose]()` frees them via `::free` and `wrap()` chains `[lender.raw, lender.keep]` for nested borrows (e.g. `Page -> Reader -> rest`).

6. **Proven fixture and cross-runtime tests**
   - Generate and prove `rattle/kept_node` and `rattle/kept_node_raw`, register `rattle/kept` in `glue()` of [`snek-ffi/tests/committed.rs`](/snek-ffi/tests/committed.rs) (keeping zero `unsafe` in generated glue bodies), and update [`docs/snek-ffi.md`](/docs/snek-ffi.md) + `just docs`.
   - Extend [`snek-ffi/javascript/`](/snek-ffi/javascript) tests across Node 24, Bun, Deno, and React Native/Hermes (including ASan and Linux Hermes LSan) covering:
     - nested borrows (`Page -> Reader -> rest`, `Label` split)
     - lender disposal before reader disposal (throws `TypeError`, lender remains valid) and after reader disposal (succeeds)
     - double-dispose (deterministic no-op) and use-after-dispose (deterministic `TypeError`)
     - exceptions and re-entrant getters during calls
     - GC/finalization without leaks (accounting for Hermes deferred [`snek_jsi.hpp:79-88,247`](/snek-ffi/src/native/react/cpp/snek_jsi.hpp#L79-L88) `world->lost->drop()` on the next call)
     - concurrent handles (`worker_threads` in Node + Hermes `elsewhere` thread rejection)
     - parity against [`snek-ffi/swift/kept.swift`](/snek-ffi/swift/kept.swift) and C/Go behavior (documenting the intentional explicit-dispose difference: JS/Python throw `TypeError`/`BorrowError` while C/Go retire to `Outlived`)
   - Run `just mir --upload ffi_runtime kept_node kept_node_raw` (plus any other affected MIR crates) and `nix develop --command quest gate just ci` on `x86_64` Linux.
   - **Trust base:** Rattle proves 64-bit MIR of `ffi_runtime` and `kept_node` (assuming the 18 Node-API axioms in `imports.axioms`); `mir2llvm`, `snek_jsi.hpp`, `native.mjs`, and Node/Bun/Deno/Hermes behavior are **tested** only.

## Hosts

- linux - proving `ffi_runtime` and `kept_node`/`kept_node_raw` and running `just mir --upload` require `x86_64` Linux (and Linux Hermes LSan)
- x86_64

## Closes

- https://github.com/kixel-ai/rattle2/issues/535

## Related

- [ffi-release.md](/quest/m13/ffi-release.md) - packages Node and React Native bindings
