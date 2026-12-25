#!/usr/bin/env bash
# build.sh OUT ABI CRATE... [-- CARGO_ARGUMENTS...]
#
# Has `snek ffi` write the Python package of each crate to OUT/CRATE, and builds the extension of each for ABI, `abi3` or `abi3t`.
# OUT is then a folder for PYTHONPATH. `waits` is written by hand, with its api.json, and `boundary` leaves out what Python refuses.
# BIND is a program to run in place of `snek ffi`, as planted.sh has one with mistakes. PROFILE is `dev` unless it is set, and
# EXTENSION_FLAGS are flags for rustc.
set -euo pipefail

out=$(realpath "$1") abi=$2
shift 2
crates=()
while [ $# != 0 ] && [ "$1" != -- ]; do crates+=("$1") && shift; done
[ $# = 0 ] || shift
cd "$(dirname "$0")/../.."
profile=${PROFILE:-dev}

for it in "${crates[@]}"; do
	# What `snek ffi` refuses: a crate that isn't Rattle's, or one with exports that no language gets.
	if [ -n "${BIND:-}" ] || [ ! -d "rattle/$it" ] || [ "$it" = boundary ]; then
		bind=${BIND:-$out/bind}
		[ -x "$bind" ] || snek-ffi/example.sh bind "$bind"
		"$bind" "$(ls -d "rattle/$it" "snek-ffi/$it" 2>/dev/null)" python "$out/made/$it"
	else
		rattle/snek.sh ffi "$it" --lang python --out "$out/made/$it" >/dev/null
	fi
	ln -sfn "made/$it/python/$it" "$out/$it"
done
# One workspace, so that they build at once.
{
	echo "[workspace]"
	echo "resolver = \"3\""
	printf 'members = ["made/*/python"]\n'
	printf '[profile.release]\nlto = "fat"\ncodegen-units = 1\n'
} >"$out/Cargo.toml"
cp Cargo.lock "$out/"
# Its own build needs no interpreter, as the stable ABI says all that it has to know.
PYO3_NO_PYTHON=1 RUSTFLAGS=${EXTENSION_FLAGS:-} cargo build -q --manifest-path "$out/Cargo.toml" --target-dir "$PWD/.tmp/target-python-$abi" --profile "$profile" \
	--no-default-features --features "$abi" "$@" --message-format=json-render-diagnostics >"$out/built.json"
for it in "${crates[@]}"; do
	library=$(jq -ers --arg name "${it}_native" '[.[] | select(.reason == "compiler-artifact" and .target.name == $name)
		| .filenames[] | select(test("\\.(so|dylib)$"))] | last' "$out/built.json")
	cp "$library" "$out/$it/_native.$abi.so"
done
