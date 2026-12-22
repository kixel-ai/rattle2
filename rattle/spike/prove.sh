#!/usr/bin/env bash
# Runs in the sandbox, with the inputs on stdin. Proves the spike, prints the MIR that the verdict covers, and runs it
# in the interpreter. Each result goes to stdout after a line with its name.
set -euo pipefail

exec 3>&1 >&2
work=$(mktemp -d)
cat >"$work/cases.txt"

cd /ours
bazel build //spike //mirtext
# Bazel's verdict makes an executable, and the same command with `--mir` writes the MIR that it verified instead.
verdict=$(bazel aquery 'mnemonic(RattleVerdict, //spike)' 2>/dev/null | sed -n '/^  Command Line: (/,/)$/{s/^  Command Line: (exec//;s/)$//;p}')
bin=$(bazel info bazel-bin 2>/dev/null)
cd "$(bazel info execution_root 2>/dev/null)"

"$bin/spike/spike"
eval "${verdict/spike\/spike.verdict/spike\/spike.verdict --mir --output $work\/program.verdict}"

mirtext=$bin/mirtext/mirtext
{
	echo "== shown.mir"
	"$mirtext" print "$work/program.verdict" spike::impl-Rect::width spike::route spike::sum
	echo "== program.mir"
	"$mirtext" program "$work/program.verdict" spike::sum spike::tally
	for name in sum tally; do
		echo "== $name.txt"
		"$mirtext" run "$work/program.verdict" "spike::$name" 1 <"$work/cases.txt"
	done
} >&3
