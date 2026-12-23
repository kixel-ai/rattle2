#!/usr/bin/env bash
# mir.sh
#
# Proves `shard` as a program of its own, and writes the MIR that its verdict covers to `.tmp/native/mir`, for
# `parity/native/shard` to translate. It isn't in the repository, since nothing but the benchmark has a use for it.
set -euo pipefail

cd "$(dirname "$0")/../.."
mapfile -t crates < <(rattle/native_relay/crates.sh)
crates=("${crates[@]::${#crates[@]}-1}")
libraries=()
for crate in "${crates[@]::${#crates[@]}-1}"; do libraries+=("${crate##*/rattle/}"); done
mapfile -t exports < <(grep -o '"shard::[^"]*"' parity/native/shard/mir2rs.toml | tr -d '"')
rattle/sandbox.sh --offline --proofs python3 -I /ours/steps.py mirtext
rattle/prove.sh --executable "${crates[@]}"
out=.tmp/native/mir
mkdir -p "$out"
rattle/sandbox.sh --offline --proofs /ours/print.sh native_relay/shard "${libraries[*]}" "" "${exports[*]}" "" </dev/null | awk -v out="$out" '
	/^== / { file = ""; if ($2 ~ /^(program\.mir|interface\.txt)$/) file = out "/" $2; next }
	file { print > file }'
