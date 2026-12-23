#!/usr/bin/env bash
# Runs the tests of `boundary`, `comb`, `rangemap`, `slab`, `wait`, `kongest`, `moq_wire` and `moq_model` on wasm32, and checks that it refuses `spike`, which Rattle proved only for x86-64.
set -euo pipefail

cd "$(dirname "$0")/../.."
export CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime
cargo test -p boundary -p comb -p rangemap@0.0.0 -p slab -p rattle-slab -p wait -p kongest -p moq_wire -p moq_model -p rattle-model --tests --target wasm32-wasip1
cargo build -p boundary -p comb -p rangemap@0.0.0 -p rattle-slab -p rattle-wait -p kongest -p moq_wire -p rattle-model --target wasm32-unknown-unknown
if output=$(cargo build -p spike --target wasm32-wasip1 2>&1); then
	echo "spike builds for wasm32"
	exit 1
fi
grep -F "Rattle proved \`spike\` only for x86_64-linux, which has 64 bits" <<<"$output"
