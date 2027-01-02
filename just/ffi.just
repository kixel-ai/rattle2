# What other languages call.

# Call what `snek ffi` writes for C, C++, Go and Swift, or only run these: boundary, moq_wire, slab, async, handles, messages, go, swift.
[group('ffi')]
snek-ffi-c *names:
    quest gate snek-ffi/test.sh {{ names }}

# Race the tasks of `snek ffi` with their cancellation and shutdown from C, C++ and Go, under ThreadSanitizer.
[group('ffi')]
snek-ffi-async:
    quest gate snek-ffi/async.sh

# Call the libraries of several crates, or only run these: moq, sessions.
[group('ffi')]
snek-ffi-libraries *names:
    quest gate snek-ffi/libraries.sh {{ names }}

# Test the Python that `snek ffi` writes, or only these crates and tests of it on the newest CPython.
[group('ffi')]
snek-ffi-python *names:
    quest gate snek-ffi/python/test.sh {{ names }}

# Race the asynchronous calls of the Python that `snek ffi` writes with their cancellation, shutdown and forks under ThreadSanitizer, or only run these tests.
[group('ffi')]
snek-ffi-python-tsan *names:
    quest gate snek-ffi/python/tsan.sh {{ names }}

# Replay generated JNI bindings on HotSpot, including the Java caller, close races and coroutines.
[group('ffi')]
snek-ffi-kotlin *names:
    quest gate cargo build -q -p snek -p snek-ffi --bin snek --example replay
    SNEK_BIN="${CARGO_TARGET_DIR:-target}/debug/snek" SNEK_FFI_REPLAY="${CARGO_TARGET_DIR:-target}/debug/examples/replay" nix develop .#kotlin --command quest gate snek-ffi/kotlin/test.sh {{ names }}

# The Android system image and KVM are only needed for this recipe.
[group('ffi')]
snek-ffi-kotlin-android:
    just snek-ffi-kotlin android

# Compare the ten calls in the binding table on HotSpot or, with android, in the ART emulator.
[group('bench')]
snek-ffi-kotlin-measure runtime="hotspot":
    quest gate cargo build -q -p snek
    SNEK_BIN="${CARGO_TARGET_DIR:-target}/debug/snek" nix develop .#kotlin --command quest gate snek-ffi/kotlin/measure.sh {{ quote(runtime) }}

# Test what `snek ffi` writes for Node, Bun and Deno, or only one part: replay, misuse, kept, tasks, consumer.
[group('ffi')]
snek-ffi-javascript *parts:
    quest gate snek-ffi/javascript/test.sh {{ parts }}

# Have every language call random APIs of Rattle, and compare the answers with its interpreter, on Linux. `--seeds N` or `--minutes M` makes it longer, `--lang c,web` takes only those, and `--start SEED` runs one again.
[group('ffi')]
[positional-arguments]
fuzz-ffi *args:
    quest gate snek-ffi-fuzz/run.sh "$@"

# Pack a crate by `snek ffi pack` in two new checkouts, and compare the bytes: all native languages and targets, or those of these arguments.
[group('ffi')]
ffi-release crate="slab" *args:
    quest gate rattle/snek.sh fetch
    quest gate ffi/release/reproduce.sh {{ crate }} {{ args }}

# Install the packages of `moq_wire` outside of this checkout, and make the recorded calls with each, or only those of these languages.
[group('ffi')]
ffi-release-consume *languages:
    quest gate cargo build -q -p snek
    SNEK_BIN=$(realpath "${CARGO_TARGET_DIR:-target}/debug/snek") rattle/snek.sh fetch moq_wire moq_wire_c moq_wire_kt moq_wire_node moq_wire_py {{ if languages =~ "swift" { "slab slab_c" } else if languages != "" { "" } else if os() == "macos" { "slab slab_c" } else { "" } }}
    SNEK_BIN=$(realpath "${CARGO_TARGET_DIR:-target}/debug/snek") quest gate ffi/release/consume.sh {{ languages }}

# Compare the TypeScript and Python of snek-moq's library with its Rust, or only one: typescript, python.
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
    parity/npm.sh net pako
    quest gate cargo run -q --profile cache --manifest-path parity/net/Cargo.toml -- web-wire >.tmp/js/wire.jsonl
    quest gate cargo run -q --profile cache --manifest-path parity/net/Cargo.toml -- web >.tmp/js/traces.txt
    cp rattle/qmux/mir/calls.txt .tmp/js/qmux.txt
    cp rattle/moq_route/mir/calls.txt .tmp/js/route.txt
    node -e 'process.stdout.write(JSON.stringify(require("./.tmp/auth/moq/rs/moq-auth/tests/corpus.json").grants))' >.tmp/js/grants.json
    rattle/snek.sh upstream parity/json
    parity/npm.sh json pako
    rattle/snek.sh upstream parity/msf
    parity/npm.sh msf zod pako
    cp rattle/moq_json/mir/cases.txt .tmp/js/json-cases.txt
    cp rattle/moq_msf/mir/cases.txt .tmp/js/msf-cases.txt
    quest gate cargo run --profile fuzz --manifest-path parity/json/Cargo.toml -- scripts 1000 >.tmp/js/json-scripts.jsonl
    quest gate cargo run --profile fuzz --manifest-path parity/msf/Cargo.toml -- catalogs 1000 >.tmp/js/msf-catalogs.jsonl
    cargo run -q --release -p snek-moq --example vectors -- rattle/moq_wire/mir/cases.txt >.tmp/js/vectors.jsonl
    quest gate rattle/snek.sh js --include-tests moq_wire moq_auth moq_route moq_mux_core slab moq_track qmux moq_json moq_msf --out .tmp/js/core
    quest gate bun parity/js/build.ts
    quest gate node ffi/browser.mjs --cores .tmp/js
    quest gate node --experimental-strip-types snek-ffi/javascript/snek-moq/test.ts .tmp/js/core .tmp/js/vectors.jsonl

# Time the same calls through what `snek ffi` writes and through Python, and count the copies of a payload.
[group('bench')]
snek-ffi-python-measure:
    quest gate snek-ffi/python/measure.sh

# Time the same calls through what `snek ffi` writes for Node, the native and WebAssembly packages, count the copies, and size the addons.
[group('bench')]
snek-ffi-javascript-measure:
    quest gate snek-ffi/javascript/measure.sh

# Time the same calls from Rust.
[group('bench')]
ffi-bench:
    nix develop .#bench --command quest gate swole bench -- -p snek-moq --bench calls
