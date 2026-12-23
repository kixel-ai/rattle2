#!/usr/bin/env bash
# bench.sh sim | bench [SWOLE_ARGUMENTS...] | latency MESSAGES_PER_SECOND SECONDS READERS | heap READERS
#
# Compares an engine per worker with moq-net's shared track and the least of a shared ring. `sim` counts the instructions of
# all workers in turn, `bench` times them on threads, `latency` prints how old each message was when a reader had it, and
# `heap` what all of it holds. `parity/wire/fetch.sh` has to have run.
set -euo pipefail

cd "$(dirname "$0")"
case ${1:-} in
sim) exec swole "$@" -- --bench fanout ;;
bench) exec swole "$@" -- --bench threads ;;
latency | heap) exec cargo run -q --release -- "$@" ;;
*)
	sed -n '2,6p' "$0" >&2
	exit 2
	;;
esac
