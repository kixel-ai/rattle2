#!/bin/sh
# smoke.sh BIN: runs each tool of a bundle here, and has them make code together. It needs nothing but `sh`, as it also runs in the
# smallest images of the distributions that we support.
set -eu
bin=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for tool in clang opt llc llvm-link llvm-ar llvm-nm llvm-readobj llvm-lto2 llvm-objcopy llvm-strip dsymutil ld.lld ld64.lld lld-link wasm-ld; do
	case $("$bin/$tool" --version) in
	*"$LLVM"*) ;;
	*) echo "error: $tool isn't LLVM $LLVM" >&2 && exit 1 ;;
	esac
done
# It is the only one that says no version, and it fails without a library to write.
case $("$bin/llvm-dlltool" --help || true) in
*llvm-dlltool*) ;;
*) echo "error: llvm-dlltool doesn't run" >&2 && exit 1 ;;
esac
case $("$bin/wasm-opt" --version) in
"wasm-opt version $BINARYEN"*) ;;
*) echo "error: wasm-opt isn't Binaryen $BINARYEN" >&2 && exit 1 ;;
esac

cd "$work"
# The header is clang's own.
printf '#include <stdint.h>\nint32_t twice(int32_t it) { return it * 2; }\n' >a.c
for target in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu arm64-apple-macosx12.3.0 x86_64-pc-windows-msvc wasm32-unknown-unknown; do
	"$bin/clang" -target "$target" -ffreestanding -nostdlibinc -O1 -emit-llvm -c a.c -o a.bc
	"$bin/llvm-link" a.bc -o b.bc
	"$bin/opt" '-passes=default<O3>' b.bc -o c.bc
	"$bin/llc" -filetype=obj -relocation-model=pic c.bc -o "$target.o"
	"$bin/llvm-nm" "$target.o" | grep -q twice
done
"$bin/ld.lld" -shared x86_64-unknown-linux-gnu.o -o a.so
"$bin/ld64.lld" -arch arm64 -platform_version macos 12.3 12.3 -dylib arm64-apple-macosx12.3.0.o -o a.dylib
# Git for Windows takes a word that starts with `/` for a path.
"$bin/lld-link" -nologo -nodefaultlib -dll -noentry -export:twice x86_64-pc-windows-msvc.o -out:a.dll
"$bin/wasm-ld" --no-entry --export=twice wasm32-unknown-unknown.o -o a.wasm
"$bin/wasm-opt" -O3 a.wasm -o b.wasm
"$bin/llvm-readobj" --coff-exports a.dll | grep -q twice
"$bin/llvm-ar" rcsD a.a x86_64-unknown-linux-gnu.o
"$bin/llvm-objcopy" --only-keep-debug a.so a.debug
"$bin/llvm-strip" --strip-debug a.so
printf 'LIBRARY "a.dll"\nEXPORTS\ntwice\n' >a.def
"$bin/llvm-dlltool" -m i386:x86-64 -d a.def -l a.lib
echo "all 17 tools work here"
