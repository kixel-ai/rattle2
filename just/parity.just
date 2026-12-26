# Compares ports with what they were ported from.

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

# Compare their cryptography, as `just third-party-prove` made it, with Wycheproof, and with rind and aws-lc on random inputs, and shake hands with rustls.
[group('parity')]
crypto-check count="500" seed="1": toolchain
    parity/crypto/fetch.sh
    quest gate cargo run --release --manifest-path parity/crypto/Cargo.toml -- check {{ count }} {{ seed }}

# Test what becomes of groups of many frames in moq's relay with these designs in it, which `just rs-bench worker fanout` counts. It gets moq from GitHub.
[group('parity')]
relay-test:
    rattle/snek.sh upstream parity/relay
    cd parity/relay && nix develop ../.. --command quest gate cargo test --release --test groups

# Test the translated comb filter inside kodecs-opus (debug, release or asan), or compare their speed (sim or bench).
[group('parity')]
comb mode:
    quest gate generated/comb/kodecs.sh {{ mode }}

# Decode conformance streams of AAC, which it downloads, with oxideav-aac's own kernels and with ours in it, and with FFmpeg.
[group('parity')]
aac-vectors:
    rattle/snek.sh upstream parity/aac
    quest gate parity/aac/vectors.sh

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

# Prove rattle/kongest and its stand-ins with the pinned Rattle, and compare them with moq's kongest and the real crates.
[group('parity')]
kongest: toolchain
    quest gate rattle/kongest.sh

# Run rattle/kuic_conn and what it sends and reads with, unproved and in Rattle's interpreter, and that many random connections. `record` writes down what the first two print, and `bulk` times packets.
[group('parity')]
kuic-packets *args: toolchain
    quest gate rattle/kuic_packets.sh {{ args }}

# Ask moq's TypeScript what the scripts of rattle/moq_track ask moq-net's track, on the recorded inputs and this many random ones of each kind.
[group('parity')]
track-js count="20000":
    rattle/snek.sh upstream parity/net
    parity/npm.sh net pako
    quest gate cargo build --profile cache --manifest-path parity/net/Cargo.toml
    quest gate node --disable-warning=ExperimentalWarning parity/js/track.ts .tmp/net/moq/js {{ count }}

# Compare the recorded QMux scalar calls with moq/js. Endpoint scripts remain a Rust differential test because moq/js has no endpoint oracle.
[group('parity')]
qmux-js:
    rattle/snek.sh upstream parity/qmux
    quest gate node --disable-warning=ExperimentalWarning parity/js/qmux.ts rattle/qmux/mir/calls.txt .tmp/qmux/moq/js

# Run the recorded web corpus in all three caller engines. This is a differential runtime test,
# not a Rattle proof, and includes the generated declaration and reserved-memory checks.
[group('parity')]
web-cores:
    env -u MIR2WASMGC_FAST quest gate cargo test -p mir2wasmgc --test web
    quest gate ffi/test.sh typescript
    quest gate just ffi-js
    quest gate just track-js 20000
    quest gate just qmux-js
    quest gate just gc-bench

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
