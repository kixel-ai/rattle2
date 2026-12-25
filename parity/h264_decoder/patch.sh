#!/usr/bin/env bash
# Adds our `spike.rs` and `bins.rs` to the kodecs-h264 that `rattle/h264_mc_spike` and `rattle/h264_cabac_spike` are compared with, so that we
# can call its private decoder. `snek` gets that kodecs into `.tmp/h264_decoder`.
set -euo pipefail

cd "$(dirname "$0")/../.."
lib=.tmp/h264_decoder/kodecs/kodecs-h264/src/lib.rs
if ! grep -q "mod spike;" "$lib"; then
	cat >>"$lib" <<-'RUST'

		#[cfg(feature = "internals")]
		#[path = "../../../../../parity/h264_decoder/kodecs/spike.rs"]
		pub mod spike;
	RUST
fi
cabac=.tmp/h264_decoder/kodecs/kodecs-h264/src/decode/cabac.rs
if ! grep -q "mod bins;" "$cabac"; then
	cat >>"$cabac" <<-'RUST'

		#[cfg(feature = "internals")]
		#[path = "../../../../../../parity/h264_decoder/kodecs/bins.rs"]
		pub mod bins;
	RUST
fi
