#!/usr/bin/env bash
# build.sh OUT [typescript | python]...
#
# Has rust2 write the Python and TypeScript bindings to the new folder OUT, and builds each. OUT/ffi/python is the module,
# and OUT/web the TypeScript with its .wasm. All of OUT is new, but Cargo keeps what it compiled in
# .tmp/target-ffi, which one run uses at a time. With languages, it only builds those. Only the
# measurements still call its Python: what test.py calls is of `snek ffi`.
set -euo pipefail

cd "$(dirname "$0")/.."
out=$1
languages=("${@:2}")
[ $# != 1 ] || languages=(typescript python)
targets=.tmp/target-ffi
mkdir -p "$targets"
exec 8>"$targets.lock"
flock 8
host=$(rustc -vV | sed -n 's/^host: //p')
rust2-ffi --out "$out/ffi" --manifest-path ffi/Cargo.toml --target wasm32-wasip1 --target "$host"
# rust2-ffi starts from our lockfile, and Cargo adds the newest version of what that lacks. `quest test` keeps a pass for these files,
# so nothing else may choose what is built.
python3 -I - Cargo.lock "$out/ffi/Cargo.lock" <<'EOF'
import sys, tomllib

ours, theirs = ({(it["name"], it["version"], it.get("checksum")) for it in tomllib.load(open(path, "rb"))["package"]} for path in sys.argv[1:])
loose = sorted(name for name, _, _ in theirs - ours if name != "rattle2-moq-ffi")
if loose:
    sys.exit(f"Cargo.lock has no version for the bindings of {', '.join(loose)}, so add these to ffi/Cargo.toml")
EOF
mkdir -p "$out/node_modules/@rust2"
rust2-ffi --std "$out/std"
mv "$out/std/web" "$out/node_modules/@rust2/std"

# build NAME INTO CARGO_ARGUMENTS...: each has its own features, and so shares nothing with the others.
build() {
	local library
	library=$(ffi/library.sh --locked --release --manifest-path "$out/ffi/Cargo.toml" --target-dir "$targets/$1" "${@:3}")
	cp "$library" "$2"
}
mv "$out/ffi/web" "$out/web"
jobs=()
for it in "${languages[@]}"; do
	case $it in
	# Each browser with WebCodecs has these registers. Without them, the search for start codes is slower than a loop over bytes.
	typescript) RUSTFLAGS=-Ctarget-feature=+simd128 build wasm "$out/web/" --features web --target wasm32-wasip1 & ;;
	python) build python "$out/ffi/python/" --features python & ;;
	*) echo "there is no \`$it\`" >&2 && exit 2 ;;
	esac
	jobs+=($!)
done
for job in "${jobs[@]}"; do wait "$job"; done
