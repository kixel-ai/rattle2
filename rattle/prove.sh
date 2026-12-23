#!/usr/bin/env bash
# Proves `rattle/kongest` and its stand-ins with the pinned Rattle, and compares them with the real crates. Then it
# records what the stand-ins gave, which `just ci` compares too, and the hash of every file that this covers.
set -euo pipefail

cd "$(dirname "$0")/.."

# The port has to be compared with the commit that it was ported from.
commit=$(sed -n 's/.*moq-dev\/moq", rev = "\([0-9a-f]*\)".*/\1/p' parity/kongest/Cargo.toml)
if [ "$(awk '$3 ~ /^rs\/kongest\// { print $1 }' rattle/ported.txt | sort -u)" != "$commit" ]; then
	echo "error: rattle/ported.txt and parity/kongest/Cargo.toml name different commits of moq" >&2
	exit 1
fi

sums=$(rattle/sums.sh)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cargo run -q -p parity >"$work/stand_ins"
cargo run -q --release --locked --manifest-path parity/kongest/Cargo.toml -- calls >"$work/kongest"

# Only the downloads need the network.
rattle/sandbox.sh bash -c 'cd /ours && bazel build --nobuild //kio //rand_pcg //kongest //parity'
cat "$work/stand_ins" "$work/kongest" | rattle/sandbox.sh --offline /ours/parity/run.sh >"$work/answers"

count=$(wc -l <"$work/stand_ins")
tail -n +$((count + 1)) "$work/answers" |
	cargo run -q --release --locked --manifest-path parity/kongest/Cargo.toml -- check
head -n "$count" "$work/answers" >parity/stand_ins.txt
cargo test -q -p parity

if [ "$sums" != "$(rattle/sums.sh)" ]; then
	echo "error: the files changed meanwhile" >&2
	exit 1
fi
echo "$sums" >rattle/proved.sha256
