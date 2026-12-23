#!/usr/bin/env bash
# Proves rattle/fanout with the pinned Rattle, runs its tests and its two-thread program, and checks that planted bugs are refused.
set -euo pipefail

cd "$(dirname "$0")/.."
rattle/prove.sh --executable rattle/history rattle/fanout rattle/fanout/race
# Each run has 60 rounds.
rattle/sandbox.sh --offline --proofs bash -euc 'for _ in {1..20}; do /proofs/race; done'
rattle/prove.sh --tests rattle/history rattle/fanout
python3 -Iu rattle/fanout/bugs.py
