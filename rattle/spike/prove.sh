#!/usr/bin/env bash
# Runs in the sandbox. Proves the spike, prints the MIR that the verdict covers, and runs it in the interpreter.
set -euo pipefail

cd /ours
out=$HOME/spike
bazel build //spike //mirtext
# Bazel's verdict makes an executable, and the same command with `--mir` writes the MIR that it verified instead.
verdict=$(bazel aquery 'mnemonic(RattleVerdict, //spike)' 2>/dev/null | sed -n '/^  Command Line: (/,/)$/{s/^  Command Line: (exec//;s/)$//;p}')
bin=$(bazel info bazel-bin 2>/dev/null)
cd "$(bazel info execution_root 2>/dev/null)"

"$bin/spike/spike"
rm -rf "$out"/program.verdict*
eval "${verdict/spike\/spike.verdict/spike\/spike.verdict --mir --output $out\/program.verdict}"

mirtext=$bin/mirtext/mirtext
"$mirtext" print "$out/program.verdict" spike::impl-Rect::width spike::route spike::sum >"$out/shown.mir"
"$mirtext" program "$out/program.verdict" spike::sum spike::tally >"$out/program.mir"
for name in sum tally; do
	"$mirtext" run "$out/program.verdict" "spike::$name" 1 <"$out/cases.txt" >"$out/$name.txt"
done
