#!/usr/bin/env bash
# Runs in the sandbox, with a tar of the built programs on stdin. Compares what each prints with Rattle's own answer.
set -uo pipefail

ulimit -c 0
work=$(mktemp -d)
tar -C "$work" -x
failed=0
for folder in "$work"/*/; do
	name=$(basename "$folder")
	expected=tests/first_programs/$name
	# Rattle's panic is an illegal instruction, and ours is an abort.
	code=0
	if grep -q 'status = PANICKED' "$expected/BUILD.bazel"; then code=134; fi
	line=$name:
	for build in debug release asan; do
		found=0
		# The braces hide what Bash says of an abort.
		{ "$folder/$build" >"$work/out" 2>"$work/err"; } 2>/dev/null || found=$?
		if cmp -s "$work/out" "$expected/expected.txt" && [ "$found" = "$code" ]; then
			line="$line $build"
		else
			line="$line NOT $build (exit $found)"
			tail -n 5 "$work/err"
			failed=1
		fi
	done
	echo "$line"
done
exit "$failed"
