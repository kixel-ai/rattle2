#!/usr/bin/env bash
# print.sh FOLDER LIBRARIES SHOWN EXPORTS INTERPRETED CALLS
#
# Runs in the sandbox, with the inputs on stdin. The folders are in rattle/, and each list has spaces between: of the
# folders of our crates that are translated with this one, and then of functions. CALLS is one function or none. Runs the proven crate, and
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
calls=$6
work=$(mktemp -d)
cat >"$work/cases.txt"
cd /proofs
# What it prints is in calls.txt too.
"./$crate" >/dev/null

./mirtext list "$crate.mir" >"$work/list.txt"
# How safe Rust makes a type that has an invariant, and reads it.
mapfile -t conversions < <(grep -E "^$crate::(.*::)?impl-(TryFrom|From)-.*::(try_)?from\$" "$work/list.txt" || true)
others=()
for library in "${libraries[@]}"; do others+=("${library##*/}" "/ours/$library/src/lib.rt" "${library##*/}.rti"); done
./mirtext interface "$crate" "/ours/$folder/src/main.rt" "$crate.expansion" "$crate.rti" "${others[@]}" >"$work/interface.txt"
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
# The interpreter uses one core, and no case sees another. Some take far longer than others.
split -n l/32 "$work/cases.txt" "$work/part."
# shellcheck disable=SC2016 # The inner Bash expands it.
for name in "${interpreted[@]}"; do
	for part in "$work"/part.??; do printf '%s\0' "$name" "$part" "$work/${name##*::}.${part##*.}"; done
done | xargs -0 -r -n 3 -P "$(nproc)" bash -euc './mirtext run "$0.mir" "$1" 1 <"$2" >"$3"' "$crate"
for name in "${interpreted[@]}"; do
	echo "== ${name##*::}.txt"
	cat "$work/${name##*::}".??
done >&3
if [ -n "$calls" ]; then
	echo "== calls.txt" >&3
	./mirtext calls "$crate.mir" "$calls" >&3
fi
