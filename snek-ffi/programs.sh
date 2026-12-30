#!/usr/bin/env bash
# Sourced by the tests that call libraries from C, C++ and Go, in the root of the repository. `$out` is their folder. LLVM makes each
# library of proven MIR, and all of it runs with AddressSanitizer.
# shellcheck disable=SC2154 # Those are set by then.
set -euo pipefail

mkdir "$out/c" "$out/cpp"
# Nix's compilers would optimize, for checks that AddressSanitizer makes too. That takes C++ minutes, and inlines what nm should find.
export NIX_HARDENING_ENABLE=
export ASAN_OPTIONS=detect_leaks=1
flags=(-I snek-ffi/replay -D_GNU_SOURCE -Wall -Wextra -Werror "-fsanitize=address,undefined")
snek=rattle/snek.sh
if [ -z "${SNEK_BIN:-}" ]; then
	cargo build -q -p snek
	snek=${CARGO_TARGET_DIR:-target}/debug/snek
fi
writer=$out/writer
snek-ffi/example.sh replay "$writer"
# A trap needs no runtime.
if [ "$(uname)" = Darwin ]; then
	extension=dylib
	flags+=(-fsanitize-trap=undefined)
	# The libraries link the AddressSanitizer of LLVM's own clang, and a program can only have one.
	compile_c() { nix develop .#llvm --command clang -std=c11 "$@"; }
	compile_cpp() { nix develop .#llvm --command clang --driver-mode=g++ -std=c++23 "$@"; }
else
	extension=so
	flags+=(-fsanitize-undefined-trap-on-error)
	# A library links no AddressSanitizer here, so it has that of the program.
	compile_c() { cc -std=c11 "$@"; }
	compile_cpp() { c++ -std=c++23 "$@"; }
fi

# libraries GIVEN=GLUE...: makes a library of each crate GLUE in rattle/ and writes the headers of what `snek ffi` calls GIVEN, which
# fails if the MIR that Git has of GLUE is of something else than it writes now. All programs link them.
libraries=()
libraries() {
	local it job failed=0 jobs=()
	for it in "$@"; do
		library "$it" &
		jobs+=($!)
		libraries+=("$out/lib/lib${it#*=}.$extension")
		flags+=(-I "$out/headers/${it#*=}/include")
	done
	for job in "${jobs[@]}"; do wait "$job" || failed=1; done
	return "$failed"
}
library() {
	local given=${1%%=*} glue=${1#*=} to=$out/headers/${1#*=}
	"$snek" ffi "$given" --lang c,cpp --check --out "$to" >/dev/null
	llvm "$glue" lib --sanitize
	if [ "$(uname)" = Darwin ]; then llvm "$glue" plain; fi
}

# In a folder of its own first, as two of them can't share one.
llvm() {
	local to=$out/$2.$1
	mkdir -p "$to" "$out/$2"
	nix/with-llvm.sh "$snek" c "$1" --level 1 --out "$to" "${@:3}" >"$to/log" 2>&1 || {
		cat "$to/log" >&2
		return 1
	}
	mv "$to/lib$1.$extension" "$out/$2/"
}

# Compiles and links the program that a file has, by the file's name.
program() {
	local language=${1##*.} object
	object=$out/$language/${1%.*}.o
	"compile_$language" "${flags[@]}" "${@:3}" -c "$2" -o "$object"
	"compile_$language" "-fsanitize=address" "$object" "${libraries[@]}" "-Wl,-rpath,$out/lib" -lpthread -o "$out/$1.run"
}
# Each takes a second or two. A bug may have one wait for itself.
run() {
	local status=0
	timeout -k 5 120 "$out/$1.run" "${@:2}" || status=$?
	[ "$status" != 124 ] || echo "$1 ${*:2} hangs" >&2
	return "$status"
}
# Writes and runs the recorded calls: `replay NAME.LANGUAGE FOLDER MIR [COMPILER-FLAG...]`.
replay() {
	"$writer" "${1##*.}" "$2" >"$out/$1"
	# A value that hides its fields may have nothing that tells one from another, and what is written here is no example.
	local quiet=(-Wno-unused-variable)
	[ "${1##*.}" = c ] || quiet+=(-Wno-missing-field-initializers -Wno-pessimizing-move -Wno-redundant-move -Wno-tautological-compare)
	program "$1" "$out/$1" "${quiet[@]}" "${@:4}"
	run "$1" "$3"
}

# That each function of the libraries whose name matches was called.
all_called() {
	# Apple's lists only names, and each with one more `_`.
	nm -u "$out"/c/*.o | sed -nE 's/^ *(U )?_?([a-z][A-Za-z0-9_]*)$/\2/p' | sort -u >"$out/called"
	nm -g "${libraries[@]}" | sed -n 's/^[0-9a-f]* T _\{0,1\}//p' | grep -E "$1" | sort -u >"$out/exported"
	if [ ! -s "$out/exported" ] || ! comm -13 "$out/called" "$out/exported" >"$out/uncalled" || [ -s "$out/uncalled" ]; then
		echo "no test calls:" >&2
		cat "$out/uncalled" >&2
		exit 1
	fi
	echo "C agrees, in $(wc -l <"$out/exported") functions"
}
# The same of these C++ headers. Only GCC compiles inline functions that nothing calls.
all_called_cpp() {
	local it names=$1
	c++ -Werror -fkeep-inline-functions -E -x c++ /dev/null >/dev/null 2>&1 || return 0
	functions() {
		nm -C --defined-only "$@" | sed -nE 's/^[0-9a-f]* [TW] //p' | grep -v ' std::' | grep -E "$names" | sort -u
	}
	for it in "${@:2}"; do
		echo "#include \"$it\"" >"$out/$it.all.cpp"
		c++ -std=c++23 "${flags[@]}" -fno-sanitize=all -fkeep-inline-functions -c "$out/$it.all.cpp" -o "$out/$it.all.o"
	done
	functions "$out"/*.all.o >"$out/written"
	functions "$out"/cpp/*.o >"$out/called"
	if [ ! -s "$out/written" ] || ! comm -13 "$out/called" "$out/written" >"$out/uncalled" || [ -s "$out/uncalled" ]; then
		echo "no test calls, of C++:" >&2
		cat "$out/uncalled" >&2
		exit 1
	fi
	echo "C++ agrees, in $(wc -l <"$out/written") functions"
}
# Writes the Go packages and the recorded calls of these folders to the Go module in "$out/go", and runs all of its tests. They have
# to call each function.
#
# Go's own AddressSanitizer uses the C compiler's runtime, which the libraries share then. cgocheck2 looks for pointers to Go's
# memory where C could keep them. Nothing may wait for longer than a minute.
go_agrees() {
	local it beside=$out/lib sanitize=(-asan) linked=()
	if [ "$(uname)" = Darwin ]; then
		echo "Go has no AddressSanitizer on a Mac, so its tests see no leak and no use after free here"
		beside=$out/plain sanitize=()
	fi
	for it in "${libraries[@]}"; do linked+=("$beside/$(basename "$it")"); done
	for it in "$@"; do "$writer" go "$it" "$out/go"; done
	(
		cd "$out/go"
		export RATTLE=$OLDPWD/rattle GOEXPERIMENT=cgocheck2 GOTOOLCHAIN=local GOPROXY=off
		export CGO_LDFLAGS="${linked[*]} -Wl,-rpath,$beside"
		nix develop "$OLDPWD#go" --command bash -ec '
			go test "$@" -count=1 -timeout 60s -coverpkg=./go/... -coverprofile=covered .
			if [ -d tasks ]; then go test "$@" -count=1 -timeout 60s ./tasks; fi
			go tool cover -func=covered >functions
		' _ "${sanitize[@]}"
		# Every function that a caller sees, but for those that only make text. The runtime is the same in each package, so there
		# one that calls it is enough.
		if awk '$2 ~ /^[A-Z]/ && $2 !~ /^(Error|String)$/ { sub(/.*\/snek\.go/, "snek.go"); if ($3 == "0.0%") all[$1 " " $2]; else called[$1 " " $2] }
			END { for (it in all) if (!(it in called)) print it }' functions | grep .; then
			echo "no test calls these functions of Go" >&2
			exit 1
		fi
		echo "Go agrees, in $(awk '$2 ~ /^[A-Z]/' functions | wc -l) functions"
	)
}
