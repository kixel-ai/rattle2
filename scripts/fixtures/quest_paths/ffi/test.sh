#!/usr/bin/env bash
set -euo pipefail
"$SNEK_BIN" ffi ffi --lang python --out .tmp/ffi
node --experimental-strip-types snek-ffi/javascript/consumer.ts
