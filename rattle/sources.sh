#!/usr/bin/env bash
# Prints the hash of each file that the MIR and the interpreter's answers come from. If one changes, run `just mir`.
set -euo pipefail

cd "$(dirname "$0")/.."
git ls-files -co --exclude-standard -- rattle/{spike,boundary,clock,comb,kio,rand_pcg,kongest,mirtext,rangemap,wait} rattle/{pin.sh,print.sh,cases.py} |
	grep -Ev '^rattle/([a-z/]*/mir/|comb/(bugs.py|LICENSE)$|rangemap/bugs.py$|wait/(bugs.py$|race/))' | LC_ALL=C sort -u | xargs -d '\n' sha256sum
