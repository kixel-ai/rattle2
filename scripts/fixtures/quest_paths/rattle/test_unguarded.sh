#!/usr/bin/env bash
set -euo pipefail
cargo build -q -p snek
"$SNEK_BIN" status varint
