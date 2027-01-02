#!/usr/bin/env bash
# reproduce.sh CRATE [ARGUMENT]...
#
# Packs CRATE by `snek ffi pack` in two new checkouts at once, whose paths differ in length, and compares each byte of all artifacts.
# They have the files of this checkout as they are now, in one commit. Without SNEK_BIN, each also builds its own `snek`. With KEEP, the
# artifacts go to that new folder.
#
# This host has to have the MIR of CRATE and its glue already, as after `just ffi-release` or a setup step of `quest test`. `snek` writes
# the sources of the glue again in each checkout.
set -euo pipefail

cd "$(dirname "$0")/../.."
# The main development shell supplies LLVM and Binaryen. Add the JDK and Kotlin once for both checkouts.
if [ -z "${KOTLIN_STDLIB:-}" ]; then
	exec nix develop .#kotlin --command ffi/release/reproduce.sh "$@"
fi
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/reproduce.XXXXXX")
trap 'rm -rf "$out"' EXIT

if [ -z "$(git status --porcelain)" ]; then
	commit=$(git rev-parse HEAD)
else
	# With an index of its own, so that this one stays as it is. The same files are the same commit, on each host.
	cp "$(git rev-parse --git-path index)" "$out/index"
	tree=$(export GIT_INDEX_FILE=$out/index && git add -A && git write-tree)
	commit=$(GIT_AUTHOR_DATE="@0 +0000" GIT_COMMITTER_DATE="@0 +0000" git -c user.name=test -c user.email=test@example.com \
		commit-tree "$tree" -m "what this checkout has")
fi
packed() {
	# `snek ffi pack` compares with the release of the last tag. A pass that Quest shares may only depend on the files, so there it has none.
	git clone -q --shared --no-checkout ${QUEST_TIER:+--no-tags} . "$1"
	git -C "$1" checkout -q --detach "$commit"
	cd "$1"
	unset CARGO_TARGET_DIR
	rattle/snek.sh ffi pack "${@:3}" --out "$2"
}
folders=("$out/one" "$out/another/of-a-longer-path")
jobs=() failed=0
for i in 0 1; do
	packed "${folders[$i]}" "$out/packed$i" "$@" >"$out/log$i" 2>&1 &
	jobs+=($!)
done
for i in 0 1; do
	wait "${jobs[$i]}" || {
		failed=1
		tail -40 "$out/log$i" >&2
	}
done
[ "$failed" = 0 ] || exit 1

for i in 0 1; do (cd "$out/packed$i" && find . -maxdepth 1 -type f -exec sha256sum {} + | sort -k 2) >"$out/hashes$i"; done
[ "$(wc -l <"$out/hashes0")" -gt 1 ]
diff "$out/hashes0" "$out/hashes1" || {
	echo "two checkouts of one commit gave other bytes" >&2
	exit 1
}
cat "$out/hashes0"
echo "two checkouts gave the same bytes of $1"
[ -z "${KEEP:-}" ] || mv "$out/packed0" "$KEEP"
