#!/usr/bin/env bash
# Runs in the sandbox. Proves `wait` and `race`, runs `wait`'s tests and `race`, and checks that Rattle refuses each planted bug.
set -euo pipefail

cd /ours
# Rattle refuses any axiom that a rule doesn't list, and these list none.
bazel build //wait //wait/race
bazel test --test_output=errors //wait:wait_test
bin=$(bazel info bazel-bin 2>/dev/null)
# Each run has 500 rounds.
for _ in $(seq 20); do
	"$bin/wait/race/race"
done
python3 -I wait/bugs.py
