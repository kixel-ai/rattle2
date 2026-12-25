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
		# Where the package is read, since another package would have another hash.
		sed -i '/^    pub fn read(json: &\[u8\])/a let json = \&String::from_utf8_lossy(json).replace("{\\"name\\":\\"sent\\"", "{\\"name\\":\\"SENT\\"").replace("{\\"name\\":\\"received\\"", "{\\"name\\":\\"sent\\"").replace("{\\"name\\":\\"SENT\\"", "{\\"name\\":\\"received\\"").into_bytes()[..];' \
			rattle-ir/src/pkg.rs
		;;
	# The numbers of two variants of one enum, as the Python and the .wasm both get them.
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
		find rattle-ir/src/pkg.rs ffi -type f -exec sha256sum {} + >"$work/$name.before"
		plant "$name"
		if sha256sum --status -c "$work/$name.before"; then
			echo "$name: nothing to break"
			exit 1
		fi
		if CARGO_TARGET_DIR=$copy/target ffi/test.sh >"$work/$name.log" 2>&1; then
			echo "$name: no test saw it"
			exit 1
		fi
		for language in "TypeScript in Node fails" "TypeScript in Chromium fails" Python:; do
			if ! grep -q "^$language.* isn't the answer to " "$work/$name.log"; then
				echo "$name: not seen by $language"
				tail -n 40 "$work/$name.log"
				exit 1
			fi
		done
		echo "$name: seen by TypeScript in Node and Chromium and by Python"
	) &
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
exit "$failed"
