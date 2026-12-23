#!/usr/bin/env bash
# bench.sh sim | bench [SWOLE_ARGUMENTS...]
#
# Compares the translated slabs with moq's frame storage. `sim` counts instructions and simulates the caches, which swole
# does only on x86-64, and `bench` times.
set -euo pipefail

cd "$(dirname "$0")/.."
case ${1:-} in
sim | bench)
	exec swole "$@" -- -p rattle-slab --bench slab
	;;
*)
	sed -n '2,5p' "$0" >&2
	exit 2
	;;
esac
