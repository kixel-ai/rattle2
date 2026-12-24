#!/usr/bin/env bash
# Runs the tests of the generated crates that have `wasm32` in their `snek.toml` on wasm32-wasip1, in wasmtime, and checks that
# it refuses `spike`, which Rattle proved only for x86-64.
# It builds them for size, as a page does, so this also runs what `mir2rs` writes for that. The debug checks stay.
set -euo pipefail

cd "$(dirname "$0")/../.."
packages=$(rattle/snek.sh rs packages wasm32)
mapfile -t crates <<<"$packages"
packages=$(rattle/snek.sh rs packages wasm32 --build)
mapfile -t built <<<"$packages"
export CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime
export CARGO_PROFILE_TEST_OPT_LEVEL=z CARGO_PROFILE_DEV_OPT_LEVEL=z
cargo test "${crates[@]/#/-p}" --tests --target wasm32-wasip1
cargo build "${built[@]/#/-p}" --target wasm32-unknown-unknown
if output=$(cargo build -p spike --target wasm32-wasip1 2>&1); then
	echo "spike builds for wasm32"
	exit 1
fi
grep -F "Rattle proved \`spike\` only for x86_64-linux, which has 64 bits" <<<"$output"
