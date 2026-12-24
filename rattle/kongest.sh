#!/usr/bin/env bash
# Proves rattle/kongest and its stand-ins with the pinned Rattle, and compares them with moq's kongest and the real
# crates. It also records what the stand-ins gave, which `just ci` compares.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
kongest() { cargo run -q --release --locked --manifest-path parity/kongest/Cargo.toml -- "$@"; }
port() { rattle/sandbox.sh --offline --proofs /proofs/parity-unproved; }

crates=(rattle/kio rattle/rand_pcg rattle/kongest)
rattle/snek.sh prove "${crates[@]}"
rattle/snek.sh prove --unproved "${crates[@]}" rattle/parity

kongest calls >"$work/calls"
port <"$work/calls" >"$work/answers"
kongest check <"$work/answers"

cargo run -q -p parity >"$work/calls"
port <"$work/calls" >"$work/stand_ins"
mv "$work/stand_ins" parity/stand_ins.txt
cargo test -q -p parity
