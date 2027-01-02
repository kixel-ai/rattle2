#!/usr/bin/env bash
# helpers.sh
#
# Prints the hash of the sources of each tool in an ARM64 bundle, as its `helpers.sha256` has them. `helper_source_hash` in
# snek/src/repo.rs takes the same hashes, and trusts no tool whose sources changed.
set -euo pipefail

cd "$(dirname "$0")/.."
for helper in join hosted_mir mirtext interpret lines; do
	case $helper in
	join) sources=(rattle/corpus/join/src) ;;
	hosted_mir) sources=(rattle/hosted/make.py rattle/hosted/src rattle/mirtext/src/{file,json,names,print}.rt) ;;
	mirtext) sources=(rattle/mirtext/src) ;;
	interpret) sources=(rattle/interpret/src rattle/interpret.sh) ;;
	lines) sources=(rattle/lines/src rattle/lines/make.py) ;;
	esac
	hash=$(find "${sources[@]}" rattle/steps.py -name __pycache__ -prune -o -type f -print | LC_ALL=C sort | xargs sha256sum | sha256sum)
	echo "${hash%% *} $helper"
done
