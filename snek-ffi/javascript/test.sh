#!/usr/bin/env bash
# test.sh [replay | misuse | kept | tasks | consumer]
#
# Has `snek ffi` write the packages of `slab`, `moq_wire`, `kept` and `tasks` for Node, and LLVM make their addons of the functions that Rattle
# proved: `--check` refuses MIR of others than `snek ffi` writes now. Then
# Node, Bun and Deno:
# - make each call that Rattle's interpreter recorded, by the public API, and compare the answers (replay.mjs),
# - use all that wrongly (misuse.mjs), also on other threads, and load an addon of another ABI (handshake.mjs),
# - borrow values of `kept` that borrow, end them in each order, and lose them to the collector (kept.mjs),
# - await async functions of `tasks`, abort them at any time, and end threads in the middle of them (tasks.mjs),
# - and, in place of an engine, host.c does that to the addon of `tasks` with ThreadSanitizer and LeakSanitizer,
# - run consumer.ts, which `tsc --strict` compiles against each package, and against that of `snek js`, whose answer has to be the same.
#
# In Node, once, AddressSanitizer looks at all that the libraries do. With an argument, only that part of it runs.
set -euo pipefail

cd "$(dirname "$0")/../.."
mkdir -p .tmp
exec 9>.tmp/javascript-ffi.lock
flock 9
out=$PWD/.tmp/javascript-ffi
[ -n "${KEEP:-}" ] || trap 'rm -rf "$out"' EXIT
rm -rf "$out"
# The interpreter recorded calls of the first two.
crates=(slab moq_wire)
own=$PWD/snek-ffi/javascript
mkdir -p "$out"/{node,asan,web}/node_modules "$out/log"

# Runs each of its arguments, a function, at once, and shows what one that fails wrote.
together() {
	local jobs=() failed=0 it i
	for it in "$@"; do
		$it >"$out/log/${it// /-}" 2>&1 &
		jobs+=($!)
	done
	for i in "${!jobs[@]}"; do
		wait "${jobs[$i]}" || {
			failed=1
			it=${*:i+1:1}
			echo "$it failed:" >&2
			tail -40 "$out/log/${it// /-}" >&2
		}
	done
	return "$failed"
}

package() {
	local given=$1
	[ "$1" != tasks ] || given=$own/tasks
	rattle/snek.sh ffi "$given" --lang node --check --out "$out/made/$1"
	cp -r "$out/made/$1/node" "$out/node/node_modules/$1"
	cp -r "$out/made/$1/node" "$out/asan/node_modules/$1"
	local to=(node asan) it
	# The web has no values that borrow, and no async functions.
	[ "$1" = kept ] || [ "$1" = tasks ] || {
		rattle/snek.sh js "$1" --out "$out/web/node_modules/$1"
		to+=(web)
	}
	for it in "${to[@]}"; do
		echo '{ "type": "module", "exports": { ".": { "types": "./index.d.mts", "default": "./index.mjs" } } }' \
			>"$out/$it/node_modules/$1/package.json"
	done
}
native() {
	local made=$out/library/$1/$2 flags=()
	if [ "$2" = asan ]; then flags=(--sanitize --level 1); fi
	nix/with-llvm.sh rattle/snek.sh c "$1_node" --name "$1" --node "${flags[@]}" --out "$made"
	cp "$made/$1.node" "$out/$2/node_modules/$1/"
}
engines() {
	nix build --no-link --print-out-paths "$PWD#deno" >"$out/engines"
	snek-ffi/asan.sh >"$out/resources"
}
cases() {
	local it
	for it in "${crates[@]}"; do
		python3 -c 'import json, sys, tomllib
rs = tomllib.load(open(sys.argv[1], "rb"))["rs"]
print(json.dumps({sys.argv[2]: [it.rsplit("::", 1)[1] for it in rs["interpreted"]]}))' "rattle/$it/snek.toml" "$it"
	done | jq -s add >"$out/cases.json"
}
cases
together "package slab" "package moq_wire" "package kept" "package tasks"
together "native slab "{node,asan} "native moq_wire "{node,asan} "native kept "{node,asan} "native tasks "{node,asan} engines
{
	read -r deno
} <"$out/engines"
for it in node asan; do
	cp "$out/cases.json" "$out/$it/"
	# Deno looks for `node_modules` only beside one of these.
	echo '{ "type": "module" }' >"$out/$it/package.json"
done
for it in "${crates[@]}"; do
	for to in node asan; do ln -s "$PWD/rattle/$it/mir" "$out/$to/$it"; done
done

# Clang's, as the libraries are, whichever compiler the host has. It has to be there before a program allocates.
if [ "$(uname)" = Darwin ]; then
	runtime=$(<"$out/resources")/lib/darwin/libclang_rt.asan_osx_dynamic.dylib
	sanitized=(env "DYLD_INSERT_LIBRARIES=$runtime")
else
	runtime=$(<"$out/resources")/lib/linux/libclang_rt.asan-$(uname -m).so
	sanitized=(env "LD_PRELOAD=$runtime")
fi
test -f "$runtime"

# The same program for each, with only the package that it imports.
typed() {
	cp "$own/consumer.ts" "$out/$1/consumer.mts"
	(cd "$out/$1" && tsc --strict --target es2022 --lib es2022,esnext.disposable,dom --module nodenext --noUncheckedSideEffectImports \
		--exactOptionalPropertyTypes --noUncheckedIndexedAccess consumer.mts)
}
# One that only has to compile: `typed_only FOLDER NAME`.
typed_only() {
	cp "$own/$2.ts" "$out/$1/$2.mts"
	(cd "$out/$1" && tsc --noEmit --strict --target es2022 --lib es2022,esnext.disposable,dom --module nodenext --noUncheckedSideEffectImports \
		--exactOptionalPropertyTypes --noUncheckedIndexedAccess "$2.mts")
}
together "typed node" "typed web" "typed_only node kept" "typed_only node tasks"
cp "$out/node/consumer.mjs" "$out/asan/"

# What Node and its own libraries leak is not at issue.
run_node() { node --expose-gc "$own/engine.mjs" "$out/node" "$@"; }
run_asan() { "${sanitized[@]}" ASAN_OPTIONS=detect_leaks=0 node --expose-gc "$own/engine.mjs" "$out/asan" "$@"; }
run_bun() { bun "$own/engine.mjs" "$out/node" "$@"; }
run_deno() { "$deno/bin/deno" run -A --node-modules-dir=manual --v8-flags=--expose-gc "$own/engine.mjs" "$out/node" "$@"; }
run_web() {
	node --input-type=module -e "const { run } = await import('$out/web/consumer.mjs'); console.log('consumer: ' + await run());"
}
# `mir2llvm` has no ThreadSanitizer, so that sees what the host does, and what the addon calls of libc.
run_host() {
	if [ "$(uname)" = Darwin ]; then
		echo "skipped on a Mac: the host of ours"
		return
	fi
	local it resources flags
	resources=$(<"$out/resources")
	flags=(-std=c11 -D_GNU_SOURCE -Wall -Wextra -Werror -g -rdynamic -pthread "$own/host.c")
	cc -fsanitize=thread "${flags[@]}" -o "$out/host_thread"
	nix/with-llvm.sh clang -resource-dir "$resources" -shared-libasan "-Wl,-rpath,$resources/lib/linux" -fsanitize=address "${flags[@]}" \
		-o "$out/host_address"
	TSAN_OPTIONS=halt_on_error=1 timeout -k 5 120 "$out/host_thread" "$out/node/node_modules/tasks/tasks.node"
	it=("$out/host_address" "$out/asan/node_modules/tasks/tasks.node")
	ASAN_OPTIONS=detect_leaks=1 timeout -k 5 120 "${it[@]}"
	# Without the addon's cleanup hook, a thread uses what the environment freed.
	if ASAN_OPTIONS=detect_leaks=1 timeout -k 5 120 "${it[@]}" unfenced >"$out/log/unfenced" 2>&1; then return 1; fi
	grep -q "heap-use-after-free" "$out/log/unfenced" || { cat "$out/log/unfenced" && return 1; }
	echo "without its cleanup hook, a thread of the pool uses what is gone"
}
runs=()
for it in node asan bun deno; do runs+=("run_$it $*"); done
runs=("${runs[@]% }" run_web)
case ${1:-tasks} in tasks) runs+=(run_host) ;; esac
together "${runs[@]}"
for it in "${runs[@]}"; do
	echo "== ${it#run_}"
	cat "$out/log/${it// /-}"
done
# Whichever package it is, the program says the same.
answers=$(grep -h '^consumer' "$out"/log/run_* | sort -u)
[ -n "${1:-}" ] && [ "$1" != consumer ] || [ "$(wc -l <<<"$answers")" = 1 ]
