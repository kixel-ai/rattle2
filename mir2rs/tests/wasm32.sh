#!/usr/bin/env bash
# Runs the tests of `boundary`, `comb`, `rangemap`, `slab`, `worker`, `wait`, `hls`, `fanout`, `kongest`, `varint`, `moq_wire`, `moq_auth`, `moq_route`, `moq_model`, `moq_track`, `kuic_base`, `kuic_buffer`, `kuic_wire`, `kuic_ids`, `h264_transform`, `wire_simd`, `moq_archive`, `kodecs_rtmp_wire`, `kodecs_h265` and `moq_mux_core` on wasm32, and checks that it refuses `spike`, which Rattle proved only for x86-64.
# It builds them for size, as a page does, so this also runs what `mir2rs` writes for that. The debug checks stay.
set -euo pipefail

cd "$(dirname "$0")/../.."
export CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime
export CARGO_PROFILE_TEST_OPT_LEVEL=z CARGO_PROFILE_DEV_OPT_LEVEL=z
cargo test -p boundary -p comb -p rangemap@0.0.0 -p slab -p rattle-slab -p worker -p wait -p hls -p fanout -p kongest -p varint -p moq_wire -p moq_auth -p moq_route -p moq_model -p rattle-model -p moq_track -p rattle-track -p kuic_base -p kuic_buffer -p rattle-kuic-buffer -p kuic_wire -p kuic_ids -p h264_transform -p wire_simd -p moq_archive -p kodecs_rtmp_wire -p kodecs_h265 -p moq_mux_core -p rattle-mux -p rattle2-moq --tests --target wasm32-wasip1
cargo build -p boundary -p comb -p rangemap@0.0.0 -p rattle-slab -p rattle-worker -p rattle-wait -p hls -p fanout -p kongest -p varint -p moq_wire -p moq_auth -p moq_route -p rattle-model -p rattle-track -p kuic_base -p kuic_buffer -p rattle-kuic-buffer -p kuic_wire -p kuic_ids -p h264_transform -p wire_simd -p moq_archive -p kodecs_rtmp_wire -p kodecs_h265 -p moq_mux_core -p rattle-mux -p rattle2-moq --target wasm32-unknown-unknown
if output=$(cargo build -p spike --target wasm32-wasip1 2>&1); then
	echo "spike builds for wasm32"
	exit 1
fi
grep -F "Rattle proved \`spike\` only for x86_64-linux, which has 64 bits" <<<"$output"
