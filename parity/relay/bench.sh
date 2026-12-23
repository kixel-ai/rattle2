#!/usr/bin/env bash
# bench.sh sim [OPTIONS OF SWOLE...] | test
#
# Counts, in Valgrind, what a relay does for each message that a viewer of a chat track gets: with moq-net as it is, moq's own
# ring, `rattle/fanout` with a reader for each viewer or for each worker, and an engine per worker. `test`
# checks what becomes of groups of many frames. `fetch.sh` has to have run.
set -euo pipefail

cd "$(dirname "$0")"
case ${1:-} in
sim) exec swole "$@" -- --bench chat ;;
test) exec cargo test --release --test groups ;;
*)
	sed -n '2,6p' "$0" >&2
	exit 2
	;;
esac
