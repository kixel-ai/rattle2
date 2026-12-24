#!/usr/bin/env bash
# bench.sh sim | bench | threads [SWOLE_ARGUMENTS...]
#
# Compares rattle/lock_free with what Rust has for the same. `sim` counts the instructions of one thread, which swole does
# only on x86-64, `bench` times that, and `threads` times threads that run at once.
set -euo pipefail

cd "$(dirname "$0")"
case ${1:-} in
sim | bench) exec swole "$@" -- --bench cost ;;
threads) exec swole bench "${@:2}" -- --bench threads ;;
*)
	sed -n '2,5p' "$0" >&2
	exit 2
	;;
esac
