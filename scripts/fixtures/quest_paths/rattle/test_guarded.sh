#!/usr/bin/env bash
set -euo pipefail
if [ -z "${SNEK_BIN:-}" ]; then
	cargo build -q -p snek --bin snek
fi
