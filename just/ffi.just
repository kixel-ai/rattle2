# What other languages call.

# Call what `snek ffi` writes for C, C++, Go and Swift, or only run these: boundary, moq_wire, slab, handles, messages, go, swift.
[group('ffi')]
snek-ffi-c *names:
    quest gate snek-ffi/test.sh {{ names }}

# Call the libraries of several crates, or only run these: moq, sessions.
[group('ffi')]
snek-ffi-libraries *names:
    quest gate snek-ffi/libraries.sh {{ names }}

# Test the Python that `snek ffi` writes, or only these crates and tests of it on the newest CPython.
[group('ffi')]
snek-ffi-python *names:
    quest gate snek-ffi/python/test.sh {{ names }}

# Compare the TypeScript and Python of rattle2-moq's library with its Rust, or only one: typescript, python.
[group('ffi')]
ffi-test *languages:
    quest gate ffi/test.sh {{ languages }}

# Compare the same calls with moq's own TypeScript, and list how that differs. It gets moq from GitHub and zod from npm.
[group('ffi')]
ffi-js:
    rattle/snek.sh upstream parity/auth
    parity/npm.sh auth zod pako
    mkdir -p .tmp/js
    rattle/snek.sh upstream parity/net
    quest gate cargo run -q --profile cache --manifest-path parity/net/Cargo.toml -- web >.tmp/js/traces.txt
    cp rattle/qmux/mir/calls.txt .tmp/js/qmux.txt
    cargo run -q --release -p rattle2-moq --example vectors -- rattle/moq_wire/mir/cases.txt >.tmp/js/vectors.jsonl
    quest gate rattle/snek.sh js moq_wire moq_auth moq_route moq_mux_core slab moq_track qmux moq_json moq_msf --out .tmp/js/core
    quest gate bun build --target=browser --format=esm parity/js/compare.ts --outfile=.tmp/js/compare.mjs
    quest gate node ffi/browser.mjs --cores .tmp/js

# Measure the TypeScript and Python of rattle2-moq: the size of the .wasm, calls and copies across the boundary, and times.
[group('bench')]
ffi-measure:
    quest gate ffi/measure.sh

# Time the same calls through what `snek ffi` writes and through rust2's Python, and count the copies of a payload.
[group('bench')]
snek-ffi-python-measure:
    quest gate snek-ffi/python/measure.sh

# Time the same calls from Rust.
[group('bench')]
ffi-bench:
    nix develop .#bench --command quest gate swole bench -- -p rattle2-moq --bench calls
