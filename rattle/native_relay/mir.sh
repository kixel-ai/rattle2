#!/usr/bin/env bash
# mir.sh
#
# Proves `shard` as a program of its own, and writes the MIR that its verdict covers to `.tmp/native/mir`, for
# `parity/native/shard` to translate. It isn't in the repository, since nothing but the benchmark has a use for it.
set -euo pipefail

cd "$(dirname "$0")/../.."
mapfile -t crates < <(rattle/native_relay/crates.sh)
crates=("${crates[@]::${#crates[@]}-1}")
folders=("${crates[@]##*/rattle/}")
libraries=("${folders[@]::${#folders[@]}-1}")
mapfile -t exports < <(grep -o '"shard::[^"]*"' parity/native/shard/mir2rs.toml | tr -d '"')
rattle/snek.sh prove --executable "${crates[@]}"
rattle/sandbox.sh --offline --proofs python3 -I /ours/steps.py mirtext
# What `print.sh` reads beside the MIR: the names in each crate, and what macros wrote.
# shellcheck disable=SC2016 # The inner Bash expands it.
rattle/sandbox.sh --offline --proofs bash -euc '
	known=()
	for name in core std; do known+=(--interface "/stdlib/crates/$name.rti" --codegen-interface "/stdlib/crates/$name.rtc"); done
	for folder; do
		name=${folder##*/} root=lib own=()
		if [ "$name" = shard ]; then root=main; fi
		own=(--crate-name "$name" "${known[@]}" "/ours/$folder/src/$root.rt")
		/stdlib/rattle interface --output "/proofs/$name.rti" --codegen-output "/proofs/$name.rtc" "${own[@]}"
		known+=(--interface "/proofs/$name.rti" --codegen-interface "/proofs/$name.rtc")
	done
	/stdlib/rattle expand --output /proofs/shard.expansion "${own[@]}"' interfaces "${folders[@]}"
out=.tmp/native/mir
mkdir -p "$out"
rattle/sandbox.sh --offline --proofs /ours/print.sh native_relay/shard "${libraries[*]}" "" "${exports[*]}" "" </dev/null | awk -v out="$out" '
	/^== / { file = ""; if ($2 ~ /^(program\.mir|interface\.txt)$/) file = out "/" $2; next }
	file { print > file }'
