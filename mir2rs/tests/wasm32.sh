#!/usr/bin/env bash
# Runs `boundary`'s tests on wasm32, and checks that it refuses `spike`, which Rattle proved only for x86-64.
set -euo pipefail

cd "$(dirname "$0")/../.."
export CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime
cargo test -p boundary --tests --target wasm32-wasip1
cargo build -p boundary --target wasm32-unknown-unknown
if output=$(cargo build -p spike --target wasm32-wasip1 2>&1); then
	echo "spike builds for wasm32"
	exit 1
fi
grep -F "Rattle proved \`spike\` only for x86_64-linux, which has 64 bits" <<<"$output"
