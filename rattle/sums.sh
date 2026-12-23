#!/usr/bin/env bash
# The hash of each file that decides whether `just prove` passes. `just ci` holds them to the ones that it recorded.
set -euo pipefail

cd "$(dirname "$0")/.."
git ls-files -z --cached --others --exclude-standard -- \
	rattle/{kio,rand_pcg,kongest,parity} rattle/{pin.sh,MODULE.bazel,MODULE.bazel.lock} parity/kongest |
	sort -z | xargs -0 sha256sum
