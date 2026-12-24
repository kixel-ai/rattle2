#!/usr/bin/env bash
# build.sh OUT ABI CRATE... [-- CARGO_ARGUMENTS...]
#
# Has `snek ffi` write the Python package of each crate to OUT/CRATE, and builds the extension of each for ABI, `abi3` or `abi3t`.
# OUT is then a folder for PYTHONPATH. PROFILE is `dev` unless it is set.
set -euo pipefail

out=$(realpath "$1") abi=$2
shift 2
crates=()
while [ $# != 0 ] && [ "$1" != -- ]; do crates+=("$1") && shift; done
[ $# = 0 ] || shift
cd "$(dirname "$0")/../.."
profile=${PROFILE:-dev}

for it in "${crates[@]}"; do
	rattle/snek.sh ffi "$it" --lang python --out "$out/made/$it" >/dev/null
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
PYO3_NO_PYTHON=1 cargo build -q --manifest-path "$out/Cargo.toml" --target-dir "$PWD/.tmp/target-python-$abi" --profile "$profile" \
	--no-default-features --features "$abi" "$@" --message-format=json-render-diagnostics >"$out/built.json"
for it in "${crates[@]}"; do
	library=$(jq -ers --arg name "${it}_native" '[.[] | select(.reason == "compiler-artifact" and .target.name == $name)
		| .filenames[] | select(test("\\.(so|dylib)$"))] | last' "$out/built.json")
	cp "$library" "$out/$it/_native.$abi.so"
done
