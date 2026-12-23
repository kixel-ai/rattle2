#!/usr/bin/env bash
# sources.sh PROGRAM
#
# Prints the hash of each file that the MIR and the interpreter's answers of a program come from. If one changes, run
# `just mir PROGRAM`.
set -euo pipefail

cd "$(dirname "$0")/.."
# The crates that it is proved with come before it.
mapfile -t folders < <(rattle/crates.sh "$1")
git ls-files -co --exclude-standard -- "${folders[@]}" rattle/{mirtext,pin.sh,print.sh,cases.py} |
	grep -Ev '^rattle/([a-z_]*/mir/|comb/LICENSE$|[a-z_]*/bugs\.py$)' | LC_ALL=C sort -u | xargs -d '\n' sha256sum
