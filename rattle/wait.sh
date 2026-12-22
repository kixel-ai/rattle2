#!/usr/bin/env bash
# Proves rattle/wait with the pinned Rattle, runs its tests and its two-thread program, and checks that planted bugs are refused.
set -euo pipefail

cd "$(dirname "$0")/.."
# Only the downloads need the network.
rattle/sandbox.sh bash -c 'cd /ours && bazel build --nobuild //wait //wait:wait_test //wait/race'
rattle/sandbox.sh --offline /ours/wait/prove.sh
