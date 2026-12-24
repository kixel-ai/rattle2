#!/usr/bin/env bash
# Breaks what rust2 gives the other languages in one place at a time, and checks that `test.sh` sees it in each of them.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# In a copy of the repository.
plant() {
	case $1 in
	# Rust's callers don't see this one: they give arguments by their place.
	parameter-name)
		sed -i 's/^    parameter sent /    parameter SENT /; s/^    parameter received /    parameter sent /; s/^    parameter SENT /    parameter received /' \
			rattle/moq_auth/mir/interface.txt
		# As if one proof wrote it, or the build would refuse it.
		hash=$(sha256sum rattle/moq_auth/mir/interface.txt | head -c 64)
		sed -i "s/^.*  interface.txt\$/$hash  interface.txt/" rattle/moq_auth/mir/program.sha256
		;;
	# The numbers of two variants of one enum, as the C, the Python and the .wasm all get them.
	discriminant)
		# shellcheck disable=SC2016 # `build.sh` expands it.
		sed -i '/^rust2-ffi --out/a sed -i "s/Code::RootMismatch {} => 3,/Code::RootMismatch {} => 4,/; s/Code::NoAccess {} => 4,/Code::NoAccess {} => 3,/" "$out/ffi/src/lib.rs"' \
			ffi/build.sh
		;;
	esac
}

for name in parameter-name discriminant; do
	(
		copy=$work/$name
		mkdir "$copy"
		git ls-files -z -co --exclude-standard | xargs -0 cp -P --parents -t "$copy"
		cd "$copy"
		find rattle/moq_auth/mir ffi -type f -exec sha256sum {} + >"$work/$name.before"
		plant "$name"
		if sha256sum --status -c "$work/$name.before"; then
			echo "$name: nothing to break"
			exit 1
		fi
		if CARGO_TARGET_DIR=$copy/target ffi/test.sh >"$work/$name.log" 2>&1; then
			echo "$name: no test saw it"
			exit 1
		fi
		for language in "TypeScript in Node fails" "TypeScript in Chromium fails" Python: C:; do
			if ! grep -q "^$language.* isn't the answer to " "$work/$name.log"; then
				echo "$name: not seen by $language"
				tail -n 40 "$work/$name.log"
				exit 1
			fi
		done
		echo "$name: seen by TypeScript in Node and Chromium, Python and C"
	) &
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
exit "$failed"
