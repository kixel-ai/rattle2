#!/usr/bin/env bash
# check.sh [--write]
#
# Checks that the crates here are those of the pinned Rattle's `examples/zlib` with the changes of `changes.patch`, and that
# each file of `rattle/flate/flate_blocks` that doesn't say we modified it is one of its `blocks`. With --write, it writes
# that patch from what is here.
set -euo pipefail

cd "$(dirname "$0")/../.."
pins=$(rattle/snek.sh pins)
eval "$pins"
theirs=$RATTLE_CACHE/src/rattle/examples/zlib
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir "$work"/{a,b}
for crate in bytes common format inflate lemmas; do
	# Some of its files are links to those that stay under other licenses.
	cp -rL --no-preserve=mode "$theirs/$crate" "$work/a"
	cp -r "rattle/zlib/$crate" "$work/b"
done
rm "$work"/a/*/BUILD.bazel "$work"/b/*/snek.toml
if [ "${1:-}" = --write ]; then
	(cd "$work" && diff -ruN a b >all.patch) || [ $? = 1 ]
	# Without the times of the files.
	sed -E 's/^(---|\+\+\+) ([^\t]+)\t.*/\1 \2/; /^diff /d' "$work/all.patch" >rattle/zlib/changes.patch
	exit
fi
# A deleted file is an empty one in a patch without times.
patch --quiet --remove-empty-files --directory "$work/a" --strip 1 <rattle/zlib/changes.patch
diff -r "$work/a" "$work/b" || {
	echo "rattle/zlib has changes that its changes.patch hasn't: rattle/zlib/check.sh --write" >&2
	exit 1
}

copied=$(grep -rlE '(Copyright|Modified by).* Anthropic' rattle/flate/flate_blocks)
for file in $copied; do
	grep -q 'Modified by Kixel' "$file" || cmp "$file" "$theirs/blocks/${file#rattle/flate/flate_blocks/}" || {
		echo "$file has to say that we modified it" >&2
		exit 1
	}
done
