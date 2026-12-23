#!/usr/bin/env bash
# print.sh FOLDER LIBRARIES SHOWN EXPORTS INTERPRETED
#
# Runs in the sandbox, with the inputs on stdin. The folders are in rattle/, and each list has spaces between: of the
# folders of our crates that are translated with this one, and then of functions. Runs the proven crate, and
# prints the MIR that its verdict covers, what its public items ask of a caller, and what the interpreter answers. Each
# result goes to stdout after a line with its name.
set -euo pipefail

exec 3>&1 >&2
folder=$1
crate=${folder##*/}
read -ra libraries <<<"$2"
read -ra shown <<<"$3"
read -ra exports <<<"$4"
read -ra interpreted <<<"$5"
work=$(mktemp -d)
cat >"$work/cases.txt"
cd /proofs
"./$crate"

./mirtext list "$crate.mir" >"$work/list.txt"
# How safe Rust makes a type that has an invariant, and reads it.
mapfile -t conversions < <(grep -E "^$crate::(.*::)?impl-(TryFrom|From)-.*::(try_)?from\$" "$work/list.txt" || true)
./mirtext interface "$crate" "/ours/$folder/src/main.rt" "$crate.expansion" "$crate.rti" >"$work/interface.txt"
for library in "${libraries[@]}"; do
	./mirtext library "${library##*/}" "/ours/$library/src/lib.rt" >>"$work/interface.txt"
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
# The interpreter uses one core, and no case sees another.
split -n l/8 "$work/cases.txt" "$work/part."
jobs=()
for name in "${interpreted[@]}"; do
	for part in "$work"/part.??; do
		./mirtext run "$crate.mir" "$name" 1 <"$part" >"$work/${name##*::}.${part##*.}" &
		jobs+=("$!")
	done
done
# `jobs -p` can leave out one that has already failed.
for job in "${jobs[@]}"; do wait "$job"; done
for name in "${interpreted[@]}"; do
	echo "== ${name##*::}.txt"
	cat "$work/${name##*::}".??
done >&3
