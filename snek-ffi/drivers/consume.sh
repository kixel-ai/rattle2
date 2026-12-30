#!/usr/bin/env bash
# Go supplies its own sanitizer runtimes. Exercise its release package with
# both, then instrument the driver and std themselves for C and Python.
set -euo pipefail
here=$PWD/snek-ffi/drivers
work=$1
resources=$(snek-ffi/asan.sh)
python3 -c 'import json, sys
for line in sys.stdin:
    event = json.loads(line)
    if event["call"] in ("Queue::view", "Queue::take"):
        print(event["result"])' <rattle/courier/mir/calls.txt >"$work/answers"

go=$(nix develop .#go --command which go)
mkdir "$work/module"
tar -C "$work/module" -xf "$work"/pack/courier-*-go.tar.gz
for mode in -asan -race; do
	(cd "$work/module" && CC=gcc "$go" run "$mode" "$here/calls.go") >"$work/actual"
	diff -u "$work/answers" "$work/actual"
done

# Use a target-specific linker to load the runtime in the shared library.
# Host build scripts also use that linker and must run without it.
export NIGHTLY RUSTC
NIGHTLY=$(nix develop .#nightly --command which cargo)
RUSTC=$(nix develop .#nightly --command which rustc)
export RUSTC_WRAPPER=
cat >"$work/cargo" <<'CARGO'
#!/usr/bin/env bash
exec "$NIGHTLY" -Zbuild-std "$@"
CARGO
cat >"$work/test-clang" <<'LINKER'
#!/usr/bin/env bash
if [[ $1 != -shared ]]; then exec clang "$@"; fi
exec clang "$@" -fsanitize="$SANITIZER" -shared-libsan
LINKER
chmod +x "$work/cargo" "$work/test-clang"
export PATH="$work:$PATH" CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$work/test-clang"

for mode in asan tsan; do
	export SANITIZER=address
	if [ "$mode" = tsan ]; then SANITIZER=thread; fi
	export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-Zsanitizer=$SANITIZER"
	(
		cd "$work/repo"
		rattle/snek.sh ffi pack courier --lang c,python --target linux-x64 --out "$work/$mode" >/dev/null
		cd "$work/$mode"
		mkdir native python
		tar -C native -xf courier-*-c.tar.gz
		python3 -m zipfile -e courier-*-abi3-*.whl python
		lib=$resources/lib/linux/libclang_rt.$mode-x86_64.so
		clang -std=c11 -g -fsanitize="$SANITIZER" -I native/include "$here/calls.c" -L native/lib/linux-x64 -lcourier_c -Wl,-rpath,"$PWD/native/lib/linux-x64" -shared-libsan -o calls
		LD_PRELOAD=$lib ./calls >actual
		diff -u ../answers actual
		# CPython leaves allocations at shutdown.
		PYTHONPATH=$PWD/python LD_PRELOAD=$lib ASAN_OPTIONS=detect_leaks=0 python3 "$here/calls.py" >actual
		diff -u ../answers actual
	)
done
