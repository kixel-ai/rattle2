#!/usr/bin/env bash
# process.sh [ROUNDS] [WORKERS...]
#
# Counts the instructions of a real moq-relay process for each frame it delivers, with moq's own harness and `chat`
# benchmark: 2,000 viewers over QUIC, on cores of their own. It takes 20 seconds for each design, round and number of
# workers. PARITY_DESIGNS picks among the designs. `summary.py` prints the medians. `just relay-process` runs it.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
rounds=${1:-3}
shift || true
(($#)) || set -- 1 4
read -ra designs <<<"${PARITY_DESIGNS:-moq-net moq-ring fanout fanout-per-worker engines}"
runs=$here/../../.tmp/relay/runs
rm -rf "$runs"
mkdir -p "$runs"
cd "$here/../../.tmp/relay/moq"
for ((round = 0; round < rounds; round++)); do
	for workers in "$@"; do
		for ((i = 0; i < ${#designs[@]}; i++)); do
			# No design always goes first.
			design=${designs[(i + round) % ${#designs[@]}]}
			echo "round $((round + 1)), $workers workers, $design" >&2
			PARITY_DESIGN=$design PARITY_WORKERS=$workers \
				BENCH_ARTIFACTS=$runs/$design-$workers-$round \
				BENCH_RELAY_CPUS=${BENCH_RELAY_CPUS:-4-7} BENCH_GENERATOR_CPUS=${BENCH_GENERATOR_CPUS:-0-3} \
				BENCH_INSTRUCTION_PERIOD=${BENCH_INSTRUCTION_PERIOD:-100000007} \
				BENCH_RUNTIME_ROUNDS=1 just bench-profile instructions chat "$workers" >"$runs/log" 2>&1 ||
				{
					tail -n 40 "$runs/log" >&2
					exit 1
				}
		done
	done
done
python3 -I "$here/summary.py" "$runs"
