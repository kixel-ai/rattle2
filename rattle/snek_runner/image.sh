#!/usr/bin/env bash
# image.sh FILE
#
# Links `process.c` with what Rattle wrote to .tmp/proofs/snek_runner.foreign, and writes it to this file. `snek` runs it, by this
# folder's `snek.toml`. The linker reads what Rattle wrote, which we don't trust, so it runs in the sandbox.
set -euo pipefail

cd "$(dirname "$0")/../.."
# shellcheck disable=SC2016 # The inner Bash expands them.
rattle/sandbox.sh --offline --read-proofs bash -euc '
	"$1" -std=c23 -O2 -Wall -Wextra -Werror -pthread -o /tmp/image /ours/snek_runner/process.c /proofs/snek_runner.foreign/imports.o
	cat /tmp/image
' bash "$(command -v cc)" >"$1"
