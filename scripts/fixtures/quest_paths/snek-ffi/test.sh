#!/usr/bin/env bash
set -euo pipefail
crates=(slab)
snek-ffi/programs.sh
snek-ffi/example.sh "$SNEK_FFI_REPLAY" .tmp/replay
for it in "${crates[@]}"; do
	"$SNEK_BIN" ffi "$it" --lang c --out .tmp/c
done
