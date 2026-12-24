#!/usr/bin/env bash
# run.sh compare CRATE COUNT | run.sh record CRATE
#
# Runs our tests in moq-relay, on this many random scripts of each kind, or prints what it does with fewer.
set -euo pipefail

cd "$(dirname "$0")/../.."
answers=$PWD/.tmp/handoff/answers
cd .tmp/handoff/moq
compare() {
	nix develop --command cargo test -p moq-relay --features test-support --lib parity:: -- "$@" >&2
}
case $1 in
compare) HANDOFF_COUNT=$3 compare --nocapture ;;
record)
	rm -rf "$answers"
	mkdir -p "$answers"
	HANDOFF_COUNT=200 HANDOFF_RECORD=$answers compare
	cat "$answers"/*
	;;
esac
