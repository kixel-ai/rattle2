#!/usr/bin/env bash
# test.sh [CRATE | TEST]...
#
# Has `snek ffi` write CPython extensions of the crates below, makes each call in them that Rattle's interpreter recorded, by
# position and by name, and compares the answers. test.py then has the threads, borrows and drops that no recorded call has. All
# of it runs on the oldest CPython that the stable ABI allows, the newest, and the newest without a GIL. Rust's side runs with
# AddressSanitizer, which also finds what leaks. The stubs are checked against the classes and the calls.
#
# With arguments, it runs only those of them, and only on the newest CPython. planted.sh does, with BIND as build.sh has it.
set -euo pipefail

cd "$(dirname "$0")/../.."
mkdir -p .tmp
crates=(slab moq_wire moq_auth moq_mux_core moq_track)
by_hand=(waits rattle2_spike)
# Functions that no recorded call has, but test.py: an enum with an object in it is one itself, with functions for its variants.
elsewhere() {
	case $1 in
	moq_mux_core) echo Lead.new_{carries,lacks,short,unreadable} ;;
	moq_track) echo Event.{into,new}_{asked,evicted,fetch,fold} Event.which ;;
	esac
}

# Always the same folder, which one run uses at a time and starts empty. To Cargo, the same crate elsewhere is another one.
exec 9>.tmp/python-ffi.lock
flock 9
out=$PWD/.tmp/python-ffi
[ -n "${KEEP:-}" ] || trap 'rm -rf "$out"' EXIT
rm -rf "$out"
mkdir -p "$out"/{abi3,abi3t,replay}

pythons=$(nix build --no-link --print-out-paths "$PWD#pythons")
# AddressSanitizer's runtime has to be there before CPython allocates.
arguments=(--target "$(rustc --print host-tuple)")
export RUSTC_BOOTSTRAP=1 EXTENSION_FLAGS=-Zsanitizer=address
if [ "$(uname)" = Darwin ]; then
	run=(env "DYLD_INSERT_LIBRARIES=$(rustc --print target-libdir)/librustc-stable_rt.asan.dylib")
else
	run=(env "LD_PRELOAD=$(gcc -print-file-name=libasan.so)")
fi
run+=(ASAN_OPTIONS=detect_leaks=1)

python() {
	local version=$1 abi=abi3 malloc=(PYTHONMALLOC=malloc)
	[ "$version" != free-threaded ] || abi=abi3t malloc=()
	env "PYTHONPATH=$out/$abi:snek-ffi/python" "${malloc[@]}" "${run[@]}" "$pythons/$version/bin/python3" "${@:2}"
}
replay() {
	local others
	read -ra others <<<"$(elsewhere "$2")"
	python "$1" "$out/replay/replay_$2.py" "rattle/$2/mir" "$3" "${others[@]}"
}
snek-ffi/example.sh replay "$out/writer"
writer() {
	"$out/writer" --python "rattle/$1" >"$out/replay/replay_$1.py"
}

if [ $# != 0 ]; then
	snek-ffi/python/build.sh "$out/abi3" abi3 "${crates[@]}" "${by_hand[@]}" -- "${arguments[@]}"
	for it in "$@"; do
		if [[ " ${crates[*]} " = *" $it "* ]]; then
			writer "$it"
			replay newest "$it" positions
		else
			python newest snek-ffi/python/test.py "$it"
		fi
	done
	exit
fi

for it in "${crates[@]}"; do writer "$it"; done
jobs=()
for abi in abi3 abi3t; do
	snek-ffi/python/build.sh "$out/$abi" "$abi" "${crates[@]}" "${by_hand[@]}" -- "${arguments[@]}" &
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1

typed() {
	MYPYPATH=$out/abi3:snek-ffi/python "$pythons/typed/bin/mypy" --strict --allow-untyped-calls --allow-untyped-defs --cache-dir "$out/mypy" "$out"/replay/*.py
	# What mypy itself leaks is not at issue. This CPython starts another one, for which a Mac's runtime would remove itself.
	run+=(ASAN_OPTIONS=detect_leaks=0:strip_env=0)
	python typed -m mypy.stubtest "${crates[@]}" "${by_hand[@]}"
}
jobs=()
for version in oldest newest free-threaded; do
	python "$version" snek-ffi/python/test.py &
	jobs+=($!)
	for mode in positions names; do
		for it in "${crates[@]}"; do
			replay "$version" "$it" "$mode" &
			jobs+=($!)
		done
	done
done
typed &
jobs+=($!)
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
exit "$failed"
