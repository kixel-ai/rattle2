#!/usr/bin/env bash
# Runs in the sandbox. Proves `wait` and `race`, runs `wait`'s tests and `race`, and checks that Rattle refuses each planted bug.
set -euo pipefail

cd /ours
bazel build //wait //wait/race
bazel test --test_output=errors //wait:wait_test
bin=$(bazel info bazel-bin 2>/dev/null)
# A rule that lists no axioms allows none, and a verdict lists any that it trusts.
if [ -s "$bin/wait/race/race.verdict.axioms" ]; then
	cat "$bin/wait/race/race.verdict.axioms"
	exit 1
fi
# Each run has 500 rounds.
for _ in $(seq 20); do
	"$bin/wait/race/race"
done
python3 -I wait/bugs.py
