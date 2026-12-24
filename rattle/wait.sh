#!/usr/bin/env bash
# Proves rattle/wait with the pinned Rattle, and runs its tests and its two-thread program.
set -euo pipefail

cd "$(dirname "$0")/.."
# Rattle refuses any axiom that isn't listed, and the driver lists none.
rattle/snek.sh prove --executable rattle/history rattle/wait rattle/wait/wait_race
# Each run has 500 rounds.
rattle/sandbox.sh --offline --proofs bash -euc 'for _ in {1..20}; do /proofs/wait_race; done'
rattle/snek.sh prove --tests rattle/history rattle/wait
