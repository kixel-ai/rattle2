#!/usr/bin/env bash
# bench.sh [ROUNDS] [WORKERS]
#
# Compares `rattle/native_relay` as Rattle compiles it at `-O3` with the same shard as `mir2rs` translates it, behind a loop
# in Rust. It proves both, runs the relay's test on both, and then takes about 9 seconds for each relay, round and number of
# workers, such as 1,4. The counters need `perf`.
set -euo pipefail

cd "$(dirname "$0")/../.."
rattle/snek.sh prove --check shard
quest gate cargo build --release --manifest-path parity/native/Cargo.toml
rattle/native_relay/run.sh
built=parity/native/target/release
rattle/native_relay/run.sh "$built/relay"
# moq's harness measures on the same cores, and takes this lock too.
echo "waiting for /tmp/moq-bench.lock" >&2
flock /tmp/moq-bench.lock python3 -I parity/native/bench.py "${1:-3}" "${2:-1,4}" .tmp/proofs/native_relay "$built/relay" "$built/load"
