#!/usr/bin/env bash
# run.sh OUT: in the Swift shell, or with Apple's compiler on macOS.
set -euo pipefail
out=$1
flags=(-parse-as-library -swift-version 6 -warnings-as-errors -enable-experimental-feature Lifetimes)
if [ "$(uname)" = Darwin ]; then
	# Array.span in the client needs macOS 26. The bindings only need buffer.span.
	target="$(uname -m)-apple-macosx26.0"
	# Apple Swift has its own sanitizer runtime and no LeakSanitizer.
	unset ASAN_OPTIONS
	# Nix's apple-sdk sets these to an SDK without Swift. Use Apple's compiler
	# with its own SDK selection, while leaving the shell environment unchanged.
	swiftc() { env -u DEVELOPER_DIR -u SDKROOT /usr/bin/swiftc "$@"; }
	libraries=$out/plain
	extension=dylib
else
	libraries=$out/lib
	extension=so
fi

link=(-Xlinker -rpath -Xlinker "$libraries")
if [ "$extension" = so ]; then link+=(-Xlinker -z -Xlinker separate-code); fi

for name in slab moq_wire kept; do
	dir=$out/$name-swift
	source=$dir/swift/$name.swift
	if [ "$(uname)" = Darwin ]; then
		swiftc "${flags[@]}" -target "$(uname -m)-apple-macosx12.3" -I "$dir/swift" -typecheck "$source"
		if ios_sdk=$(env -u DEVELOPER_DIR -u SDKROOT /usr/bin/xcrun --sdk iphoneos --show-sdk-path 2>/dev/null); then
			swiftc "${flags[@]}" -target arm64-apple-ios16.0 -sdk "$ios_sdk" -I "$dir/swift" -typecheck "$source"
		elif [ "$(env -u DEVELOPER_DIR -u SDKROOT /usr/bin/xcode-select -p 2>/dev/null || true)" = "/Library/Developer/CommandLineTools" ]; then
			echo "skipping iOS 16 typecheck: /usr/bin/xcrun --sdk iphoneos --show-sdk-path found no iPhoneOS SDK in Command Line Tools" >&2
		else
			echo "/usr/bin/xcrun --sdk iphoneos --show-sdk-path found no iPhoneOS SDK in the selected full Xcode installation" >&2
			exit 1
		fi
	fi
	for mode in address thread; do
		if [ "$mode" = thread ]; then
			[ "$name" != moq_wire ] || continue
			lib=$out/plain-$name/lib${name}_c.a
		else
			lib=$libraries/lib${name}_c.$extension
		fi
		args=("${flags[@]}" "-sanitize=$mode" -I "$dir/swift")
		if [ "$extension" = dylib ]; then args+=(-target "$target"); fi
		swiftc "${args[@]}" -module-name Bindings -emit-module -emit-module-path "$dir/Bindings.swiftmodule" -c "$source" -o "$dir/binding.o"
		client() {
			swiftc "${args[@]}" -I "$dir" "$1" "$dir/binding.o" "$lib" "${link[@]}" -o "$dir/client"
			"$dir/client"
		}
		# The interpreter calls nothing of `kept`.
		if [ "$mode" = address ] && [ "$name" != kept ]; then client "$dir/replay.swift"; fi
		case $name in
		slab) client snek-ffi/swift/handles.swift ;;
		kept)
			client snek-ffi/swift/kept.swift
			# On Linux, ThreadSanitizer doesn't see that Dispatch and Swift's executor order what they hand to a thread. Apple's does.
			if [ "$mode" = address ] || [ "$(uname)" = Darwin ]; then client snek-ffi/swift/tasks.swift; fi
			;;
		esac
	done
done
