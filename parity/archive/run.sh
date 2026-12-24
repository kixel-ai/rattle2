#!/usr/bin/env bash
# run.sh compare CRATE COUNT | run.sh record CRATE
#
# Runs our tests in moq-archive, on this many random inputs of each kind, or prints what it answers to fewer.
set -euo pipefail

cd "$(dirname "$0")/../.."
compare() {
	cargo test --manifest-path .tmp/archive/moq/Cargo.toml -p moq-archive --lib parity -- "$@" >&2
}
case $1 in
compare) ARCHIVE_COUNT=$3 compare --nocapture ;;
record)
	answers=$PWD/.tmp/archive/answers
	rm -rf "$answers"
	mkdir -p "$answers"
	ARCHIVE_COUNT=5000 ARCHIVE_RECORD=$answers compare
	cat "$answers"/*
	;;
esac
