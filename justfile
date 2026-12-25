set shell := ["bash", "-euo", "pipefail", "-c"]

# List the available development commands.
default:
    @just --list

# Run every gate test in quest.toml, each skipped when a pass for the same files is cached. On x86-64 Linux, this proves what changed.
[env("MBX_LEARNED_INCREMENTAL", "false")] # So that mbx caches a crate that changes often, for all checkouts.
ci *args:
    {{ if args =~ "--no-cache" { "RATTLE2_NO_CACHE=1" } else { "" } }} quest test --tier gate --all {{ args }}

# Format all that `just ci` wants formatted, as flake.nix lists it.
fix:
    quest fmt

# Download the pinned Rattle and its proven standard library to ~/.cache/rattle2, or reuse them. Only x86-64 Linux runs them.
toolchain:
    rattle/toolchain.sh

# Try the proofs of a crate in seconds, or with `--only NAME` those of a function. It proves nothing.
check *arguments: toolchain
    quest gate rattle/snek.sh check {{ arguments }}

# Prove crates of Rattle, by name or folder. A program's MIR goes to .tmp/proofs/NAME.mir.
prove +arguments: toolchain
    quest gate rattle/snek.sh prove {{ arguments }}

# Say which crates are proven, tested, only tried or stale, without running a proof.
status *arguments: toolchain
    rattle/snek.sh status {{ arguments }}

# Say why each step of a crate ran the last time, or didn't.
explain *arguments:
    rattle/snek.sh explain {{ arguments }}

# Delete what no run used for a while from the cache of proofs that all checkouts of this host share, as `just prove` does too.
prune *arguments:
    rattle/snek.sh cache prune {{ arguments }}

# Turn the Rust crate FROM into the new crate TO of native Rattle, as far as that is mechanical. Each `--dep CRATE` is one of native Rattle that it uses. With `--rust`, keep it in Rattle's dialect of Rust, and prove only that it is memory-safe.
migrate from to *options: toolchain
    quest gate rattle/migrate.sh {{ from }} {{ to }} {{ options }}

# Count what each function that the interpreter runs costs in Rattle's own x86-64 binary, beside a commit's (`--base main`) or LLVM's (`--compare-rs`), or take its CPU time (`--wall`).
bench *args: toolchain
    nix develop .#bench --command quest gate rattle/snek.sh bench {{ args }}

# Count the instructions of each port's Rust, through LLVM, beside those of what it was ported from, or of a commit's port (`--base COMMIT`). `--wall` takes the CPU time of all their threads instead, also of those that run many. It gets the originals from GitHub.
rs-bench *args:
    nix develop .#bench --command quest gate cargo run --release -q -p snek -- rs bench {{ args }}

# Compare ports with what they were ported from, on random inputs, as the `[oracle]` in each one's snek.toml says: all, or these. `--count COUNT` takes another number of them. It gets the originals from GitHub.
parity *args:
    quest gate rattle/snek.sh parity {{ args }}

# Record what the originals of these answer, or of all, which `just ci` compares with the ports. Then run `just mir CRATE`.
record *crates:
    quest gate rattle/snek.sh record {{ crates }}

# List the files that changed in moq and kodecs since we ported them, for all crates or these. It fails if there are any, or if it can't tell.
drift *crates:
    rattle/snek.sh drift {{ crates }}

# Show where a port's Rust spends its instructions through LLVM, beside the lines of Rattle that it was made of, or what changed since a commit (`--base COMMIT`). `--bench NAME` takes only some of its benchmarks.
rs-inspect *args:
    nix develop .#bench --command quest gate cargo run --release -q -p snek -- rs inspect {{ args }}

# Test `snek` with Rattle, on crates that hold and crates that don't.
test-prove: toolchain
    quest gate rattle/test.sh

# Check that the tests of `snek` see mistakes in it, also those that only show with Rattle.
snek-bugs: toolchain
    quest gate python3 -I snek/planted.py
    quest gate python3 -I snek/planted.py --rattle

# Test `just migrate` on small crates of Rust, and rattle/thiserror.
test-migrate: toolchain
    quest gate rattle/test_migrate.sh

# Build the pinned Rattle from source instead, and check that it is the file we download. Takes hours and 32 GiB.
bootstrap:
    quest gate --timeout 12h rattle/toolchain.sh --build

# Prove the programs we translate with the pinned Rattle, or only these, keep their MIR, and rewrite its hash and the interpreter's answers.
mir *programs: toolchain
    quest gate rattle/snek.sh prove --write {{ programs }}

# Find where each statement of these programs is written, which `just c --debug` needs on any host, and write the hash of that to their lines.sha256. Rattle compiles them again for that, so it needs x86-64 Linux. `just mir` does it again for those that have one, and `just upload` uploads the lines too.
lines +programs: toolchain
    quest gate rattle/snek.sh lines {{ programs }}

# Upload the MIR that this host proved, for hosts that can't run Rattle. `just ci` on x86-64 Linux fails if a release lacks some.
upload *programs: toolchain
    quest gate rattle/snek.sh upload {{ programs }}

# Get the MIR that this host lacks, to build and test the Rust. It proves nothing.
fetch *programs:
    rattle/snek.sh fetch {{ programs }}

# Write the TypeScript that `mir2js` makes of a program's MIR to .tmp/typescript/PROGRAM, with the js_std that it imports beside it.
js program *options:
    rattle/snek.sh js {{ program }} {{ options }}

# Compare that TypeScript with the WebAssembly of mir2rs and with moq's own JavaScript: how fast each is, and how large.
js-bench:
    rattle/snek.sh upstream parity/wire
    quest gate mir2js/bench/run.py

# Compare the WebAssembly GC of `mir2wasmgc` with that TypeScript and with the WebAssembly of mir2rs: how large each is, how fast, and what a copy of bytes costs.
gc-bench:
    nix shell nixpkgs#binaryen --command quest gate mir2wasmgc/bench/run.py

# Write the Rust that a program's build makes of its MIR to .tmp/generated/PROGRAM, to read it.
rs program:
    rattle/snek.sh rs emit {{ program }}

# Translate Rattle's own first programs, and compare what they print with its answers.
first-programs *names: toolchain
    quest gate rattle/first_programs.sh {{ names }}

# Prove rattle/mir2wasm with the pinned Rattle, and rewrite and test the modules that it makes of Rattle's MIR.
mir2wasm: toolchain
    quest gate rattle/mir2wasm.sh

# Check that Rattle refuses the bugs planted in what rattle/mir2wasm writes, that it can't see two in its parser, and that the engines or the encoder see them all.
mir2wasm-bugs: toolchain
    quest gate python3 rattle/mir2wasm/bugs.py

# Check that Rattle refuses each planted mistake in how rattle/cpython_bytes treats an object of CPython's, the GIL or an exception.
cpython-bugs: toolchain
    quest gate python3 -I rattle/cpython_bytes/bugs.py

# Compile the leaves in wasm2lean to WebAssembly, or only these, and check the Lean proofs about those bytes. Only azure-x64
# and azure-arm may run Lean.
wasm2lean *leaves:
    wasm2lean/toolchain.sh
    quest gate wasm2lean/leaves.sh {{ leaves }}

# Check that each proof fails when `mir2rs` gets one comparison wrong, and that the claim is then proven wrong.
wasm2lean-bugs *leaves:
    wasm2lean/toolchain.sh
    quest gate wasm2lean/leaves.sh --planted {{ leaves }}

# Compare rattle/mir2wasm with `mir2rs`, rustc and LLVM: how fast each compiles, and how large and how fast its modules are.
mir2wasm-bench: toolchain
    quest gate rattle/snek.sh prove --executable rattle/wasm rattle/mir2wasm
    quest gate python3 rattle/mir2wasm/bench/run.py

# Run Rattle's own tests and random programs through mir2rs, or those with these names, and compare what they do with its interpreter.
mir2rs-corpus *names: toolchain
    quest gate rattle/corpus.py {{ names }}

# Do the same with programs that others wrote, which rattle/corpus/third_party.tsv pins. It gets them from GitHub.
mir2rs-third-party *names: toolchain
    rattle/corpus/fetch.sh
    quest gate rattle/corpus.py --third-party {{ names }}

# Prove those programs, all that they use and rattle/corpus/bench with the pinned Rattle, allowing no axiom.
third-party-prove: toolchain
    rattle/corpus/fetch.sh
    quest gate rattle/corpus/third_party.sh prove $(python3 -I rattle/corpus/patch.py labels)

# Run their own tests, or those with these names, on what `just third-party-prove` made. Once all have passed, rattle/corpus/requests.py picks from what they sent.
third-party-tests *names: toolchain
    nix develop .#third-party --command quest gate rattle/corpus/third_party.sh tests {{ names }}

# Compare their cryptography, as `just third-party-prove` made it, with Wycheproof, and with rind and aws-lc on random inputs, and shake hands with rustls.
crypto-check count="500" seed="1": toolchain
    parity/crypto/fetch.sh
    quest gate cargo run --release --manifest-path parity/crypto/Cargo.toml -- check {{ count }} {{ seed }}

# Time their cryptography, as `just third-party-prove` made it and through mir2rs, against rind and aws-lc.
crypto-bench: toolchain
    cargo build --release -p snek
    cargo build --release --manifest-path parity/crypto/Cargo.toml
    quest gate rattle/corpus/third_party.sh bench "${CARGO_TARGET_DIR:-target}/release/snek" "${CARGO_TARGET_DIR:-parity/crypto/target}/release/parity-crypto"

# Test the Rust of all crates, or of these, on each target that this host runs or on those of `--target`, such as `just test slab --target asan,armv7`. What passed before is skipped.
[positional-arguments]
test *args:
    quest gate rattle/snek.sh test "$@"

# Look for undefined behavior and leaks with Miri in each crate that didn't pass before, or in the tests with these names or of a crate, as with `-E 'package(slab)'`.
[positional-arguments]
miri *args:
    quest gate rattle/snek.sh test --target miri {{ if args == "" { "" } else { "-- nextest run --no-fail-fast --workspace --exclude ffi-replay --exclude migrate --exclude mir2js --exclude mir2llvm --exclude mir2wasmgc --exclude parity --exclude rattle-ir --exclude rattle-native --exclude snek --exclude snek-ffi --exclude snek-std --tests --target x86_64-unknown-linux-gnu" } }} "$@"

# Compare the objects that LLVM makes of `mir2llvm`'s text with the answers of Rattle's interpreter. The arguments pick parts and crates, as with `just llvm gate spike`. `just ci` does the part `gate`.
llvm *args:
    cargo build -p mir2llvm --example check
    nix develop .#llvm --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" {{ args }}

# Make a shared and a static library that C calls of these crates, which have a `[c]` in their snek.toml, from their MIR and with no Rust. It goes to .tmp/c, and `just fetch` gets the MIR. `--target windows-x64` makes it for another system than this host's, and `--target all` for each.
c +arguments:
    cargo build -p snek
    nix develop .#llvm --command quest gate "${CARGO_TARGET_DIR:-target}/debug/snek" c {{ arguments }}

# Run C programs with what `mir2llvm` writes for each target that this host runs, and only make those for the others. Names pick targets, and `windows-x64@HOST:/d/src` runs that one's over SSH, in a folder of its own below that one which it deletes again.
platforms *targets:
    cargo build -p mir2llvm --example check
    nix develop .#platforms --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" platforms {{ targets }}

# Run Android's programs on a system whose pages have 16 KiB, in the SDK's emulator. The first time gets some GB of that SDK, whose licence you accept with this.
android:
    cargo build -p mir2llvm --example check
    nix develop .#android --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" platforms android-{{ if arch() == "aarch64" { "arm64" } else { "x64" } }}@emulator

# Compare `mir2llvm` with `mir2rs` through `rustc`, and with Rattle's own compiler where that runs: `run` for the code, `compile` for the time to make it.
llvm-bench part *args:
    cargo build --release -p mir2llvm --example emit
    nix develop .#llvm --command quest gate python3 mir2llvm/bench/bench.py {{ part }} {{ args }}

# Choose again which recorded cases Miri runs of a test, such as `just miri-cases kongest kongest_cases`, once its answers changed. They reach the code that its present cases do, or with `--all`, that any case does. Needs x86-64 Linux.
[positional-arguments]
miri-cases *args:
    nix develop .#bench --command quest gate record/chosen/choose.py "$@"

# Build the bundle that `just toolchain` downloads from source, as .tmp/stdlib.tar.zst. Takes about 5 minutes.
stdlib:
    mkdir -p .tmp
    quest gate rattle/stdlib.sh .tmp/stdlib.tar.zst

# Try to prove the standard library for pointers of 32 bits, and rewrite rattle/stdlib32/catalog.txt with what fails. Takes 20 to 30 minutes.
stdlib32: toolchain
    quest gate --timeout 2h rattle/stdlib32/run.sh

# Rewrite just what the catalog says of these programs, or of all that we translate, from their MIR. Takes a second for each.
stdlib32-programs *programs:
    rattle/snek.sh fetch {{ programs }}
    quest gate python3 -I rattle/stdlib32/reach.py {{ programs }}

# Run another recipe on another host, with our files as they are now, such as `just on azure-x64 bootstrap`.
on host +recipe:
    rattle/on.sh {{ host }} just {{ recipe }}

# Prove rattle/wait with the pinned Rattle, and run its tests and its two-thread program.
wait: toolchain
    quest gate rattle/wait.sh

# Prove rattle/hls with the pinned Rattle, and run its two-thread program.
hls: toolchain
    quest gate rattle/snek.sh prove --executable rattle/hls rattle/hls/players
    rattle/sandbox.sh --offline --proofs bash -euc 'for _ in {1..20}; do /proofs/players; done'

# Prove rattle/fanout with the pinned Rattle, and run its tests and its two-thread program.
fanout: toolchain
    quest gate rattle/fanout.sh

# Test what becomes of groups of many frames in moq's relay with these designs in it, which `just rs-bench worker fanout` counts. It gets moq from GitHub.
relay-test:
    rattle/snek.sh upstream parity/relay
    cd parity/relay && nix develop ../.. --command quest gate cargo test --release --test groups

# Count a real moq-relay's instructions for each frame with each of these designs, by moq's own harness over QUIC. It takes rounds and numbers of workers.
relay-process *args:
    rattle/snek.sh upstream parity/relay
    cd .tmp/relay/moq && nix develop --command quest gate {{ justfile_directory() }}/parity/relay/process.sh {{ args }}

# Prove rattle/native_ffi, which calls rustls, rind and UDP in C, given just the committed axioms, as `just ci` does too. Then run it.
native-ffi: toolchain
    quest gate rattle/native_ffi.sh

# Compare calls between native Rattle and foreign code with the same work in Rust alone (sim or bench).
native-ffi-bench mode *args: toolchain
    nix develop .#bench --command quest gate rattle/native_bench.sh {{ mode }} {{ args }}

# Prove rattle/native_relay, a relay on epoll with no foreign code, compile it at -O3, and test it over loopback.
native-relay: toolchain
    quest gate rattle/native_relay/run.sh

# Prove rattle/lockdown, by which a thread gives its rights up, and let Linux refuse what its probe then tries.
lockdown: toolchain
    quest gate rattle/lockdown/test.sh

# Compare the relay's instructions and time for each frame with the same cores through mir2rs and rustc.
native-relay-bench *args: toolchain
    nix develop .#bench --command parity/native/bench.sh {{ args }}

# Prove rattle/cancellation, compare its two receivers wherever they are stopped, and count what a frame costs each.
cancellation-sim: toolchain
    quest gate rattle/snek.sh prove --o3 rattle/cancellation
    rattle/sandbox.sh --offline --read-proofs /proofs/cancellation
    nix develop .#bench --command quest gate python3 -I rattle/cancellation/sim.py

# Measure the TypeScript and Python of rattle2-moq: the size of the .wasm, calls and copies across the boundary, and times.
ffi-measure:
    quest gate ffi/measure.sh

# Check that TypeScript and Python each notice a swapped parameter name and a wrong discriminant.
ffi-bugs:
    quest gate ffi/planted.sh

# Check that the tests of `snek ffi` see each mistake planted in it, or these.
snek-ffi-bugs *mistakes:
    quest gate snek-ffi/planted.sh {{ mistakes }}

# Test the Python that `snek ffi` writes, or only these crates and tests of it on the newest CPython.
snek-ffi-python *names:
    quest gate snek-ffi/python/test.sh {{ names }}

# Check that those tests see each mistake planted in it, or these.
snek-ffi-python-bugs *mistakes:
    quest gate snek-ffi/python/planted.sh {{ mistakes }}

# Time the same calls through what `snek ffi` writes and through rust2's Python, and count the copies of a payload.
snek-ffi-python-measure:
    quest gate snek-ffi/python/measure.sh

# Compare the same calls with moq's own TypeScript, and list how that differs. It gets moq from GitHub and zod from npm.
ffi-js:
    rattle/snek.sh upstream parity/auth
    parity/npm.sh auth zod
    mkdir -p .tmp/js
    cargo run -q --release -p rattle2-moq --example vectors -- rattle/moq_wire/moq.txt >.tmp/js/vectors.jsonl
    quest gate node --disable-warning=ExperimentalWarning parity/js/compare.ts .tmp/js/vectors.jsonl .tmp/auth/moq/js

# Time the same calls from Rust.
ffi-bench:
    nix develop .#bench --command quest gate swole bench -- -p rattle2-moq --bench calls

# Count what it costs to wake a thread, to have it reply, to share with it and to keep something for each.
thread-costs: toolchain
    nix develop .#bench --command quest gate rattle/thread_costs/run.sh

# Print how old each message is when a reader has it (`latency MESSAGES_PER_SECOND SECONDS READERS`), or what all of it holds (`heap READERS`), with an engine per worker, moq-net's shared track and the least of a shared ring.
worker-measure *args:
    rattle/snek.sh upstream parity/wire
    cd parity/worker && nix develop ../..#bench --command quest gate cargo run -q --release -- {{ args }}

# Test the translated comb filter inside kodecs-opus (debug, release or asan), or compare their speed (sim or bench).
comb mode:
    quest gate generated/comb/kodecs.sh {{ mode }}

# Test the translated range decoder inside kodecs-opus (debug, release or asan), or compare their instructions (sim).
opus-range mode:
    quest gate generated/opus_range/kodecs.sh {{ mode }}

# Run moq's own tests on the translated kongest (replace or lockstep; debug, release, asan, sims or cc-sim), or compare its instructions (count; controllers, kuic or kuic-kbr).
moq patch what:
    quest gate generated/kongest/moq.sh {{ patch }} {{ what }}

# Check the native path contracts and theorems with the pinned Rattle.
paths: toolchain
    quest gate rattle/snek.sh prove rattle/paths

# Prove rattle/kongest and its stand-ins with the pinned Rattle, and compare them with moq's kongest and the real crates.
kongest: toolchain
    quest gate rattle/kongest.sh

# Run rattle/kuic_conn and what it sends and reads with, unproved and in Rattle's interpreter, and that many random connections. `record` writes down what the first two print, and `bulk` times packets.
kuic-packets *args: toolchain
    quest gate rattle/kuic_packets.sh {{ args }}

# Compare how many bytes the translated crates and those they port add to a wasm32 program. It gets moq from GitHub.
size:
    rattle/snek.sh upstream parity/net
    quest gate parity/size/size.sh

# Translate the rule of kixel-net's Agda proof, and write the cases that tie it to the router as proofs about that rule and ours. `just prove` checks them, and that the two rules are equal.
route-algebra:
    rattle/snek.sh upstream parity/net
    python3 -I rattle/algebra.py .tmp/net/moq/rs/kixel-net/verify/route-algebra

# Count what a frame of each of moq's compressed tracks takes with zlib-rs, through mir2rs, and as Rattle compiles it at -O3.
flate-native *tracks: toolchain
    rattle/snek.sh upstream parity/flate
    quest gate rattle/snek.sh prove --o3 rattle/flate/flate_bench
    quest gate cargo build --release --manifest-path parity/flate/Cargo.toml
    nix develop .#bench --command quest gate python3 -I parity/flate/native.py {{ tracks }}

# Ask moq's TypeScript what the scripts of rattle/moq_track ask moq-net's track, on the recorded inputs and this many random ones of each kind.
track-js count="20000":
    rattle/snek.sh upstream parity/net
    parity/npm.sh net pako
    quest gate cargo build --profile cache --manifest-path parity/net/Cargo.toml
    quest gate node --disable-warning=ExperimentalWarning parity/js/track.ts .tmp/net/moq/js {{ count }}

# List where moq's Rust and TypeScript read an MSF catalog differently, on moq's fuzz seeds and this many random ones.
msf-js count="200000":
    rattle/snek.sh upstream parity/msf
    parity/npm.sh msf zod pako
    quest gate cargo run --profile fuzz --manifest-path parity/msf/Cargo.toml -- catalogs {{ count }} >.tmp/msf/catalogs.jsonl
    quest gate node --disable-warning=ExperimentalWarning parity/msf/compare.ts .tmp/msf/catalogs.jsonl .tmp/msf/moq/js

# List where moq's Rust and TypeScript send other frames of the same values, on this many random scripts.
json-js count="20000":
    rattle/snek.sh upstream parity/json
    parity/npm.sh json pako
    quest gate cargo run --profile fuzz --manifest-path parity/json/Cargo.toml -- scripts {{ count }} >.tmp/json/scripts.jsonl
    quest gate node --disable-warning=ExperimentalWarning parity/json/compare.ts .tmp/json/scripts.jsonl .tmp/json/moq/js

# Run moq-mux's own tests of the jitter buffer, with rattle/moq_jitter beside it: both answer each call, and have to agree.
mux-tests:
    rattle/snek.sh upstream parity/mux
    quest gate cargo test --manifest-path .tmp/mux/moq/rs/moq-mux/Cargo.toml --lib -- jitter::

# Run moq-hls's own tests of its export, and this many random broadcasts through it, and as many that include others, with rattle/hls_export beside each: both have to list the same groups, write the same text and give a server's requests the same answers. Prints what they compared, and why some renditions left the port behind.
hls-export-tests broadcasts="1000":
    rattle/snek.sh upstream parity/hls
    rm -f .tmp/hls/lockstep.tsv
    cd .tmp/hls/moq && STREAMS={{ broadcasts }} quest gate cargo test -p moq-hls --lib -- --skip import::
    awk -F'\t' '{ n[$1 "\t" $3]++; sum[$1 "\t" $3] += $2 } /DIFFERENT/ { bad = 1 } END { for (it in n) print it "\t" n[it] "\t" sum[it]; exit bad }' .tmp/hls/lockstep.tsv

# Run moq-webrtc's own tests, with real WHIP and WHEP handshakes, while the port runs beside each part that it has and has to do
# the same. Without two tests that fill its routing table by hand.
webrtc-lockstep *args:
    rattle/snek.sh upstream parity/webrtc
    parity/webrtc/patch.sh lockstep
    cd .tmp/webrtc/moq && nix shell --inputs-from ../../.. nixpkgs#ffmpeg-headless --command quest gate cargo test -p moq-webrtc -- --skip model::routing --skip model::guards_matter {{ args }}

# Compare rattle/kodecs_h264 with kodecs-h264 on the conformance streams of ITU-T H.264.1, which it downloads.
kodecs-syntax-streams:
    rattle/snek.sh upstream parity/kodecs_syntax
    parity/kodecs_syntax/streams.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kodecs_syntax/Cargo.toml -- streams

