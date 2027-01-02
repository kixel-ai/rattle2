#!/usr/bin/env bash
set -euo pipefail
own=$PWD/snek-ffi/javascript
"$SNEK_BIN" ffi "$own/jobs" --lang node --out .tmp/node
node "$own/replay.mjs"
