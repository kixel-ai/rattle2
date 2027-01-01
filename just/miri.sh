#!/usr/bin/env bash
# miri.sh [-- CARGO_ARGUMENT...]
#
# Runs `snek test --target miri`, with as many interpreters as the gate reserves cores and memory for. SNEK_MIRI_JOBS says how many,
# or else `snek` does.
set -euo pipefail

cd "$(dirname "$0")/.."
# Built in the gate too, whose cgroup the run has as well.
budget=$(quest gate rattle/snek.sh test --miri-budget)
read -r jobs mib <<<"$budget"
# The builds keep to the same cores.
export SNEK_MIRI_JOBS=$jobs SNEK_JOBS=$jobs CARGO_BUILD_JOBS=$jobs
# All crates have about 16 hours of tests where nothing passed before, and SNEK_MIRI_JOBS=1 runs them in turn.
exec quest gate --timeout 48h --cpus "$jobs" --memory "${mib}M" rattle/snek.sh test --target miri "$@"
