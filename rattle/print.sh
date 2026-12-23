#!/usr/bin/env bash
# print.sh CRATE SHOWN EXPORTS INTERPRETED
#
# Runs in the sandbox, with the inputs on stdin; each list is of functions, with spaces between. Runs the proven crate, and
# prints the MIR that its verdict covers, what its public items ask of a caller, and what the interpreter answers. Each
# result goes to stdout after a line with its name.
set -euo pipefail

exec 3>&1 >&2
crate=$1
read -ra shown <<<"$2"
read -ra exports <<<"$3"
read -ra interpreted <<<"$4"
work=$(mktemp -d)
cat >"$work/cases.txt"
cd /proofs
"./$crate"

./mirtext list "$crate.mir" >"$work/list.txt"
# How safe Rust makes a type that has an invariant, and reads it.
mapfile -t conversions < <(grep -E "^$crate::(.*::)?impl-(TryFrom|From)-.*::(try_)?from\$" "$work/list.txt" || true)
./mirtext interface "$crate" "/ours/$crate/src/main.rt" "$crate.expansion" "$crate.rti" >"$work/interface.txt"
# The program's other crates, except for the standard library's.
for root in /ours/*/src/lib.rt; do
	name=${root#/ours/}
	name=${name%%/*}
	if grep -q "^$name::" "$work/list.txt"; then ./mirtext targets "$name" "$root" >>"$work/interface.txt"; fi
done
mapfile -t destructors < <(sed -n 's/^    drop "\(.*\)"$/\1/p' "$work/interface.txt")
{
	if [ ${#shown[@]} -gt 0 ]; then
		echo "== shown.mir"
		./mirtext print "$crate.mir" "${shown[@]}"
	fi
	echo "== program.mir"
	./mirtext program "$crate.mir" "${exports[@]}" "${conversions[@]}" "${destructors[@]}"
	echo "== interface.txt"
	cat "$work/interface.txt"
} >&3
# In parts, since the interpreter is slow and runs on one core.
split -n l/8 -a 1 "$work/cases.txt" "$work/part."
for name in "${interpreted[@]}"; do
	for part in "$work"/part.?; do printf '%s\0' "$name" "$part" "$work/${name##*::}.${part##*.}"; done
done | xargs -0 -r -n 3 -P "$(nproc)" bash -euc './mirtext run "$0.mir" "$1" 1 <"$2" >"$3"' "$crate"
for name in "${interpreted[@]}"; do
	echo "== ${name##*::}.txt"
	cat "$work/${name##*::}".?
done >&3
