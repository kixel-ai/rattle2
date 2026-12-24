#!/usr/bin/env bash
# Proves rattle/mir2wasm with the pinned Rattle, rewrites the modules that it makes of Rattle's MIR, and tests them and what
# it refuses.
set -euo pipefail

cd "$(dirname "$0")/.."
rattle/snek.sh prove --executable rattle/wasm rattle/mir2wasm
python3 rattle/mir2wasm/tests/compiler.py
python3 rattle/mir2wasm/tests/run.py &
python3 rattle/mir2wasm/tests/coverage.py
python3 rattle/mir2wasm/tests/small.py
python3 rattle/mir2wasm/tests/refuse.py
wait $!
