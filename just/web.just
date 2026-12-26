# The WebAssembly of `mir2wasmgc`.

# Test `mir2wasmgc`, or only its tests with this name. `MIR2WASMGC_FAST=1` leaves Bun and Chromium out.
[group('test')]
[positional-arguments]
wasmgc-test *args:
    quest gate cargo test -p mir2wasmgc "$@"

# Compare WebAssembly GC with mir2rs and moq/js. With web, time receive and publish loops through streams and WebCodecs.
[group('bench')]
gc-bench *web:
    rattle/snek.sh upstream parity/wire
    nix shell --inputs-from . nixpkgs#binaryen --command quest gate mir2wasmgc/bench/run.py {{ web }}
