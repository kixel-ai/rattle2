#!/usr/bin/env bash
# Runs in the sandbox, with the inputs on stdin. Runs the proven spike, prints the MIR that its verdict covers, and runs
# that in the interpreter. Each result goes to stdout after a line with its name.
set -euo pipefail

cases=$(mktemp)
cat >"$cases"
cd /proofs
./spike >&2

echo "== shown.mir"
./mirtext print spike.mir spike::impl-Rect::width spike::route spike::sum
echo "== program.mir"
./mirtext program spike.mir spike::sum spike::tally
for name in sum tally; do
	echo "== $name.txt"
	./mirtext run spike.mir "spike::$name" 1 <"$cases"
done
