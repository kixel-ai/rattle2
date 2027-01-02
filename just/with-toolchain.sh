#!/usr/bin/env bash
# with-toolchain.sh [--unsafe-rust-runner] COMMAND [ARGUMENT]...
#
# Runs `snek toolchain`, with that flag if given, and then `snek COMMAND`, which must be one that rattle/snek.sh runs with what
# proves. Cargo builds or checks that `snek` once for both.
set -euo pipefail

flags=()
if [ "${1:-}" = --unsafe-rust-runner ]; then
	flags+=("$1")
	shift
fi
[ "$#" -gt 0 ] || { echo "usage: with-toolchain.sh [--unsafe-rust-runner] COMMAND [ARGUMENT]..." >&2 && exit 2; }

snek=$(dirname "$0")/../rattle/snek.sh
SNEK_BIN=$("$snek" --binary "$1")
export SNEK_BIN
"$snek" toolchain ${flags[@]+"${flags[@]}"}
exec "$snek" "$@"
