# Measures. None of it is a proof.

# Count what each function that the interpreter runs costs in Rattle's own x86-64 binary, beside a commit's (`--base main`) or LLVM's (`--compare-rs`), or take its CPU time (`--wall`).
[group('bench')]
bench *args: toolchain
    nix develop .#bench --command quest gate rattle/snek.sh bench {{ args }}

# Count the instructions of each port's Rust, through LLVM, beside those of what it was ported from, or of a commit's port (`--base COMMIT`). `--wall` takes the CPU time of all their threads instead, also of those that run many. It gets the originals from GitHub.
[group('bench')]
rs-bench *args:
    nix develop .#bench --command quest gate cargo run --release -q -p snek -- rs bench {{ args }}

# Show where a port's Rust spends its instructions through LLVM, beside the lines of Rattle that it was made of, or what changed since a commit (`--base COMMIT`). `--bench NAME` takes only some of its benchmarks.
[group('bench')]
rs-inspect *args:
    nix develop .#bench --command quest gate cargo run --release -q -p snek -- rs inspect {{ args }}

# Time their cryptography, as `just third-party-prove` made it and through mir2rs, against rind and aws-lc.
[group('bench')]
crypto-bench: toolchain
    cargo build --release -p snek
    cargo build --release --manifest-path parity/crypto/Cargo.toml
    quest gate rattle/corpus/third_party.sh bench "${CARGO_TARGET_DIR:-target}/release/snek" "${CARGO_TARGET_DIR:-parity/crypto/target}/release/parity-crypto"

# Count a real moq-relay's instructions for each frame with each of these designs, by moq's own harness over QUIC. It takes rounds and numbers of workers.
[group('bench')]
relay-process *args:
    rattle/snek.sh upstream parity/relay
    cd .tmp/relay/moq && nix develop --command quest gate {{ justfile_directory() }}/parity/relay/process.sh {{ args }}

# Compare calls between native Rattle and foreign code with the same work in Rust alone (sim or bench).
[group('bench')]
native-ffi-bench mode *args: toolchain
    nix develop .#bench --command quest gate rattle/native_bench.sh {{ mode }} {{ args }}

# Compare the relay's instructions and time for each frame with the same cores through mir2rs and rustc.
[group('bench')]
native-relay-bench *args: toolchain
    nix develop .#bench --command parity/native/bench.sh {{ args }}

# Count what it costs to wake a thread, to have it reply, to share with it and to keep something for each.
[group('bench')]
thread-costs: toolchain
    nix develop .#bench --command quest gate rattle/thread_costs/run.sh

# Time what the schedule, the ledger and the plan in Rattle decide of 500 crates, as Rust and as Rattle's own executable.
[group('bench')]
snek-bench: toolchain
    quest gate rattle/snek_bench/run.sh

# Print how old each message is when a reader has it (`latency MESSAGES_PER_SECOND SECONDS READERS`), or what all of it holds (`heap READERS`), with an engine per worker, moq-net's shared track and the least of a shared ring.
[group('bench')]
worker-measure *args:
    rattle/snek.sh upstream parity/wire
    cd parity/worker && nix develop ../..#bench --command quest gate cargo run -q --release -- {{ args }}

# Weigh and time AAC's kernels as TypeScript and as WebAssembly, in Node and Bun.
[group('bench')]
aac-web:
    nix shell --inputs-from . nixpkgs#binaryen --command quest gate parity/aac/web.py

# Compare how many bytes the translated crates and those they port add to a wasm32 program. It gets moq from GitHub.
[group('bench')]
size:
    rattle/snek.sh upstream parity/net
    quest gate parity/size/size.sh

# Count what a frame of each of moq's compressed tracks takes with zlib-rs, through mir2rs, and as Rattle compiles it at -O3.
[group('bench')]
flate-native *tracks: toolchain
    rattle/snek.sh upstream parity/flate
    quest gate rattle/snek.sh prove --o3 rattle/flate/flate_bench
    quest gate cargo build --release --manifest-path parity/flate/Cargo.toml
    nix develop .#bench --command quest gate python3 -I parity/flate/native.py {{ tracks }}

# Compare rattle/mir2wasm with `mir2rs`, rustc and LLVM: how fast each compiles, and how large and how fast its modules are.
[group('bench')]
mir2wasm-bench: toolchain
    quest gate rattle/snek.sh prove --executable rattle/wasm rattle/mir2wasm
    quest gate python3 rattle/mir2wasm/bench/run.py
