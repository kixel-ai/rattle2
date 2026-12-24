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

# Upload the MIR that this host proved, for hosts that can't run Rattle. `just ci` on x86-64 Linux fails if a release lacks some.
upload *programs: toolchain
    quest gate rattle/snek.sh upload {{ programs }}

# Get the MIR that this host lacks, to build and test the Rust. It proves nothing.
fetch *programs:
    rattle/snek.sh fetch {{ programs }}

# Write the Rust that a program's build makes of its MIR to .tmp/generated/PROGRAM, to read it.
rs program:
    rattle/snek.sh rs emit {{ program }}

# Translate Rattle's own first programs, and compare what they print with its answers.
first-programs *names: toolchain
    quest gate rattle/first_programs.sh {{ names }}

# Prove rattle/mir2wasm with the pinned Rattle, and rewrite and test the modules that it makes of Rattle's MIR.
mir2wasm: toolchain
    quest gate rattle/mir2wasm.sh

# Check that the engines or the encoder see planted bugs in rattle/mir2wasm, which Rattle proves all the same.
mir2wasm-bugs: toolchain
    quest gate python3 rattle/mir2wasm/bugs.py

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
    quest gate rattle/snek.sh test --target miri {{ if args == "" { "" } else { "-- nextest run --no-fail-fast --workspace --exclude migrate --exclude parity --exclude rattle-ir --exclude rattle-native --exclude snek --tests --target x86_64-unknown-linux-gnu" } }} "$@"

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

# Compare the translated wait core with kio (sim, bench or counts), or its lock with a weaker one (order).
wait-bench mode *args:
    nix develop .#bench --command quest gate wait/bench.sh {{ mode }} {{ args }}

# Prove rattle/fanout with the pinned Rattle, and run its tests and its two-thread program.
fanout: toolchain
    quest gate rattle/fanout.sh

# Compare the translated fanout ring with moq-net and moq's own ring (sim or bench). It gets moq from GitHub.
fanout-bench mode *args:
    parity/fanout/fetch.sh
    nix develop .#bench --command quest gate parity/fanout/bench.sh {{ mode }} {{ args }}

# Compare the audio ring, the write-once cell and Rattle's other ways to share a number with Rust's (sim, bench or threads).
lock-free-bench mode *args: (fetch "lock_free" "worker")
    nix develop .#bench --command quest gate parity/lock_free/bench.sh {{ mode }} {{ args }}

# Compare moq's relay on one chat track with the fanout ring, an engine per worker and what moq has (sim), or test the seam (test). It gets moq from GitHub.
relay-bench mode *args:
    parity/relay/fetch.sh
    nix develop .#bench --command quest gate parity/relay/bench.sh {{ mode }} {{ args }}

# Count a real moq-relay's instructions for each frame with each of these designs, by moq's own harness over QUIC. It takes rounds and numbers of workers.
relay-process *args:
    parity/relay/fetch.sh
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

# Compare the translated slabs with moq's frame storage (sim or bench).
slab-bench mode *args:
    nix develop .#bench --command quest gate slab/bench.sh {{ mode }} {{ args }}

# Measure the TypeScript and Python of rattle2-moq: the size of the .wasm, calls and copies across the boundary, and times.
ffi-measure:
    quest gate ffi/measure.sh

# Check that TypeScript, Python and C each notice a swapped parameter name and a wrong discriminant.
ffi-bugs:
    quest gate ffi/planted.sh

# Compare the same calls with moq's own TypeScript, and list how that differs. It gets moq from GitHub and zod from npm.
ffi-js:
    parity/js/fetch.sh
    cargo run -q --release -p rattle2-moq --example vectors -- rattle/moq_wire/moq.txt >.tmp/js/vectors.jsonl
    quest gate node --disable-warning=ExperimentalWarning parity/js/compare.ts .tmp/js/vectors.jsonl .tmp/js/moq/js

# Time the same calls from Rust.
ffi-bench:
    nix develop .#bench --command quest gate swole bench -- -p rattle2-moq --bench calls

# Count what it costs to wake a thread, to have it reply, to share with it and to keep something for each.
thread-costs: toolchain
    nix develop .#bench --command quest gate rattle/thread_costs/run.sh

# Compare an engine per worker with moq-net's shared track and the least of a shared ring (sim, bench, latency or heap).
worker-bench mode *args:
    parity/wire/fetch.sh
    nix develop .#bench --command quest gate parity/worker/bench.sh {{ mode }} {{ args }}

# Test the translated comb filter inside kodecs-opus (debug, release or asan), or compare their speed (sim or bench).
comb mode:
    quest gate generated/comb/kodecs.sh {{ mode }}

# Test the translated range decoder inside kodecs-opus (debug, release or asan), or compare their instructions (sim).
opus-range mode:
    quest gate generated/opus_range/kodecs.sh {{ mode }}

# Run moq's own tests on the translated kongest (replace or lockstep; debug, release, asan, sims or cc-sim), or compare its instructions (count; controllers, kuic or kuic-kbr).
moq patch what:
    quest gate generated/kongest/moq.sh {{ patch }} {{ what }}

# Compare the ported sources with one snapshot each of moq's and kodecs' main (commit, blob ID, path).
drift:
    #!/usr/bin/env bash
    set -euo pipefail
    changed=0
    for repo in moq kodecs; do
        head=$(gh api "repos/moq-dev/$repo/commits/main" --jq .sha)
        while read -r base blob path; do
            if ! current=$(gh api "repos/moq-dev/$repo/contents/$path?ref=$head" --jq .sha); then
                echo "$repo's $path is gone in $head, or GitHub didn't answer" >&2
                changed=1
            elif [[ "$current" != "$blob" ]]; then
                echo "$repo's $path changed between $base and $head" >&2
                changed=1
            fi
        done <"rattle/$repo.tsv"
    done
    exit "$changed"

# Check the native path contracts and theorems with the pinned Rattle.
paths: toolchain
    quest gate rattle/snek.sh prove rattle/paths

# Prove rattle/kongest and its stand-ins with the pinned Rattle, and compare them with moq's kongest and the real crates.
kongest: toolchain
    quest gate rattle/kongest.sh

# Compare rattle/moq_wire with moq's own crates, on this many random inputs of each kind. It gets moq from GitHub.
wire count="4000000":
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/wire/Cargo.toml -- {{ count }} wire

# Record what moq's own crates answer, which `just ci` compares with rattle/moq_wire. Then run `just mir moq_wire`.
wire-record:
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/wire/Cargo.toml -- record >.tmp/wire/moq.txt
    mv .tmp/wire/moq.txt rattle/moq_wire/moq.txt

# Compare how many instructions rattle/moq_wire and moq's own crates take, with swole.
wire-sim:
    parity/wire/fetch.sh
    cd parity/wire && nix develop ../..#bench --command quest gate swole sim -- --bench wire

# Compare rattle/moq_archive and rattle/moq_archive_objects with moq's own archive, on this many random inputs of each kind. It gets
# moq from GitHub.
archive count="500000":
    parity/archive/fetch.sh
    ARCHIVE_COUNT={{ count }} quest gate cargo test --manifest-path .tmp/archive/moq/Cargo.toml -p moq-archive --lib parity -- --nocapture

# Record what moq's own archive answers, which `just ci` compares with rattle/moq_archive and rattle/moq_archive_objects. Then run
# `just mir moq_archive`, which has both.
archive-record:
    parity/archive/fetch.sh
    rm -rf .tmp/archive/answers
    mkdir -p .tmp/archive/answers
    ARCHIVE_COUNT=5000 ARCHIVE_RECORD="$PWD/.tmp/archive/answers" quest gate cargo test --manifest-path .tmp/archive/moq/Cargo.toml -p moq-archive --lib parity
    cat .tmp/archive/answers/{indexes,keys,retained,tables,tracks,writes,written} >rattle/moq_archive_objects/moq.txt

# Compare what a relay does when it is replaced or stopped, and when a link's token changes, with moq-relay's own code, on this many
# random scripts of each kind. It gets moq from GitHub.
handoff count="1000":
    parity/handoff/fetch.sh
    cd .tmp/handoff/moq && HANDOFF_COUNT={{ count }} nix develop --command quest gate cargo test -p moq-relay --features test-support --lib parity:: -- --nocapture

# Record what moq-relay does, which `just ci` compares with rattle/moq_relay. Then run `just mir moq_relay`.
handoff-record:
    parity/handoff/fetch.sh
    rm -rf .tmp/handoff/answers
    mkdir -p .tmp/handoff/answers
    cd .tmp/handoff/moq && HANDOFF_COUNT=200 HANDOFF_RECORD="{{ justfile_directory() }}/.tmp/handoff/answers" nix develop --command quest gate cargo test -p moq-relay --features test-support --lib parity::
    cat .tmp/handoff/answers/* >rattle/moq_relay/moq.txt

# Compare how many bytes the translated crates and those they port add to a wasm32 program. It gets moq from GitHub.
size:
    parity/wire/fetch.sh
    quest gate parity/size/size.sh

# Compare rattle/moq_route with kixel-net and moq-net, on this many random scripts of each kind. It gets moq from GitHub.
route count="100000":
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/wire/Cargo.toml -- $(({{ count }} * 8)) route

# Translate the rule of kixel-net's Agda proof, and write the cases that tie it to the router as proofs about that rule and ours. `just prove` checks them, and that the two rules are equal.
route-algebra:
    parity/wire/fetch.sh
    python3 -I rattle/algebra.py .tmp/wire/moq/rs/kixel-net/verify/route-algebra

# Record what kixel-net and moq-net answer, which `just ci` compares with rattle/moq_route. Then run `just mir moq_route`.
route-record:
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/wire/Cargo.toml -- record route >.tmp/wire/route.txt
    mv .tmp/wire/route.txt rattle/moq_route/moq.txt

# Compare rattle/moq_model with moq-net's own model, on an eighth of this many random scripts of each kind.
model count="4000000":
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/wire/Cargo.toml -- {{ count }} model

# Record what moq-net's own model answers, which `just ci` compares with rattle/moq_model. Then run `just mir moq_model`.
model-record:
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/wire/Cargo.toml -- record model >.tmp/wire/model.txt
    mv .tmp/wire/model.txt rattle/moq_model/moq.txt

# Compare rattle/flate with zlib-rs in both directions, on moq's compressed tracks and this many random groups. It gets moq from GitHub.
flate count="40000":
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/flate/Cargo.toml -- {{ count }}

# Record a few of those frames as zlib-rs sends them, which `just ci` compares with rattle/flate. Then run `just mir flate`.
flate-record:
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/flate/Cargo.toml -- record >.tmp/wire/frames.txt
    mv .tmp/wire/frames.txt rattle/flate/frames.txt

# Compare what those tracks cost rattle/flate and zlib-rs, with swole (sim or bench).
flate-bench mode *args:
    parity/wire/fetch.sh
    cd parity/flate && nix develop ../..#bench --command quest gate swole {{ mode }} {{ args }} -- --bench flate

# Count what a frame of each takes with zlib-rs, through mir2rs, and as Rattle compiles it at -O3.
flate-native *tracks: toolchain
    parity/wire/fetch.sh
    quest gate rattle/snek.sh prove --o3 rattle/flate/flate_bench
    quest gate cargo build --release --manifest-path parity/flate/Cargo.toml
    nix develop .#bench --command quest gate python3 -I parity/flate/native.py {{ tracks }}

# Compare the cache of rattle/moq_track with moq-net's own, on an eighth of this many random scripts.
track count="4000000":
    parity/wire/fetch.sh
    quest gate cargo run --profile cache --manifest-path parity/wire/Cargo.toml -- {{ count }} track

# Record what moq-net's own cache answers, which `just ci` compares with rattle/moq_track. Then run `just mir moq_track`.
track-record:
    parity/wire/fetch.sh
    quest gate cargo run --profile cache --manifest-path parity/wire/Cargo.toml -- record track >.tmp/wire/track.txt
    mv .tmp/wire/track.txt rattle/moq_track/moq.txt

# Compare how many instructions a group takes in rattle/moq_track and in moq-net, for 1, 64 and 512 readers, with swole.
track-sim:
    parity/wire/fetch.sh
    cd parity/wire && nix develop ../..#bench --command quest gate swole sim -- --bench track

# Have rattle/moq_session talk with moq-net's own sessions, in both directions. It gets moq from GitHub.
session:
    parity/wire/fetch.sh
    quest gate cargo test --manifest-path parity/wire/Cargo.toml --test session

# Compare how many instructions a group takes from one session to another in rattle/moq_session and in moq-net, with swole.
session-sim:
    parity/wire/fetch.sh
    cd parity/wire && nix develop ../..#bench --command quest gate swole sim -- --bench session

# Compare rattle/moq_auth with moq's own crate on every short path and prefix, and this many random inputs of each kind. It gets moq from GitHub.
auth count="4000000":
    parity/auth/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/auth/Cargo.toml -- {{ count }}

# Compare rattle/moq_msf with moq's own crates on this many random inputs of each kind. It gets moq from GitHub.
msf count="4000000":
    parity/msf/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/msf/Cargo.toml -- {{ count }}

# Record what moq's own crates answer, which `just ci` compares with rattle/moq_msf. Then run `just mir moq_msf`.
msf-record:
    parity/msf/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/msf/Cargo.toml -- record >.tmp/msf/moq.txt
    mv .tmp/msf/moq.txt rattle/moq_msf/moq.txt

# List where moq's Rust and TypeScript read an MSF catalog differently, on moq's fuzz seeds and this many random ones.
msf-js count="200000":
    parity/msf/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/msf/Cargo.toml -- catalogs {{ count }} >.tmp/msf/catalogs.jsonl
    quest gate node --disable-warning=ExperimentalWarning parity/msf/compare.ts .tmp/msf/catalogs.jsonl .tmp/msf/moq/js

# Record what moq's own crate answers, which `just ci` compares with rattle/moq_auth. Then run `just mir moq_auth`.
auth-record:
    parity/auth/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/auth/Cargo.toml -- record >.tmp/auth/moq.txt
    mv .tmp/auth/moq.txt rattle/moq_auth/moq.txt

# Compare rattle/moq_mux_core, rattle/moq_mux_fmp4 and rattle/moq_jitter with moq-mux, on this many random inputs of each kind, or of those named. It gets moq from GitHub. A million of `jitter` take 6 CPU-minutes.
mux count="4000000" *kinds:
    parity/mux/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/mux/Cargo.toml -- {{ count }} {{ kinds }}

# Compare each field of rattle/av1_sequence with moq-mux, on real sequence headers and this many random ones. It gets moq from GitHub.
av1 count="1000000":
    parity/av1/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/av1/Cargo.toml -- {{ count }}

# Record what moq-mux says of sequence headers, which `just ci` compares with rattle/av1_sequence. Then run `just mir av1_sequence`.
av1-record:
    parity/av1/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/av1/Cargo.toml -- record >.tmp/av1.txt
    mv .tmp/av1.txt rattle/av1_sequence/moq.txt

# Run moq-mux's own tests of the jitter buffer, with rattle/moq_jitter beside it: both answer each call, and have to agree.
mux-tests:
    parity/mux/fetch.sh
    quest gate cargo test --manifest-path .tmp/mux/moq/rs/moq-mux/Cargo.toml --lib -- jitter::

# Record what moq-mux answers, which `just ci` compares with the port's crates. Then run `just mir moq_mux_core moq_mux_fmp4 moq_jitter`.
mux-record:
    parity/mux/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/mux/Cargo.toml -- record annexb av1 fmp4 times >.tmp/mux/moq.txt
    mv .tmp/mux/moq.txt rattle/moq_mux_core/moq.txt
    quest gate cargo run --profile fuzz --manifest-path parity/mux/Cargo.toml -- record write segment remux scale init pass stream >.tmp/mux/moq.txt
    mv .tmp/mux/moq.txt rattle/moq_mux_fmp4/moq.txt
    quest gate cargo run --profile fuzz --manifest-path parity/mux/Cargo.toml -- record jitter >.tmp/mux/moq.txt
    mv .tmp/mux/moq.txt rattle/moq_jitter/moq.txt

# Compare rattle/hls_export with moq-hls, on this many random scripts of each kind, or of those named. It gets moq from GitHub.
hls-export count="1000000" *kinds:
    parity/hls/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/hls/Cargo.toml -- {{ count }} {{ kinds }}

# Run moq-hls's own tests of its export, and this many random broadcasts through it, with rattle/hls_export beside each rendition: both have to list the same groups and write the same text. Prints what they compared, and why some renditions left the port behind.
hls-export-tests broadcasts="1000":
    parity/hls/fetch.sh
    rm -f .tmp/hls/lockstep.tsv
    cd .tmp/hls/moq && STREAMS={{ broadcasts }} quest gate cargo test -p moq-hls --lib -- --skip import::
    awk -F'\t' '{ n[$1 "\t" $3]++; sum[$1 "\t" $3] += $2 } /DIFFERENT/ { bad = 1 } END { for (it in n) print it "\t" n[it] "\t" sum[it]; exit bad }' .tmp/hls/lockstep.tsv

# Record what moq-hls answers, which `just ci` compares with rattle/hls_export. Then run `just mir hls_export`.
hls-export-record:
    parity/hls/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/hls/Cargo.toml -- record >.tmp/hls/moq.txt
    mv .tmp/hls/moq.txt rattle/hls_export/moq.txt

# Compare rattle/moq_webrtc with moq-webrtc, on this many random scripts of each kind, or of only one. It gets moq from GitHub.
webrtc count="1000000" *kind:
    parity/webrtc/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/webrtc/Cargo.toml -- {{ count }} {{ kind }}

# Run moq-webrtc's own tests, with real WHIP and WHEP handshakes, while the port runs beside each part that it has and has to do
# the same. Without two tests that fill its routing table by hand.
webrtc-lockstep *args:
    parity/webrtc/fetch.sh lockstep
    cd .tmp/webrtc/moq && nix shell --inputs-from ../../.. nixpkgs#ffmpeg-headless --command quest gate cargo test -p moq-webrtc -- --skip model::routing --skip model::guards_matter {{ args }}

# Record what moq-webrtc answers, which `just ci` compares with rattle/moq_webrtc. Then run `just mir moq_webrtc`.
webrtc-record:
    parity/webrtc/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/webrtc/Cargo.toml -- record >.tmp/webrtc/moq.txt
    mv .tmp/webrtc/moq.txt rattle/moq_webrtc/moq.txt

# Compare rattle/kuic_base with the files of moq's own kuic, on this many random inputs of each kind. It gets them from GitHub.
kuic-base count="2000000": (kuic "base" count)

# The same for rattle/kuic_buffer.
kuic-buffer count="500000": (kuic "buffer" count)

# Compare what the buffers and kuic's own cost, with swole (sim counts instructions, bench times).
kuic-buffer-bench mode *args:
    parity/kuic/fetch.sh
    cd parity/kuic && nix develop ../..#bench --command quest gate swole {{ mode }} {{ args }} -- --bench buffer

[private]
kuic crate count:
    parity/kuic/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kuic/Cargo.toml -- {{ crate }} {{ count }}

# Record what kuic itself answers, which `just ci` compares with rattle/kuic_base. Then run `just mir kuic_base`.
kuic-base-record: (kuic-record "base")

# The same for rattle/kuic_buffer.
kuic-buffer-record: (kuic-record "buffer")

[private]
kuic-record crate:
    parity/kuic/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kuic/Cargo.toml -- {{ crate }} record >.tmp/kuic/{{ crate }}.txt
    mv .tmp/kuic/{{ crate }}.txt rattle/kuic_{{ crate }}/moq.txt

# Compare rattle/kodecs_h265 and rattle/kodecs_rtmp_wire with kodecs' own crates, on random inputs for this many seconds. It gets kodecs from GitHub.
kodecs seconds="20":
    parity/kodecs/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kodecs/Cargo.toml -- {{ seconds }}

# Record what kodecs' own crates answer, which `just ci` compares with ours. Then run `just mir kodecs_h265 kodecs_rtmp_wire`.
kodecs-record:
    #!/usr/bin/env bash
    set -euo pipefail
    parity/kodecs/fetch.sh
    for crate in kodecs_h265 kodecs_rtmp_wire; do
        quest gate cargo run --profile fuzz --manifest-path parity/kodecs/Cargo.toml -- record "$crate" >".tmp/$crate.txt"
        mv ".tmp/$crate.txt" "rattle/$crate/kodecs.txt"
    done

# Compare rattle/kodecs_h264 and rattle/opus_range with kodecs' own crates, on random inputs for this many seconds. It gets kodecs from GitHub.
kodecs-syntax seconds="20":
    parity/kodecs_syntax/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kodecs_syntax/Cargo.toml -- {{ seconds }}

# Compare rattle/kodecs_h264 with kodecs-h264 on the conformance streams of ITU-T H.264.1, which it downloads.
kodecs-syntax-streams:
    parity/kodecs_syntax/fetch.sh conformance
    quest gate cargo run --profile fuzz --manifest-path parity/kodecs_syntax/Cargo.toml -- streams

# Compare how many instructions rattle/kodecs_h264 and kodecs-h264 take to read streams, with swole.
kodecs-syntax-sim:
    parity/kodecs_syntax/fetch.sh
    cd parity/kodecs_syntax && nix develop ../..#bench --command quest gate swole sim -- --bench h264

# Record what kodecs' own crates answer, which `just ci` compares with ours. Then run `just mir kodecs_h264 opus_range`.
kodecs-syntax-record:
    #!/usr/bin/env bash
    set -euo pipefail
    parity/kodecs_syntax/fetch.sh
    for crate in kodecs_h264 opus_range; do
        quest gate cargo run --profile fuzz --manifest-path parity/kodecs_syntax/Cargo.toml -- record "$crate" >".tmp/$crate.txt"
        mv ".tmp/$crate.txt" "rattle/$crate/kodecs.txt"
    done

# Compare rattle/kuic_wire with the files of moq's own kuic, on this many random inputs of each kind. It gets them from GitHub.
kuic-wire count="2000000":
    parity/kuic/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kuic_wire/Cargo.toml -- {{ count }}

# Record what kuic itself answers, which `just ci` compares with rattle/kuic_wire. Then run `just mir kuic_wire`.
kuic-wire-record:
    parity/kuic/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kuic_wire/Cargo.toml -- record >.tmp/kuic/wire.txt
    mv .tmp/kuic/wire.txt rattle/kuic_wire/moq.txt

# Compare rattle/kuic_ids with the files of moq's own kuic, on this many random inputs of each kind. It gets them from GitHub.
kuic-ids count="2000000":
    parity/kuic/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kuic_ids/Cargo.toml -- {{ count }}

# Record what kuic itself answers, which `just ci` compares with rattle/kuic_ids. Then run `just mir kuic_ids`.
kuic-ids-record:
    parity/kuic/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kuic_ids/Cargo.toml -- record >.tmp/kuic/ids.txt
    mv .tmp/kuic/ids.txt rattle/kuic_ids/moq.txt

# Compare rattle/kuic_recovery with the files of moq's own kuic, on this many random inputs of each kind. It gets them from GitHub.
kuic-recovery count="2000000":
    parity/kuic/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kuic_recovery/Cargo.toml -- {{ count }}

# Compare what a packet that is sent or received costs there and in kuic, with swole (sim counts instructions, bench times).
kuic-recovery-bench mode *args:
    parity/kuic/fetch.sh
    cd parity/kuic_recovery && nix develop ../..#bench --command quest gate swole {{ mode }} {{ args }} -- --bench recovery

# Record what kuic itself answers, which `just ci` compares with rattle/kuic_recovery. Then run `just mir kuic_recovery`.
kuic-recovery-record:
    parity/kuic/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kuic_recovery/Cargo.toml -- record >.tmp/kuic/recovery.txt
    mv .tmp/kuic/recovery.txt rattle/kuic_recovery/moq.txt

# Compare rattle/qmux with moq's own kuic, on this many random scripts of each kind. It gets moq from GitHub.
qmux count="1000000":
    parity/qmux/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/qmux/Cargo.toml -- {{ count }}

# Record what kuic itself answers, which `just ci` compares with rattle/qmux. Then run `just mir qmux`.
qmux-record:
    parity/qmux/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/qmux/Cargo.toml -- record >.tmp/qmux/moq.txt
    mv .tmp/qmux/moq.txt rattle/qmux/moq.txt

# Compare the kernels on vectors with hand-written Rust, and with themselves on each set of registers (sim, bench, or wasm in wasmtime).
simd-bench mode *args:
    nix develop .#bench --command quest gate mir2rs/tests/simd_bench.sh {{ mode }} {{ args }}
