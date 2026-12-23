#!/usr/bin/env bash
# print.sh [NAME...]
#
# Runs in the sandbox. Proves these of Rattle's first programs, or all, and prints the MIR of each one's `main` after a
# line with its name.
set -euo pipefail

exec 3>&1 >&2
work=$(mktemp -d)
names=("$@")
if [ $# = 0 ]; then
	for folder in tests/first_programs/*/; do names+=("$(basename "$folder")"); done
fi

cd /ours
labels=()
for name in "${names[@]}"; do labels+=("@rattle//tests/first_programs/$name"); done
bazel build //mirtext "${labels[@]}"
bin=$(bazel info bazel-bin 2>/dev/null)
root=$(bazel info execution_root 2>/dev/null)
# As in ../print.sh, with each command on a line.
bazel aquery "mnemonic(RattleVerdict, set(${labels[*]}))" 2>/dev/null |
	sed -n '/^  Command Line: (/,/)$/{s/^  Command Line: (exec//;s/)$/;/;p}' | tr '\\\n;' '  \n' >"$work/verdicts"
for name in "${names[@]}"; do
	verdict=$(grep -F "/$name.verdict " "$work/verdicts")
	(cd "$root" && eval "${verdict/"/$name.verdict"/"/$name.verdict --mir --output $work/$name.verdict"}")
	echo "== $name" >&3
	"$bin/mirtext/mirtext" program "$work/$name.verdict" "$name::main" >&3
done
