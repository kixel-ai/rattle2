#!/usr/bin/env bash
# Record the Rattle stand-ins' answers for the parity crate to check against kio and rand_pcg.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

rattle/snek.sh fetch --sources
external_kio=$(python3 -I rattle/kuic_packets_script/crates.py --bindings | awk -F '\t' '$1 == "kio" { print $2 }')
[ -n "$external_kio" ] || {
	echo "the pinned external kio is absent" >&2; exit 1
}
rattle/snek.sh prove --unproved "$external_kio" rattle/rand_pcg rattle/parity
cargo run -q -p parity >"$work/calls"
rattle/sandbox.sh --offline --proofs /proofs/parity-unproved <"$work/calls" >"$work/stand_ins"
mv "$work/stand_ins" parity/stand_ins.txt
cargo test -q -p parity
