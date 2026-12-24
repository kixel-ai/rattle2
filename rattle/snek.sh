#!/usr/bin/env bash
# snek.sh ARGUMENT...
#
# Runs this checkout's `snek`, for scripts that may be in any folder.
set -euo pipefail

exec cargo run -q --manifest-path "$(dirname "$0")/../Cargo.toml" -p snek -- "$@"
