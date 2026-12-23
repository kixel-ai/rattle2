#!/usr/bin/env bash
# Prints the hash of each file that the MIR and the interpreter's answers come from. If one changes, run `just mir`.
set -euo pipefail

cd "$(dirname "$0")/.."
git ls-files -co --exclude-standard -- rattle/{spike,boundary,clock,mirtext} rattle/{.bazelrc,.bazelversion,MODULE.bazel,MODULE.bazel.lock,pin.sh,print.sh,cases.py} |
	grep -v '^rattle/[a-z]*/mir/' | LC_ALL=C sort -u | xargs -d '\n' sha256sum
