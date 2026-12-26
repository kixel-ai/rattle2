#!/usr/bin/env bash
# test_runner.sh
#
# Proves rattle/snek_runner given its axioms, and has the program that this compiles decide what `snek` does: all of rattle/test.sh, what
# a planner that lies gets away with, and that it says the same of every crate here as the Rust.
set -euo pipefail

cd "$(dirname "$0")/.."
rattle/snek.sh prove snek_runner
cargo test -q -p snek --no-run
export SNEK_RUNNER=$PWD/.tmp/proofs/snek_runner
cargo test -q -p snek runner:: -- --ignored
diff <(env -u SNEK_RUNNER rattle/snek.sh status --json) <(rattle/snek.sh status --json)
rattle/test.sh
