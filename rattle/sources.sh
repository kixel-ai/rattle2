#!/usr/bin/env bash
# Prints the hash of each file that the MIR and the interpreter's answers come from. If one changes, run `just mir`.
set -euo pipefail

cd "$(dirname "$0")/.."
git ls-files -co --exclude-standard -- 'rattle/*.rt' 'rattle/*.antt' 'rattle/*.bazel*' rattle/pin.sh rattle/prove.sh rattle/cases.py |
	LC_ALL=C sort -u | while read -r file; do if [ -f "$file" ]; then sha256sum "$file"; fi; done
