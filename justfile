set shell := ["bash", "-euo", "pipefail", "-c"]

# List the available development commands.
[group('core')]
default:
    @just --list --unsorted

# Run every gate test in quest.toml, each skipped when a pass for the same files is cached. On x86-64 Linux, this proves what changed.
[group('core')]
[env("MBX_LEARNED_INCREMENTAL", "false")] # So that mbx caches a crate that changes often, for all checkouts.
ci *args:
    {{ if args =~ "--no-cache" { "RATTLE2_NO_CACHE=1" } else { "" } }} quest test --tier gate --all {{ args }}

# Format all that `just ci` wants formatted, as flake.nix lists it.
[group('core')]
fix:
    quest fmt

# Download the pinned Rattle and its proven standard library to ~/.cache/rattle2, or reuse them. Only x86-64 Linux runs them.
[group('core')]
toolchain:
    rattle/snek.sh toolchain

# Try the proofs of a crate in seconds, or with `--only NAME,NAME` those of some functions. It proves nothing.
[group('core')]
check *arguments: toolchain
    quest gate rattle/snek.sh check {{ arguments }}

# Find lemmas, specs and contracts of the pinned Rattle's libraries whose names have all these words, each with the line that imports it.
[group('core')]
[positional-arguments]
lookup +words: toolchain
    rattle/snek.sh lookup "$@"

# Prove crates of Rattle, by name or folder. A program's MIR goes to .tmp/proofs/NAME.mir.
[group('core')]
prove +arguments: toolchain
    quest gate rattle/snek.sh prove {{ arguments }}

# Say which crates are proven, tested, only tried or stale, without running a proof.
[group('core')]
status *arguments: toolchain
    rattle/snek.sh status {{ arguments }}

# Say why each step of a crate ran the last time, or didn't.
[group('core')]
explain *arguments:
    rattle/snek.sh explain {{ arguments }}

# Delete what no run used for a while from the cache of proofs that all checkouts of this host share, as `just prove` does too.
[group('core')]
prune *arguments:
    rattle/snek.sh cache prune {{ arguments }}

# Turn the Rust crate FROM into the new crate TO of native Rattle, as far as that is mechanical. Each `--dep CRATE` is one of native Rattle that it uses. With `--rust`, keep it in Rattle's dialect of Rust, and prove only that it is memory-safe.
[group('core')]
migrate from to *options: toolchain
    quest gate rattle/migrate.sh {{ from }} {{ to }} {{ options }}

# Count what each function that the interpreter runs costs in Rattle's own x86-64 binary, beside a commit's (`--base main`) or LLVM's (`--compare-rs`), or take its CPU time (`--wall`).
[group('bench')]
bench *args: toolchain
    nix develop .#bench --command quest gate rattle/snek.sh bench {{ args }}

# Count the instructions of each port's Rust, through LLVM, beside those of what it was ported from, or of a commit's port (`--base COMMIT`). `--wall` takes the CPU time of all their threads instead, also of those that run many. It gets the originals from GitHub.
[group('bench')]
rs-bench *args:
    nix develop .#bench --command quest gate cargo run --release -q -p snek -- rs bench {{ args }}

# Compare ports with what they were ported from, on random inputs, as the `[oracle]` in each one's snek.toml says: all, or these. `--count COUNT` takes another number of them. It gets the originals from GitHub.
[group('parity')]
parity *args:
    quest gate rattle/snek.sh parity {{ args }}

# Pick the cases in `mir/cases.txt` of these again, or of all, and record what their originals answer to them. Then run `just mir CRATE`, in which Rattle's interpreter has to answer the same. Needs x86-64 Linux.
[group('parity')]
record *crates:
    quest gate rattle/snek.sh record {{ crates }}

# List the files that changed in moq and kodecs since we ported them, for all crates or these. It fails if there are any, or if it can't tell.
[group('parity')]
drift *crates:
    rattle/snek.sh drift {{ crates }}

# Show where a port's Rust spends its instructions through LLVM, beside the lines of Rattle that it was made of, or what changed since a commit (`--base COMMIT`). `--bench NAME` takes only some of its benchmarks.
[group('bench')]
rs-inspect *args:
    nix develop .#bench --command quest gate cargo run --release -q -p snek -- rs inspect {{ args }}

# Test `snek` with Rattle, on crates that hold and crates that don't.
[group('test')]
test-prove: toolchain
    quest gate rattle/test.sh

# Test an executable of `snek` in a repository with none of our scripts, as others use it: this checkout's, or `nix build .#snek`'s.
[group('test')]
test-standalone snek="":
    {{ if snek == "" { "cargo build -q -p snek" } else { "" } }}
    quest gate snek/tests/standalone.sh {{ if snek == "" { '"${CARGO_TARGET_DIR:-target}/debug/snek"' } else { quote(snek) } }}

# Test `snek` with Rattle on a crate that uses those of other repositories, which stand on this host.
[group('test')]
test-external: toolchain
    quest gate rattle/test_external.sh

# Test `just migrate` on small crates of Rust, and rattle/thiserror.
[group('test')]
test-migrate: toolchain
    quest gate rattle/test_migrate.sh

# Build the pinned Rattle from source instead, and check that it is the file we download. Takes hours and 32 GiB.
[group('spikes')]
bootstrap:
    quest gate --timeout 12h rattle/bootstrap.sh

# Prove the programs we translate with the pinned Rattle, keep their MIR, and rewrite its hash and the interpreter's answers. With crates, do so for these and each program that uses one and has the MIR of other sources. `--upload` then uploads that MIR.
[group('core')]
mir *arguments: toolchain
    quest gate rattle/snek.sh prove --write --affected {{ arguments }}

# Find where each statement of these programs is written, which `just c --debug` needs on any host, and write the hash of that to their lines.sha256. Rattle compiles them again for that, so it needs x86-64 Linux. `just mir` does it again for those that have one, and `just upload` uploads the lines too.
[group('core')]
lines +programs: toolchain
    quest gate rattle/snek.sh lines {{ programs }}

# Upload the MIR that this host proved, for hosts that can't run Rattle. `just ci` on x86-64 Linux fails if a release lacks some.
[group('core')]
upload *programs: toolchain
    quest gate rattle/snek.sh upload {{ programs }}

# Get the MIR that this host lacks, to build and test the Rust. It proves nothing.
[group('core')]
fetch *programs:
    rattle/snek.sh fetch {{ programs }}

# Write the TypeScript that `mir2js` makes of a program's MIR to .tmp/typescript/PROGRAM, with the js_std that it imports beside it.
[group('core')]
js program *options:
    rattle/snek.sh js {{ program }} {{ options }}

# Compare that TypeScript with the WebAssembly of mir2rs and with moq's own JavaScript: how fast each is, and how large.
[group('bench')]
js-bench:
    rattle/snek.sh upstream parity/wire
    quest gate mir2js/bench/run.py

# Compare the WebAssembly GC of `mir2wasmgc` with that TypeScript and with the WebAssembly of mir2rs: how large each is, how fast, and what a copy of bytes costs. With `web`, time MoQ's receive and publish loops through streams and WebCodecs instead.
gc-bench *web:
    nix shell nixpkgs#binaryen --command quest gate mir2wasmgc/bench/run.py {{ web }}

# Write the Rust that a program's build makes of its MIR to .tmp/generated/PROGRAM, to read it.
[group('core')]
rs program:
    rattle/snek.sh rs emit {{ program }}

# Translate Rattle's own first programs, and compare what they print with its answers.
[group('test')]
first-programs *names: toolchain
    quest gate rattle/first_programs.sh {{ names }}

# Prove rattle/mir2wasm with the pinned Rattle, and rewrite and test the modules that it makes of Rattle's MIR.
[group('spikes')]
mir2wasm: toolchain
    quest gate rattle/mir2wasm.sh

# Compare rattle/mir2wasm with `mir2rs`, rustc and LLVM: how fast each compiles, and how large and how fast its modules are.
[group('bench')]
mir2wasm-bench: toolchain
    quest gate rattle/snek.sh prove --executable rattle/wasm rattle/mir2wasm
    quest gate python3 rattle/mir2wasm/bench/run.py

# Run Rattle's own tests and random programs through mir2rs, or those with these names, and compare what they do with its interpreter.
[group('test')]
mir2rs-corpus *names: toolchain
    quest gate rattle/corpus.py {{ names }}

# Do the same with programs that others wrote, which rattle/corpus/third_party.tsv pins. It gets them from GitHub.
[group('test')]
mir2rs-third-party *names: toolchain
    rattle/corpus/fetch.sh
    quest gate rattle/corpus.py --third-party {{ names }}

# Prove those programs, all that they use and rattle/corpus/bench with the pinned Rattle, allowing no axiom.
[group('test')]
third-party-prove: toolchain
    rattle/corpus/fetch.sh
    quest gate rattle/corpus/third_party.sh prove $(python3 -I rattle/corpus/patch.py labels)

# Run their own tests, or those with these names, on what `just third-party-prove` made. Once all have passed, rattle/corpus/requests.py picks from what they sent.
[group('test')]
third-party-tests *names: toolchain
    nix develop .#third-party --command quest gate rattle/corpus/third_party.sh tests {{ names }}

# Compare their cryptography, as `just third-party-prove` made it, with Wycheproof, and with rind and aws-lc on random inputs, and shake hands with rustls.
[group('parity')]
crypto-check count="500" seed="1": toolchain
    parity/crypto/fetch.sh
    quest gate cargo run --release --manifest-path parity/crypto/Cargo.toml -- check {{ count }} {{ seed }}

# Time their cryptography, as `just third-party-prove` made it and through mir2rs, against rind and aws-lc.
[group('bench')]
crypto-bench: toolchain
    cargo build --release -p snek
    cargo build --release --manifest-path parity/crypto/Cargo.toml
    quest gate rattle/corpus/third_party.sh bench "${CARGO_TARGET_DIR:-target}/release/snek" "${CARGO_TARGET_DIR:-parity/crypto/target}/release/parity-crypto"

# Test the Rust of all crates, or of these, on each target that this host runs or on those of `--target`, such as `just test slab --target asan,armv7`. What passed before is skipped.
[group('test')]
[positional-arguments]
test *args:
    quest gate rattle/snek.sh test "$@"

# Look for undefined behavior and leaks with Miri in each crate that didn't pass before, or in the tests with these names or of a crate, as with `-E 'package(slab)'`.
[group('test')]
[positional-arguments]
miri *args:
    quest gate rattle/snek.sh test --target miri {{ if args == "" { "" } else { "-- nextest run --no-fail-fast --workspace --exclude mir2js --exclude mir2llvm --exclude mir2llvm-tv --exclude mir2wasmgc --exclude parity --exclude rattle-fixtures --exclude rattle-ir --exclude rattle-lower --exclude rattle-native --exclude rattle-typed --exclude snek --exclude snek-ffi --exclude snek-std --tests --target x86_64-unknown-linux-gnu" } }} "$@"

# Compare the objects that LLVM makes of `mir2llvm`'s text with the answers of Rattle's interpreter. The arguments pick parts and crates, as with `just llvm gate spike`. `just ci` does the part `gate`.
[group('test')]
llvm *args:
    cargo build -p mir2llvm --example check
    nix develop .#llvm --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" {{ args }}

# Make a shared and a static library that C calls of these crates, which have a `[c]` in their snek.toml, from their MIR and with no Rust. It goes to .tmp/c, and `just fetch` gets the MIR. `--target windows-x64` makes it for another system than this host's, and `--target all` for each.
[group('ffi')]
c +arguments:
    cargo build -p snek
    nix develop .#llvm --command quest gate "${CARGO_TARGET_DIR:-target}/debug/snek" c {{ arguments }}

# Run C programs with what `mir2llvm` writes for each target that this host runs, and only make those for the others. Names pick targets, and `windows-x64@HOST:/d/src` runs that one's over SSH, in a folder of its own below that one which it deletes again.
[group('test')]
platforms *targets:
    cargo build -p mir2llvm --example check
    nix develop .#platforms --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" platforms {{ targets }}

# Run Android's programs on a system whose pages have 16 KiB, in the SDK's emulator. The first time gets some GB of that SDK, whose licence you accept with this.
[group('test')]
android:
    cargo build -p mir2llvm --example check
    nix develop .#android --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" platforms android-{{ if arch() == "aarch64" { "arm64" } else { "x64" } }}@emulator

# Compare `mir2llvm` with `mir2rs` through `rustc`, and with Rattle's own compiler where that runs: `run` for the code, `compile` for the time to make it.
[group('bench')]
llvm-bench part *args:
    cargo build --release -p mir2llvm --example emit
    nix develop .#llvm --command quest gate python3 mir2llvm/bench/bench.py {{ part }} {{ args }}

# Build the bundle that `just toolchain` downloads from source, as .tmp/stdlib.tar.zst. Takes about 5 minutes.
[group('spikes')]
stdlib:
    mkdir -p .tmp
    quest gate rattle/stdlib.sh .tmp/stdlib.tar.zst

# Try to prove the standard library for pointers of 32 bits, and rewrite rattle/stdlib32/catalog.txt with what fails. Takes 20 to 30 minutes.
[group('spikes')]
stdlib32: toolchain
    quest gate --timeout 2h rattle/stdlib32/run.sh

# Print which functions of these programs, or of all that we translate, are proved only for pointers of 64 bits.
[group('spikes')]
stdlib32-programs *programs:
    rattle/snek.sh fetch {{ programs }} >&2
    quest gate rattle/snek.sh inspect wide {{ programs }}

# Run another recipe on another host, with our files as they are now, such as `just on azure-x64 bootstrap`.
[group('core')]
on host +recipe:
    rattle/on.sh {{ host }} just {{ recipe }}

# Prove rattle/wait with the pinned Rattle, and run its tests and its two-thread program.
[group('spikes')]
wait: toolchain
    quest gate rattle/wait.sh

# Prove rattle/hls with the pinned Rattle, and run its two-thread program.
[group('spikes')]
hls: toolchain
    quest gate rattle/snek.sh prove --executable rattle/hls rattle/hls/players
    rattle/sandbox.sh --offline --proofs bash -euc 'for _ in {1..20}; do /proofs/players; done'

# Prove rattle/fanout with the pinned Rattle, and run its tests and its two-thread program.
[group('spikes')]
fanout: toolchain
    quest gate rattle/fanout.sh

# Test what becomes of groups of many frames in moq's relay with these designs in it, which `just rs-bench worker fanout` counts. It gets moq from GitHub.
[group('parity')]
relay-test:
    rattle/snek.sh upstream parity/relay
    cd parity/relay && nix develop ../.. --command quest gate cargo test --release --test groups

# Count a real moq-relay's instructions for each frame with each of these designs, by moq's own harness over QUIC. It takes rounds and numbers of workers.
[group('bench')]
relay-process *args:
    rattle/snek.sh upstream parity/relay
    cd .tmp/relay/moq && nix develop --command quest gate {{ justfile_directory() }}/parity/relay/process.sh {{ args }}

# Prove rattle/native_ffi, which calls rustls, rind and UDP in C, given just the committed axioms, as `just ci` does too. Then run it.
[group('ffi')]
native-ffi: toolchain
    quest gate rattle/native_ffi.sh

# Compare calls between native Rattle and foreign code with the same work in Rust alone (sim or bench).
[group('bench')]
native-ffi-bench mode *args: toolchain
    nix develop .#bench --command quest gate rattle/native_bench.sh {{ mode }} {{ args }}

# Prove rattle/native_relay, a relay on epoll with no foreign code, compile it at -O3, and test it over loopback.
[group('spikes')]
native-relay: toolchain
    quest gate rattle/native_relay/run.sh

# Prove rattle/lockdown, by which a thread gives its rights up, and let Linux refuse what its probe then tries.
[group('spikes')]
lockdown: toolchain
    quest gate rattle/lockdown/test.sh

# Compare the relay's instructions and time for each frame with the same cores through mir2rs and rustc.
[group('bench')]
native-relay-bench *args: toolchain
    nix develop .#bench --command parity/native/bench.sh {{ args }}

# Prove rattle/cancellation, compare its two receivers wherever they are stopped, and count what a frame costs each.
[group('spikes')]
cancellation-sim: toolchain
    quest gate rattle/snek.sh prove --o3 rattle/cancellation
    rattle/sandbox.sh --offline --read-proofs /proofs/cancellation
    nix develop .#bench --command quest gate python3 -I rattle/cancellation/sim.py

# Measure the TypeScript and Python of rattle2-moq: the size of the .wasm, calls and copies across the boundary, and times.
[group('bench')]
ffi-measure:
    quest gate ffi/measure.sh

# Test the Python that `snek ffi` writes, or only these crates and tests of it on the newest CPython.
[group('ffi')]
snek-ffi-python *names:
    quest gate snek-ffi/python/test.sh {{ names }}

# Time the same calls through what `snek ffi` writes and through rust2's Python, and count the copies of a payload.
[group('bench')]
snek-ffi-python-measure:
    quest gate snek-ffi/python/measure.sh

# Compare the same calls with moq's own TypeScript, and list how that differs. It gets moq from GitHub and zod from npm.
[group('ffi')]
ffi-js:
    rattle/snek.sh upstream parity/auth
    parity/npm.sh auth zod
    mkdir -p .tmp/js
    cargo run -q --release -p rattle2-moq --example vectors -- rattle/moq_wire/mir/cases.txt >.tmp/js/vectors.jsonl
    quest gate node --disable-warning=ExperimentalWarning parity/js/compare.ts .tmp/js/vectors.jsonl .tmp/auth/moq/js

# Time the same calls from Rust.
[group('bench')]
ffi-bench:
    nix develop .#bench --command quest gate swole bench -- -p rattle2-moq --bench calls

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

# Test the translated comb filter inside kodecs-opus (debug, release or asan), or compare their speed (sim or bench).
[group('parity')]
comb mode:
    quest gate generated/comb/kodecs.sh {{ mode }}

# Decode conformance streams of AAC, which it downloads, with oxideav-aac's own kernels and with ours in it, and with FFmpeg.
[group('parity')]
aac-vectors:
    rattle/snek.sh upstream parity/aac
    quest gate parity/aac/vectors.sh

# Weigh and time AAC's kernels as TypeScript and as WebAssembly, in Node and Bun.
[group('bench')]
aac-web:
    nix shell --inputs-from . nixpkgs#binaryen --command quest gate parity/aac/web.py

# Test the translated CABAC engine inside kodecs-h264, also on all of its conformance streams (debug, release or asan).
[group('parity')]
h264-cabac mode:
    quest gate generated/h264_cabac_spike/kodecs.sh {{ mode }}

# Test the translated range decoder inside kodecs-opus (debug, release or asan), or compare their instructions (sim).
[group('parity')]
opus-range mode:
    quest gate generated/opus_range/kodecs.sh {{ mode }}

# Run moq's own tests on the translated kongest (replace or lockstep; debug, release, asan, sims or cc-sim), or compare its instructions (count; controllers, kuic or kuic-kbr).
[group('parity')]
moq patch what:
    quest gate generated/kongest/moq.sh {{ patch }} {{ what }}

# Check the native path contracts and theorems with the pinned Rattle.
[group('spikes')]
paths: toolchain
    quest gate rattle/snek.sh prove rattle/paths

# Prove rattle/kongest and its stand-ins with the pinned Rattle, and compare them with moq's kongest and the real crates.
[group('parity')]
kongest: toolchain
    quest gate rattle/kongest.sh

# Run rattle/kuic_conn and what it sends and reads with, unproved and in Rattle's interpreter, and that many random connections. `record` writes down what the first two print, and `bulk` times packets.
[group('parity')]
kuic-packets *args: toolchain
    quest gate rattle/kuic_packets.sh {{ args }}

# Compare how many bytes the translated crates and those they port add to a wasm32 program. It gets moq from GitHub.
[group('bench')]
size:
    rattle/snek.sh upstream parity/net
    quest gate parity/size/size.sh

# Translate the rule of kixel-net's Agda proof, and write the cases that tie it to the router as proofs about that rule and ours. `just prove` checks them, and that the two rules are equal.
[group('spikes')]
route-algebra:
    rattle/snek.sh upstream parity/net
    python3 -I rattle/algebra.py .tmp/net/moq/rs/kixel-net/verify/route-algebra

# Count what a frame of each of moq's compressed tracks takes with zlib-rs, through mir2rs, and as Rattle compiles it at -O3.
[group('bench')]
flate-native *tracks: toolchain
    rattle/snek.sh upstream parity/flate
    quest gate rattle/snek.sh prove --o3 rattle/flate/flate_bench
    quest gate cargo build --release --manifest-path parity/flate/Cargo.toml
    nix develop .#bench --command quest gate python3 -I parity/flate/native.py {{ tracks }}

# Ask moq's TypeScript what the scripts of rattle/moq_track ask moq-net's track, on the recorded inputs and this many random ones of each kind.
[group('parity')]
track-js count="20000":
    rattle/snek.sh upstream parity/net
    parity/npm.sh net pako
    quest gate cargo build --profile cache --manifest-path parity/net/Cargo.toml
    quest gate node --disable-warning=ExperimentalWarning parity/js/track.ts .tmp/net/moq/js {{ count }}

# List where moq's Rust and TypeScript read an MSF catalog differently, on moq's fuzz seeds and this many random ones.
[group('parity')]
msf-js count="200000":
    rattle/snek.sh upstream parity/msf
    parity/npm.sh msf zod pako
    quest gate cargo run --profile fuzz --manifest-path parity/msf/Cargo.toml -- catalogs {{ count }} >.tmp/msf/catalogs.jsonl
    quest gate node --disable-warning=ExperimentalWarning parity/msf/compare.ts .tmp/msf/catalogs.jsonl .tmp/msf/moq/js

# List where moq's Rust and TypeScript send other frames of the same values, on this many random scripts.
[group('parity')]
json-js count="20000":
    rattle/snek.sh upstream parity/json
    parity/npm.sh json pako
    quest gate cargo run --profile fuzz --manifest-path parity/json/Cargo.toml -- scripts {{ count }} >.tmp/json/scripts.jsonl
    quest gate node --disable-warning=ExperimentalWarning parity/json/compare.ts .tmp/json/scripts.jsonl .tmp/json/moq/js

# Run moq-mux's own tests of the jitter buffer, with rattle/moq_jitter beside it: both answer each call, and have to agree.
[group('parity')]
mux-tests:
    rattle/snek.sh upstream parity/mux
    quest gate cargo test --manifest-path .tmp/mux/moq/rs/moq-mux/Cargo.toml --lib -- jitter::

# Run moq-hls's own tests of its export, and this many random broadcasts through it, and as many that include others, with rattle/hls_export beside each: both have to list the same groups, write the same text and give a server's requests the same answers. Prints what they compared, and why some renditions left the port behind.
[group('parity')]
hls-export-tests broadcasts="1000":
    rattle/snek.sh upstream parity/hls
    rm -f .tmp/hls/lockstep.tsv
    cd .tmp/hls/moq && STREAMS={{ broadcasts }} quest gate cargo test -p moq-hls --lib -- --skip import::
    awk -F'\t' '{ n[$1 "\t" $3]++; sum[$1 "\t" $3] += $2 } /DIFFERENT/ { bad = 1 } END { for (it in n) print it "\t" n[it] "\t" sum[it]; exit bad }' .tmp/hls/lockstep.tsv

# Run moq-webrtc's own tests, with real WHIP and WHEP handshakes, while the port runs beside each part that it has and has to do
# the same. Without two tests that fill its routing table by hand.
[group('parity')]
webrtc-lockstep *args:
    rattle/snek.sh upstream parity/webrtc
    parity/webrtc/patch.sh lockstep
    cd .tmp/webrtc/moq && nix shell --inputs-from ../../.. nixpkgs#ffmpeg-headless --command quest gate cargo test -p moq-webrtc -- --skip model::routing --skip model::guards_matter {{ args }}

# Compare rattle/kodecs_h264 with kodecs-h264 on the conformance streams of ITU-T H.264.1, which it downloads.
[group('parity')]
kodecs-syntax-streams:
    rattle/snek.sh upstream parity/kodecs_syntax
    parity/kodecs_syntax/streams.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kodecs_syntax/Cargo.toml -- streams

