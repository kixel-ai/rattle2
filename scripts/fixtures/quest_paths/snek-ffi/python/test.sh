#!/usr/bin/env bash
set -euo pipefail
crates=(slab ffi)
snek-ffi/example.sh "$SNEK_FFI_REPLAY" .tmp/replay
for it in "${crates[@]}"; do
	"$SNEK_BIN" ffi "$it" --lang python --out .tmp/python
done
python3 snek-ffi/python/replay.py
