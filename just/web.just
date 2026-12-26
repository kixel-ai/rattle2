# The TypeScript of `mir2js` and the WebAssembly of `mir2wasmgc`.

# Test `mir2js`, or only its tests with this name. `MIR2JS_ENGINE=node` leaves Bun and Chromium out.
[group('test')]
[positional-arguments]
js-test *args:
    quest gate cargo test -p mir2js "$@"

# Test `mir2wasmgc`, or only its tests with this name. `MIR2WASMGC_FAST=1` leaves Bun and Chromium out.
[group('test')]
[positional-arguments]
wasmgc-test *args:
    quest gate cargo test -p mir2wasmgc "$@"

# Compare that TypeScript with the WebAssembly of mir2rs and with moq's own JavaScript: how fast each is, and how large.
[group('bench')]
js-bench:
    rattle/snek.sh upstream parity/wire
    quest gate mir2js/bench/run.py

# Compare the WebAssembly GC of `mir2wasmgc` with that TypeScript and with the WebAssembly of mir2rs: how large each is, how fast, and what a copy of bytes costs. With `web`, time MoQ's receive and publish loops through streams and WebCodecs instead.
gc-bench *web:
    nix shell nixpkgs#binaryen --command quest gate mir2wasmgc/bench/run.py {{ web }}
