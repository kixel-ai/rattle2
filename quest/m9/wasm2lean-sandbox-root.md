# [XS] Reuse rattle/sandbox.sh --root in wasm2lean/sandbox.sh

## Goal

`wasm2lean/sandbox.sh` resolves `rattle-root` via `rattle/sandbox.sh --root` instead of calling `nix build --no-link` on every invocation, avoiding dirty-tree flake re-evaluation and GC-root races.

## Plan

- Replace `root=$(nix build --no-link --print-out-paths "$repo#rattle-root")` in [`wasm2lean/sandbox.sh`](/wasm2lean/sandbox.sh) with `root=$("$repo/rattle/sandbox.sh" --root)`.
- Verify on `azure-x64` with `just wasm2lean` (Lean runs only on `azure-x64` / `azure-arm`).

## Closes

- [wasm2lean/sandbox.sh asks Nix for its root on every call](https://github.com/kixel-ai/rattle2/issues/112)

## Hosts

- linux - Lean proofs run on `azure-x64`
- x86_64
