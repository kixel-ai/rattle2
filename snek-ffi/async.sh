#!/usr/bin/env bash
# Race tasks against their cancellation and the end of the runtime under ThreadSanitizer, from C and C++, and
# from Go under its own race detector, which is the same. `test.sh` runs the same
# programs with AddressSanitizer. `mir2llvm` doesn't instrument for this one, so it sees the C, C++ and Go around the library and what
# the library calls of libc, but not the library's own accesses.
set -euo pipefail

if [ "$(uname)" = Darwin ]; then
	echo "skipped on a Mac: tasks with ThreadSanitizer. \`test.sh\` runs them with AddressSanitizer there"
	exit 0
fi

cd "$(dirname "$0")/.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/snek-ffi-async.XXXXXX")
trap 'rm -rf "$out"' EXIT

snek=${SNEK_BIN:-}
if [ -z "$snek" ]; then
	cargo build -q -p snek
	snek=${CARGO_TARGET_DIR:-target}/debug/snek
fi

"$snek" ffi lent --lang c,cpp --out "$out/headers" >/dev/null
jobs=()
for it in lent kept; do
	nix/with-llvm.sh "$snek" c "${it}_c" --level 1 --out "$out/$it" >/dev/null &
	jobs+=($!)
done
snek-ffi/example.sh bind "$out/bind" &
jobs+=($!)
for job in "${jobs[@]}"; do wait "$job"; done
mkdir "$out/lib"
cp "$out"/{lent,kept}/*.so "$out/lib"

flags=(-Wall -Wextra -Werror -fsanitize=thread -I "$out/headers/include" -I snek-ffi/replay)
library=("$out/lib/liblent_c.so" "-Wl,-rpath,$out/lib" -pthread)
cc -std=c11 -D_GNU_SOURCE "${flags[@]}" snek-ffi/replay/async.c "${library[@]}" -o "$out/c"
c++ -std=c++23 "${flags[@]}" snek-ffi/replay/async.cpp "${library[@]}" -o "$out/cpp"
for it in c cpp; do TSAN_OPTIONS=halt_on_error=1 timeout -k 5 120 "$out/$it"; done

mkdir "$out/go"
cp -r snek-ffi/go/go.mod snek-ffi/go/tasks "$out/go"
for it in lent kept; do "$out/bind" "rattle/$it" go "$out/go/by_hand"; done
root=$PWD
cd "$out/go"
export GOTOOLCHAIN=local GOPROXY=off CGO_LDFLAGS="$out/lib/liblent_c.so $out/lib/libkept_c.so -Wl,-rpath,$out/lib"
nix develop "$root#go" --command go test -race -count=1 -timeout 60s ./tasks
