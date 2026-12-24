#!/usr/bin/env bash
# Adds our `kodecs-rtmp` folder to the crate of that name of the kodecs that `rattle/kodecs_rtmp_wire` ports, so that our cases
# can call what is private to it. `snek` gets that kodecs into `.tmp/kodecs`.
set -euo pipefail

cd "$(dirname "$0")/../.."
lib=.tmp/kodecs/kodecs/kodecs-rtmp/src/lib.rs
if ! grep -q "mod wire;" "$lib"; then
	cat >>"$lib" <<-'RUST'

		#[path = "../../../../../parity/kodecs/kodecs-rtmp/wire.rs"]
		#[allow(missing_docs)]
		pub mod wire;
	RUST
fi
