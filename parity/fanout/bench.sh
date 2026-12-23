#!/usr/bin/env bash
# bench.sh sim | bench [OPTIONS OF SWOLE...]
#
# Compares `rattle/fanout` with what moq has. `sim` counts the instructions of each message in Valgrind, with one thread as
# every worker. `bench` times real threads, and counts theirs where Linux lets it.
set -euo pipefail

cd "$(dirname "$0")"
list=$(mktemp)
trap 'rm -f "$list"' EXIT
case ${1:-} in
sim) kind=frame ;;
bench) kind=threads ;;
*)
	sed -n '2,5p' "$0" >&2
	exit 2
	;;
esac
for by in moq-net moq-ring rattle rattle-per-worker; do
	for workers in 1 4 16; do echo "benches/fanout.rs::${kind}[$by/$workers]"; done
done >"$list"
swole "$@" --benchmarks "$list" -- --bench fanout
