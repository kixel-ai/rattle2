#!/usr/bin/env bash
# tsan.sh [TEST]...
#
# Runs tasks.py with ThreadSanitizer on the oldest CPython of the stable ABI, on the newest and on the newest without a GIL, all at
# once. It sees each access and atomic of the extension, which is instrumented here from the bitcode that `snek c` makes the library
# of. The one without a GIL is a build of CPython that is instrumented too: what orders the uses of one instance there is in CPython's
# own locks and counts of references, and nothing else shows them. The others are as they come.
set -euo pipefail

if [ "$(uname)" = Darwin ]; then
	echo "skipped on a Mac: Python's tasks with ThreadSanitizer. \`test.sh\` runs them with AddressSanitizer there"
	exit 0
fi

cd "$(dirname "$0")/../.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/python-tsan.XXXXXX")
trap 'rm -rf "$out"' EXIT
pythons=$(nix build --no-link --print-out-paths "$PWD#pythons")
instrumented=$(nix build --no-link --print-out-paths "$PWD#python-tsan^out")
runtime=$(snek-ffi/asan.sh)/lib/linux/libclang_rt.tsan-$(uname -m).so
[ -f "$runtime" ] || { echo "Missing ThreadSanitizer runtime $runtime" >&2 && exit 1; }

# `snek c` runs this in the place of `llc`, in the folder with the bitcode of the whole library.
mkdir "$out/bin"
cat >"$out/bin/llc" <<-'EOF'
	#!/usr/bin/env bash
	set -euo pipefail
	[ ! -f only.bc ] || cp only.bc "$KEPT"
	PATH=${PATH#*:} exec llc "$@"
EOF
chmod +x "$out/bin/llc"
build() {
	local abi=$1 kept=$out/$1.bc
	mkdir "$out/$abi"
	snek-ffi/python/build.sh "$out/$abi" "$abi" waits
	# shellcheck disable=SC2016
	nix/with-llvm.sh env KEPT="$kept" OUT="$out" ABI="$abi" bash -euo pipefail -c '
		PATH=$OUT/bin:$PATH rattle/snek.sh c waits_py --python "$ABI" --level 1 --out "$OUT/$ABI/bitcode" >/dev/null
		[ -s "$KEPT" ] || { echo "snek c ran no llc over only.bc" >&2 && exit 1; }
		opt -passes="forceattrs,tsan-module,function(tsan)" -force-attribute=sanitize_thread "$KEPT" -o "$KEPT.tsan"
		llc -O1 -filetype=obj -relocation-model=pic "$KEPT.tsan" -o "$KEPT.o"
		llvm-nm --undefined-only "$KEPT.o" | grep -q __tsan_atomic || { echo "nothing is instrumented" >&2 && exit 1; }
	'
	cc -shared "$kept.o" -o "$out/$abi/waits/_native.$abi.so"
}
jobs=() failed=0
for abi in abi3 abi3t; do
	build "$abi" &
	jobs+=($!)
done
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1

jobs=()
for version in oldest newest free-threaded; do
	abi=abi3 python=$pythons/$version preload=("LD_PRELOAD=$runtime")
	# This one has a runtime of its own.
	[ "$version" != free-threaded ] || abi=abi3t python=$instrumented preload=()
	env "PYTHONPATH=$out/$abi" "${preload[@]}" SNEK_PYTHON_HARNESS="tsan.sh TSan" TSAN_OPTIONS=halt_on_error=1:die_after_fork=0:atexit_sleep_ms=0 \
		timeout -k 5 240 "$python/bin/python3" snek-ffi/python/tasks.py "$@" &
	jobs+=($!)
done
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
exit "$failed"
