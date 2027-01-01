#!/usr/bin/env bash
# Run with the llvm dev shell from the repository root on a supported host after generate.sh.
set -euo pipefail
case "$(uname -s):$(uname -m)" in
Linux:x86_64) target=linux-x64 feature=+sha known=sha_ni ;;
Linux:aarch64) target=linux-arm64 feature=+sha2 known=sha2 ;;
Darwin:arm64) target=mac-arm64 feature=+sha2 known= ;;
*)
	echo "unsupported hosted test host" >&2
	exit 1
	;;
esac
fixture=mir2llvm/tests/hosted
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# The pinned native binary drains the worker list. Our atexit hook also drains the main thread's list.
cat "$fixture/expected.txt" >"$work/expected"
echo 'drop 1' >>"$work/expected"
cargo build -q -p mir2llvm --example hosted
for mode in release features asan; do
	options=()
	if [[ $mode == asan ]]; then
		options+=(--asan)
	elif [[ $mode == features ]]; then
		# The same answers with the processor's instructions for SHA-256, which Rattle's interpreter gave.
		options+=(--features "$feature")
	fi
	# LLVM optimizes a single unit with the runtime, but not with AddressSanitizer.
	for units in 1 4; do
		"${CARGO_TARGET_DIR:-target}/debug/examples/hosted" "${options[@]}" --program .tmp/hosted.json hosted::main "$units" "$work/hosted"
		mkdir "$work/$mode-$units"
		# What Linux says of the processor, and not the program. Each Mac has it.
		if [[ $mode == features && -n $known ]] && ! grep -qw "$known" /proc/cpuinfo; then
			status=0
			"$work/hosted" 2>"$work/output" || status=$?
			[[ $status == 1 && $(<"$work/output") == *"this host lacks: ${feature#+}" ]]
			echo "$target $mode refused with $units units, as this processor has no $known"
			continue
		fi
		(cd "$work/$mode-$units" && HOSTED=a=b ../hosted 'two words') >"$work/output"
		diff -u "$work/expected" "$work/output"
		echo "$target $mode passed with $units units"
	done
done
