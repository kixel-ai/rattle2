#!/usr/bin/env bash
# Runs in the sandbox. Proves `kongest` and its stand-ins, and then runs the calls on stdin on them.
set -euo pipefail

exec 3>&1 >&2
cat >/tmp/calls

cd /ours
bazel build //kio //rand_pcg //kongest //parity
"$(bazel info bazel-bin 2>/dev/null)/parity/parity" </tmp/calls >&3
