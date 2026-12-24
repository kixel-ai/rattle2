#!/usr/bin/env bash
# Proves rattle/fanout with the pinned Rattle, runs its tests and its two-thread program, and checks that planted bugs are refused.
set -euo pipefail

cd "$(dirname "$0")/.."
rattle/snek.sh prove --executable rattle/history rattle/fanout rattle/fanout/fanout_race
# Each run has 60 rounds.
rattle/sandbox.sh --offline --proofs bash -euc 'for _ in {1..20}; do /proofs/fanout_race; done'
rattle/snek.sh prove --tests rattle/history rattle/fanout
python3 -Iu rattle/fanout/bugs.py
