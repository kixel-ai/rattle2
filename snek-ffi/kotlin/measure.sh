#!/usr/bin/env bash
# Use the same Kotlin harness for HotSpot and the API 36 emulator.
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/kotlin-measure.XXXXXX")
trap 'rm -rf "$out"' EXIT
target=()
case "${1:-hotspot}" in
hotspot) ;;
android) target=(--target android-x64) ;;
*)
	echo "Expected hotspot or android" >&2
	exit 1
	;;
esac
"${SNEK_BIN:-target/debug/snek}" ffi ffi --lang kotlin --out "$out" >/dev/null
nix develop .#llvm --command "${SNEK_BIN:-target/debug/snek}" c snek_moq_kt "${target[@]}" --level 3 --out "$out/lib"
kotlinc "$out/compileOnly/FastNative.kt" -d "$out/annotations.jar"
kotlinc -J-Xmx2g -cp "$out/annotations.jar" "$out"/kotlin/*.kt snek-ffi/kotlin/measure.kt -d "$out/tests.jar"
if [ "${#target[@]}" != 0 ]; then
	cp "$out/lib/android-x64/libsnek_moq_kt.so" "$out/"
	nix develop .#android --command snek-ffi/kotlin/android.sh "$out" MeasureKt
else
	java -Xcheck:jni -Djava.library.path="$out/lib" -cp "$out/tests.jar:$KOTLIN_STDLIB" MeasureKt
fi
