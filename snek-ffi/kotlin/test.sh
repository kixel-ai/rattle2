#!/usr/bin/env bash
# The Kotlin shell supplies the JDK and coroutines. Only the ART recipe opens the Android shell.
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/kotlin.XXXXXX")
trap 'rm -rf "$out"' EXIT
target=()
extension=so
if [ "${1:-}" = android ]; then
	target=(--target android-x64)
	shift
elif [ "$(uname)" = Darwin ]; then
	extension=dylib
fi
names=("$@")
if [ "${#names[@]}" = 0 ]; then names=(slab moq_auth moq_wire moq_track gates snek_moq); fi

build() {
	local name=$1 given made=$out/$1
	mkdir "$made"
	case $name in
	gates) given=snek-ffi/kotlin/gates ;;
	snek_moq) given=ffi ;;
	*) given=rattle/$name ;;
	esac
	"$SNEK_BIN" ffi "${given#rattle/}" --lang kotlin --check --out "$made" >/dev/null
	nix/with-llvm.sh "$SNEK_BIN" c "${name}_kt" "${target[@]}" --out "$made/lib" --level 1
	if [ "${#target[@]}" != 0 ]; then
		cp "$made/lib/android-x64/lib${name}_kt.$extension" "$out/"
	else
		cp "$made/lib/lib${name}_kt.$extension" "$out/"
	fi
	if [ "$name" != gates ]; then
		# Give each replay its own package so ART can run all of them from one dex.
		{
			echo "package replay.$name"
			"$SNEK_FFI_REPLAY" kotlin "$given"
		} >"$made/Check.kt"
	fi
}

together() {
	local command=$1 name i failed=0 jobs=()
	shift
	for name in "$@"; do
		"$command" "$name" >"$out/${#jobs[@]}.log" 2>&1 &
		jobs+=($!)
	done
	for i in "${!jobs[@]}"; do
		name=${*:i+1:1}
		wait "${jobs[$i]}" || {
			echo "$command $name failed" >&2
			failed=1
		}
		cat "$out/$i.log"
	done
	return "$failed"
}

together build "${names[@]}"
sources=()
tests=()
for name in "${names[@]}"; do
	made=$out/$name
	sources+=("$made"/kotlin/*.kt)
	case $name in
	gates)
		sources+=(snek-ffi/kotlin/{race,tasks,views}.kt)
		tests+=(org.kixel.rattle.gates.{RaceKt,TasksKt,ViewsKt})
		;;
	*)
		if [ "$name" = moq_track ]; then
			sources+=(snek-ffi/kotlin/ReadersTest.kt)
			tests+=(org.kixel.rattle.moq_track.ReadersTestKt)
		fi
		sources+=("$made/Check.kt")
		tests+=("replay.$name.CheckKt")
		;;
	esac
done
kotlinc "$made"/compileOnly/FastNative.kt -d "$out/annotations.jar"
kotlinc -J-Xmx3g -nowarn -cp "$out/annotations.jar:$COROUTINES" "${sources[@]}" -d "$out/tests.jar"
if [ -d "$out/slab" ]; then
	javac --release 17 -cp "$out/tests.jar:$KOTLIN_STDLIB" -d "$out" snek-ffi/kotlin/Caller.java
	jar uf "$out/tests.jar" -C "$out" Caller.class
	tests+=(Caller)
fi

# How a program ends that must not start: `refused WHAT TEXT COMMAND...`.
refused() {
	local log=$out/$1.refused
	if "${@:3}" >"$log" 2>&1; then
		echo "$1 was accepted" >&2
		return 1
	fi
	grep -qF -- "$2" "$log" || { cat "$log" >&2 && return 1; }
}
caller=(-cp "$out/tests.jar:$KOTLIN_STDLIB:$COROUTINES" Caller)
# Each processor that no library is for, though one for this host is on the path.
arch() {
	local it
	for it in x86 i386 arm armv7l riscv64; do
		refused "arch-$it" "unsupported or 32-bit architecture: $it" java -Dos.arch="$it" -Djava.library.path="$out" "${caller[@]}"
	done
	echo "Kotlin refuses other processors"
}
# A library with the right names and another contract.
contract() {
	mkdir "$out/skew"
	echo '#include <stdint.h>
int64_t Java_org_kixel_rattle_slab_Native_contract(void *env, void *class) { (void)env, (void)class; return 1; }' >"$out/skew/slab.c"
	nix/with-llvm.sh clang -shared -fPIC "$out/skew/slab.c" -o "$out/skew/libslab_kt.$extension"
	refused contract "native ABI contract mismatch" java -Djava.library.path="$out/skew" "${caller[@]}"
	echo "Kotlin refuses another contract"
}
# Another module can't take the wakes of `ReaderPump`.
pump() {
	local it
	mkdir "$out/pump"
	for it in poll pop_woken hold close_reader; do
		echo "val $it = org.kixel.rattle.moq_track.Bindings::Engine_$it"
	done >"$out/pump/Outside.kt"
	refused pump "it is internal in" kotlinc -nowarn -cp "$out/tests.jar" "$out/pump/Outside.kt" -d "$out/pump/out.jar"
	[ "$(grep -c "it is internal in" "$out/pump.refused")" = 4 ] || { cat "$out/pump.refused" >&2 && return 1; }
	echo "Kotlin keeps the calls of ReaderPump to itself"
}
if [ "${#target[@]}" != 0 ]; then
	nix develop .#android --command snek-ffi/kotlin/android.sh "$out" "${tests[@]}"
else
	check() {
		java -Xcheck:jni -Djava.library.path="$out" -cp "$out/tests.jar:$KOTLIN_STDLIB:$COROUTINES" "$1"
	}
	skews=()
	[ ! -d "$out/slab" ] || skews+=(arch contract)
	[ ! -d "$out/moq_track" ] || skews+=(pump)
	together check "${tests[@]}"
	guard() { "$1"; }
	[ "${#skews[@]}" = 0 ] || together guard "${skews[@]}"
fi
