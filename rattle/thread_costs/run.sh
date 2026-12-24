#!/usr/bin/env bash
# run.sh
#
# What each way to share, to wake and to reply costs, for the README's "Threads and debts": the Rattle programs at `-O3`, and
# our doorbell beside what moq has. It takes about a minute, and needs `perf` and an AMD CPU of Zen 3 or later.
set -euo pipefail

cd "$(dirname "$0")/../.."
rattle/snek.sh prove --unproved rattle/thread_costs
quest gate cargo build -q --release -p doorbell --example costs
exec python3 -I rattle/thread_costs/measure.py .tmp/proofs/thread_costs-unproved target/release/examples/costs
