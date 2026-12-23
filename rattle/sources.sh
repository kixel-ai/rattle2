#!/usr/bin/env bash
# sources.sh PROGRAM
#
# Prints the hash of each file that the MIR and the interpreter's answers of a program come from. If one changes, run
# `just mir PROGRAM`. For `mir2wasm` it is what its modules come from, which `just mir2wasm` rewrites.
set -euo pipefail

cd "$(dirname "$0")/.."
mapfile -t folders < <(rattle/crates.sh "$1")
{
	git ls-files -co --exclude-standard -- "${folders[@]/#/rattle/}" rattle/{mirtext,pin.sh,print.sh,cases.py} |
		grep -Ev '^rattle/([a-z_/]*/mir/|comb/LICENSE$|[a-z_]*/bugs\.py$|wait/race/|hls/players/|mir2wasm/(README|bench|modules|tests))'
	if [ "$1" = mir2wasm ]; then printf 'rattle/%s/mir/program.mir\n' spike comb varint; fi
} | LC_ALL=C sort -u | xargs -d '\n' sha256sum
