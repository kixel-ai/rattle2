#!/usr/bin/env bash
# print.sh CRATE SHOWN EXPORTS INTERPRETED
#
# Runs in the sandbox, with the inputs on stdin; each list is of functions, with spaces between. Proves the crate, and
# prints the MIR that the verdict covers, what the crate's public items ask of a caller, and what the interpreter answers.
# Each result goes to stdout after a line with its name.
set -euo pipefail

exec 3>&1 >&2
crate=$1
read -ra shown <<<"$2"
read -ra exports <<<"$3"
read -ra interpreted <<<"$4"
work=$(mktemp -d)
cat >"$work/cases.txt"

cd /ours
bazel build "//$crate" //mirtext
# The command that Bazel ran for one of the crate's steps, on one line.
step() {
	bazel aquery "mnemonic($1, //$crate)" 2>/dev/null | sed -n '/^  Command Line: (/,/)$/{s/^  Command Line: (exec//;s/)$//;p}' | tr '\\\n' ' '
}
# Bazel's verdict makes an executable, and the same command with `--mir` writes the MIR that it verified instead.
verdict=$(step RattleVerdict)
interface=$(step RattleInterface)
bin=$(bazel info bazel-bin 2>/dev/null)
cd "$(bazel info execution_root 2>/dev/null)"

"$bin/$crate/$crate"
eval "${verdict/"/$crate.verdict"/"/$crate.verdict --mir --output $work/program.verdict"}"
# The items that macros write, from the command that reads the crate's source.
expand=$(sed -E "s# +interface +# expand #; s#--codegen-output +[^ ]+##; s#--output +[^ ]+#--output $work/expansion.txt#" <<<"$interface")
eval "$expand"

mirtext=$bin/mirtext/mirtext
"$mirtext" list "$work/program.verdict" >"$work/list.txt"
# How safe Rust makes a type that has an invariant, and reads it.
mapfile -t conversions < <(grep -E "^$crate::(.*::)?impl-(TryFrom|From)-.*::(try_)?from\$" "$work/list.txt" || true)
{
	if [ ${#shown[@]} -gt 0 ]; then
		echo "== shown.mir"
		"$mirtext" print "$work/program.verdict" "${shown[@]}"
	fi
	echo "== program.mir"
	"$mirtext" program "$work/program.verdict" "${exports[@]}" "${conversions[@]}"
	echo "== interface.txt"
	"$mirtext" interface "$crate" "/ours/$crate/src/main.rt" "$work/expansion.txt"
} >&3
for name in "${interpreted[@]}"; do
	"$mirtext" run "$work/program.verdict" "$name" 1 <"$work/cases.txt" >"$work/${name##*::}.answers" &
done
for job in $(jobs -p); do wait "$job"; done
for name in "${interpreted[@]}"; do
	echo "== ${name##*::}.txt"
	cat "$work/${name##*::}.answers"
done >&3
