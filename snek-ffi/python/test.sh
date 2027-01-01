#!/usr/bin/env bash
# test.sh [CRATE | TEST | tasks | watchdog]...
#
# Has `snek ffi` write CPython extensions of the crates below, makes each call in them that Rattle's interpreter recorded, by
# position and by name, and compares the answers, on the newest CPython. test.py then has the threads, borrows and drops that no
# recorded call has, and counts the allocations of a value that goes from one call into another. That and the calls of `boundary`,
# which has the most shapes, by position, also run on the oldest CPython that the stable ABI allows, and on the newest without a
# GIL. So do the asynchronous calls and forks of tasks.py, which tsan.sh runs with ThreadSanitizer. `ffi` is a library of several crates. Rattle's side runs with AddressSanitizer, which also finds what leaks, but on the oldest
# CPython: that one leaks by itself, as `python3 -c pass` shows. The stubs are checked against the classes and the calls.
#
# With arguments, it runs only those of them, and only on the newest CPython.
set -euo pipefail

cd "$(dirname "$0")/../.."
mkdir -p .tmp
crates=(slab moq_wire boundary ffi)
# What only test.py calls.
others=(waits)
# Functions that no recorded call has, but test.py.
elsewhere() {
	[ "$1" != boundary ] || echo boundary::{Code::{try_from_array_u8_2,into_tuple_u8_u8},Shelf::get_journal,Vec_Shelf::get}
}
# What Python calls a library.
name() {
	if [ "$1" = ffi ]; then echo snek_moq; else echo "$1"; fi
}
# The folder that has it, whose `mir` has the answers of a crate.
folder() {
	if [ "$1" = ffi ]; then echo ffi; else echo "rattle/$1"; fi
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
export SANITIZE=1 LEVEL=1 SNEK_PYTHON_HARNESS="test.sh ASan"
resources=$(snek-ffi/asan.sh)
if [ "$(uname)" = Darwin ]; then
	run=(env "DYLD_INSERT_LIBRARIES=$resources/lib/darwin/libclang_rt.asan_osx_dynamic.dylib")
	link=("-Wl,-undefined,dynamic_lookup")
else
	run=(env "LD_PRELOAD=$resources/lib/linux/libclang_rt.asan-$(uname -m).so")
	link=()
fi
cc -shared -fPIC snek-ffi/python/allocations.c "${link[@]}" -o "$out/allocations.so"
run+=("ALLOCATIONS=$out/allocations.so")

# With MALLOC=pymalloc, Python's own small objects take no `malloc`, so that each of those is Rust's, as is so without a GIL. But no
# leak is found then, as AddressSanitizer doesn't see what those objects point to. What mypy itself leaks is not at issue.
# `strip_env=0` is for a Python that starts another one: a Mac's runtime would otherwise remove itself from what that one inherits.
python() {
	local run=("${run[@]}") version=$1 abi=abi3 leaks=1 malloc=("PYTHONMALLOC=${MALLOC:-malloc}")
	[ "$version" != free-threaded ] || abi=abi3t malloc=()
	[ -z "${MALLOC:-}" ] && [[ "$version" != @(oldest|typed) ]] || leaks=0
	run+=("ASAN_OPTIONS=detect_leaks=$leaks:strip_env=0")
	env "PYTHONPATH=$out/$abi:snek-ffi/python" "${malloc[@]}" "${run[@]}" "$pythons/$version/bin/python3" "${@:2}"
}
# Of a crate, with `python` for each argument by its place, or `python_names`.
replay() {
	local called
	read -ra called <<<"$(elsewhere "$2")"
	python "$1" "$out/replay/$3_$2.py" "$(folder "$2")/mir" "${called[@]}"
}
snek-ffi/example.sh replay "$out/writer"
writer() {
	"$out/writer" "${2/_/-}" "$(folder "$1")" >"$out/replay/$2_$1.py"
}

if [ $# != 0 ]; then
	snek-ffi/python/build.sh "$out/abi3" abi3 "${crates[@]}" "${others[@]}"
	for it in "$@"; do
		if [[ " ${crates[*]} " = *" $it "* ]]; then
			writer "$it" python
			replay newest "$it" python
		elif [ "$it" = tasks ]; then
			python newest snek-ffi/python/tasks.py
		elif [ "$it" = watchdog ]; then
			python newest snek-ffi/python/watchdog_test.py
		elif [ "$it" = stays ]; then
			MALLOC=pymalloc python newest snek-ffi/python/test.py stays
		else
			python newest snek-ffi/python/test.py "$it"
		fi
	done
	exit
fi

for it in "${crates[@]}"; do writer "$it" python && writer "$it" python_names; done
jobs=()
for abi in abi3 abi3t; do
	snek-ffi/python/build.sh "$out/$abi" "$abi" "${crates[@]}" "${others[@]}" &
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1

typed() {
	MYPYPATH=$out/abi3:snek-ffi/python "$pythons/typed/bin/mypy" --strict --cache-dir "$out/mypy" "$out"/replay/*.py
	local all=()
	for it in "${crates[@]}" "${others[@]}"; do all+=("$(name "$it")"); done
	python typed -m mypy.stubtest "${all[@]}"
}
jobs=()
for version in oldest newest free-threaded; do
	python "$version" snek-ffi/python/test.py &
	jobs+=($!)
	python "$version" snek-ffi/python/tasks.py &
	jobs+=($!)
	MALLOC=pymalloc python "$version" snek-ffi/python/test.py stays &
	jobs+=($!)
done
for version in oldest free-threaded; do
	replay "$version" boundary python &
	jobs+=($!)
done
for mode in python python_names; do
	for it in "${crates[@]}"; do
		replay newest "$it" "$mode" &
		jobs+=($!)
	done
done
typed &
jobs+=($!)
# What takes the native stacks of a test that hangs, on one that does.
if [ "$(uname)" = Linux ]; then
	python newest snek-ffi/python/watchdog_test.py &
	jobs+=($!)
fi
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
exit "$failed"
