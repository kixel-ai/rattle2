#!/usr/bin/env bash
# test_runner.sh [SCRIPT...]
#
# Tests rattle/snek_runner, the program that decides for `snek` where `SNEK_RUNNER` names it. It tries both axioms about its C, has a
# planner lie to it about crates that Rattle proves, and compares what it says of every crate here with what the Rust says. Then it
# runs these with it, such as rattle/test.sh.
set -euo pipefail

cd "$(dirname "$0")/.."
# It is itself proven without it.
unset SNEK_RUNNER
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cc -std=c23 -g -O1 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all \
	-o "$work/process_test" rattle/snek_runner/process_test.c
"$work/process_test"

rattle/snek.sh prove snek_runner
# The next `snek prove` may write it again.
cp .tmp/proofs/snek_runner "$work/runner"
rattle/snek.sh status --json >"$work/rust.json"
export SNEK_RUNNER=$work/runner
rattle/snek.sh status --json >"$work/rattle.json"
diff "$work/rust.json" "$work/rattle.json"
cargo test -q -p snek --bin snek runner:: -- --ignored
for it in "$@"; do "$it"; done
