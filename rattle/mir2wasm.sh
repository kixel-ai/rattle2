#!/usr/bin/env bash
# Proves rattle/mir2wasm with the pinned Rattle, rewrites the modules that it makes of Rattle's MIR, and tests them and what
# it refuses. `just ci` tests the same modules, without Rattle.
set -euo pipefail

cd "$(dirname "$0")/.."
sources=$(rattle/sources.sh mir2wasm)
rattle/prove.sh --executable rattle/wasm rattle/mir2wasm
python3 rattle/mir2wasm/tests/compiler.py
echo "$sources" >rattle/mir2wasm/modules/sources.sha256
python3 rattle/mir2wasm/tests/run.py
python3 rattle/mir2wasm/tests/refuse.py
