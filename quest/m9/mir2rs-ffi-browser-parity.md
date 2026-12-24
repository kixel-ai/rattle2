# [M] Export the proven auth and media cores to every language

## Goal

`rattle2-moq` gives Rust, TypeScript, Python and C the proven `moq_auth` and `moq_mux_core`, with the parameter names and documentation of the Rattle source. The TypeScript answers as `moq/js/auth` and `moq/js/hang` do, in Node and in headless Chromium.

Not in scope: publishing to npm, or replacing a package of `moq`. `moq` plans to generate its JavaScript from Rust [in 0.23](https://github.com/moq-dev/moq/blob/main/quest/0.23/rust2-wasm/README.md), and a proven core can go in there later.

## Plan

- **Types of another crate:** `mir2rs` exports a public type of a Rattle crate that the program uses, once, with the crate that exports it. Then delete the copies of `moq_lite`'s types in [`messages.rt`](/rattle/moq_wire/src/messages.rt).
- **Names and documentation:** `mirtext` prints parameter names and doc comments in `interface.txt`, and `mir2rs` writes both to the generated API, so `rust2-ffi` passes them on. Refuse a name that a target language can't have, or rename it by a rule that the README states.
- **Bindings:** add `moq_auth`'s decisions and `moq_mux_core`'s units, fragments and timestamps to [`ffi`](/ffi). Signatures, JSON and HTTP stay in the host's language. Add `qmux` if [its port](/quest/m5/kuic-mux-qmux.md) has landed by then, and don't wait for it.
- **Compare:** run the recorded inputs of [`moq_auth`](/rattle/moq_auth/moq.txt) and [`moq_mux_core`](/rattle/moq_mux_core/moq.txt), and random ones, through every language, and through `moq/js` at a pinned commit where it has the same function. List what `moq/js` does differently, and don't copy its bugs.
- Run the TypeScript suite in headless Chromium too, which nothing here does yet. Take the browser from the flake.
- Plant a swapped parameter name and a wrong discriminant, and see a test fail for each.
- Report the size of the `.wasm`, and the calls and copies for each frame, as `just ffi-measure` does.

## Closes

- [mir2rs: export a public type of another Rattle crate](https://github.com/kixel-ai/rattle2/issues/81)
- [Carry parameter names and doc comments from Rattle to the generated API](https://github.com/kixel-ai/rattle2/issues/80)
- [Give moq_mux_core's media parsers Web TypeScript bindings](https://github.com/kixel-ai/rattle2/issues/54)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
