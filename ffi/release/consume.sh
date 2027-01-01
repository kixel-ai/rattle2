#!/usr/bin/env bash
# consume.sh [LANGUAGE]...
#
# Has snek pack `moq_wire` for this host, installs each package as its user would, and has a program make the calls that
# Rattle's interpreter recorded. That is in a folder outside of this checkout, whose programs only get the installed package and the
# recorded answers. Swift's needs a Mac. With PACKED, it takes the packages of that folder instead.
set -euo pipefail

known=(c cpp go python kotlin node web)
if [ "$(uname)" = Darwin ]; then known+=(swift); else echo "Swift's package has no consumer here, only on a Mac"; fi
for it in "$@"; do
	[[ " ${known[*]} " = *" $it "* ]] || { echo "there is no \`$it\` here, only ${known[*]}" >&2 && exit 2; }
done
names=("$@")
[ $# != 0 ] || names=("${known[@]}")

repo=$(realpath "$(dirname "$0")/../..")
cd "$repo"
work=$(realpath "$(mktemp -d "${TMPDIR:-/tmp}/ffi-consume.XXXXXX")")
trap 'rm -rf "$work"' EXIT
case "$(uname)-$(uname -m)" in
Darwin-arm64) target=mac-arm64 ;;
Darwin-x86_64) target=mac-x64 ;;
Linux-aarch64) target=linux-arm64 ;;
Linux-x86_64) target=linux-x64 ;;
*) echo "no consumer for this host" >&2 && exit 1 ;;
esac
packed=${PACKED:-$work/packed}
packed_slab=${PACKED_SLAB:-$work/packed-slab}
if [ -n "${PACKED:-}" ] && [[ " ${names[*]} " = *" swift "* ]]; then
	packed_slab=${PACKED_SLAB:?PACKED_SLAB is required with PACKED when consuming Swift}
fi
if [ -z "${PACKED:-}" ]; then
	(
		# Pack the working files, including uncommitted edits, without changing the caller's index.
		status=$(git status --porcelain)
		if [ -n "$status" ]; then
			cp "$(git rev-parse --git-path index)" "$work/index"
			tree=$(export GIT_INDEX_FILE=$work/index && git add -A && git write-tree)
			commit=$(git -c user.name=test -c user.email=test@example.com commit-tree "$tree" -p HEAD -m "consumer test")
			git clone -q --shared --no-checkout . "$work/repo"
			cd "$work/repo"
			git checkout -q --detach "$commit"
			unset CARGO_TARGET_DIR
		fi
		# Quest already fetched the MIR and generated glue in the original checkout.
		if [ -n "$status" ] || [ -z "${QUEST_TIER:-}" ]; then
			rattle/snek.sh fetch moq_wire moq_wire_c moq_wire_kt moq_wire_node moq_wire_py
			if [[ " ${names[*]} " = *" swift "* ]]; then
				rattle/snek.sh fetch slab slab_c
			fi
		fi
		pack=(rattle/snek.sh ffi pack moq_wire)
		if [[ " ${names[*]} " = *" kotlin "* ]]; then
			pack=(nix develop .#kotlin --command "${pack[@]}")
		fi
		"${pack[@]}" --lang "$(IFS=, && echo "${names[*]}")" --target "$target" --out "$packed" >/dev/null
		if [[ " ${names[*]} " = *" swift "* ]]; then
			mkdir -p "$packed_slab"
			"${pack[@]/moq_wire/slab}" --lang swift --target "$target" --out "$packed_slab" >/dev/null
		fi
	)
fi
packed=$(realpath "$packed")
# What the development shell sets for its own Python would mislead another one.
unset PYTHONPATH _PYTHON_SYSCONFIGDATA_NAME _PYTHON_HOST_PLATFORM
answers=$work/answers/moq_wire/mir
mkdir -p "$answers"
cp rattle/moq_wire/mir/c{all,ase}s.txt "$answers/"
snek-ffi/example.sh replay "$work/writer"
writer=$work/writer
# shellcheck disable=SC2329
nixpkgs() { nix shell --inputs-from "$repo" "${tools[@]/#/nixpkgs#}" --command "$@"; }

# The loop at the end calls each of these.
# shellcheck disable=SC2329
use_c() {
	local tools=(pkg-config) flags
	mkdir package
	tar -xzf "$packed"/moq_wire-*-c.tar.gz -C package
	cp "$repo/snek-ffi/replay/test.h" .
	(cd "$repo" && "$writer" c rattle/moq_wire) >calls.c
	flags=$(PKG_CONFIG_PATH=$PWD/package/pkgconfig/$target nixpkgs pkg-config --cflags --libs moq_wire)
	# shellcheck disable=SC2086 # It has several.
	cc -std=c11 -D_GNU_SOURCE -I . calls.c $flags -lpthread -o calls
	timeout 120 ./calls "$answers"
	echo "C agrees"
}
# shellcheck disable=SC2329
use_cpp() {
	local tools=(cmake)
	mkdir package
	tar -xzf "$packed"/moq_wire-*-cpp.tar.gz -C package
	cp "$repo/snek-ffi/replay/test.h" .
	(cd "$repo" && "$writer" cpp rattle/moq_wire) >calls.cpp
	cat >CMakeLists.txt <<-'END'
		cmake_minimum_required(VERSION 3.25)
		project(consumer CXX)
		set(CMAKE_CXX_STANDARD 23)
		find_package(moq_wire CONFIG REQUIRED)
		# As a dependency's config may too.
		find_package(moq_wire CONFIG REQUIRED)
		find_package(Threads REQUIRED)
		add_executable(calls calls.cpp)
		target_link_libraries(calls moq_wire Threads::Threads)
	END
	# Which library each system gets, of a package that has all of them, or none and an error. No toolchain of theirs is here, so
	# this sets what each would.
	local it
	mkdir systems
	cp -r package/cmake systems/
	for it in {linux,mac,ios,ios-simulator,android}-arm64 {linux,mac,android}-x64; do
		install -D /dev/null "systems/lib/$it/libmoq_wire_c.a"
	done
	for it in windows-arm64 windows-x64; do install -D /dev/null "systems/lib/$it/moq_wire_c.lib"; done
	cat >systems/CMakeLists.txt <<-'END'
		cmake_minimum_required(VERSION 3.25)
		project(systems NONE)
		# In a scope of its own, as a target is.
		function(check wanted)
		  foreach(it APPLE WIN32 ANDROID CMAKE_OSX_ARCHITECTURES CMAKE_OSX_SYSROOT CMAKE_SYSTEM_NAME CMAKE_SYSTEM_PROCESSOR)
		    set(${it} "")
		  endforeach()
		  set(CMAKE_HOST_SYSTEM_PROCESSOR arm64)
		  foreach(it ${ARGN})
		    string(REGEX MATCH "^([^=]+)=(.*)$" _ "${it}")
		    string(REPLACE "," ";" value "${CMAKE_MATCH_2}")
		    set(${CMAKE_MATCH_1} "${value}")
		  endforeach()
		  set(moq_wire_DIR "${CMAKE_SOURCE_DIR}/cmake")
		  find_package(moq_wire CONFIG QUIET)
		  set(got none)
		  if(moq_wire_FOUND)
		    get_target_property(got moq_wire IMPORTED_LOCATION)
		    cmake_path(GET got PARENT_PATH got)
		    cmake_path(GET got FILENAME got)
		  endif()
		  if(NOT got STREQUAL wanted)
		    message(FATAL_ERROR "${ARGN} got ${got}, not ${wanted}")
		  endif()
		endfunction()
		file(STRINGS systems.txt systems)
		set(at 0)
		foreach(line ${systems})
		  separate_arguments(line)
		  # Each has a folder of its own, as an imported target is there for the rest of one.
		  math(EXPR at "${at} + 1")
		  file(WRITE "${CMAKE_BINARY_DIR}/of/${at}/CMakeLists.txt" "check(${line})")
		  add_subdirectory("${CMAKE_BINARY_DIR}/of/${at}" "${CMAKE_BINARY_DIR}/in/${at}")
		endforeach()
	END
	cat >systems/systems.txt <<-'END'
		ios-arm64 APPLE=1 CMAKE_SYSTEM_NAME=iOS CMAKE_OSX_SYSROOT=/X/iPhoneOS27.2.sdk
		ios-arm64 APPLE=1 CMAKE_SYSTEM_NAME=iOS CMAKE_OSX_SYSROOT=iphoneos CMAKE_OSX_ARCHITECTURES=arm64
		ios-simulator-arm64 APPLE=1 CMAKE_SYSTEM_NAME=iOS CMAKE_OSX_SYSROOT=/X/iPhoneSimulator27.2.sdk
		ios-simulator-arm64 APPLE=1 CMAKE_SYSTEM_NAME=iOS CMAKE_OSX_SYSROOT=iphonesimulator CMAKE_OSX_ARCHITECTURES=arm64
		none APPLE=1 CMAKE_SYSTEM_NAME=iOS CMAKE_OSX_SYSROOT=iphonesimulator CMAKE_OSX_ARCHITECTURES=x86_64
		none APPLE=1 CMAKE_SYSTEM_NAME=tvOS CMAKE_SYSTEM_PROCESSOR=arm64
		mac-arm64 APPLE=1 CMAKE_SYSTEM_NAME=Darwin CMAKE_SYSTEM_PROCESSOR=arm64
		mac-x64 APPLE=1 CMAKE_SYSTEM_NAME=Darwin CMAKE_SYSTEM_PROCESSOR=arm64 CMAKE_OSX_ARCHITECTURES=x86_64
		none APPLE=1 CMAKE_SYSTEM_NAME=Darwin CMAKE_SYSTEM_PROCESSOR=arm64 CMAKE_OSX_ARCHITECTURES=arm64,x86_64
		linux-arm64 CMAKE_SYSTEM_NAME=Linux CMAKE_SYSTEM_PROCESSOR=aarch64
		linux-x64 CMAKE_SYSTEM_NAME=Linux CMAKE_SYSTEM_PROCESSOR=x86_64
		none CMAKE_SYSTEM_NAME=Linux CMAKE_SYSTEM_PROCESSOR=riscv64
		android-arm64 ANDROID=1 CMAKE_SYSTEM_NAME=Android CMAKE_SYSTEM_PROCESSOR=aarch64
		android-x64 ANDROID=1 CMAKE_SYSTEM_NAME=Android CMAKE_SYSTEM_PROCESSOR=x86_64
		windows-arm64 WIN32=1 CMAKE_SYSTEM_NAME=Windows CMAKE_SYSTEM_PROCESSOR=ARM64
		windows-x64 WIN32=1 CMAKE_SYSTEM_NAME=Windows CMAKE_SYSTEM_PROCESSOR=AMD64
	END
	# shellcheck disable=SC2016 # The shell inside nixpkgs expands these values.
	ANSWERS="$answers" nixpkgs bash -euc '
		cmake -S . -B build -Dmoq_wire_DIR="$PWD/package/cmake"
		cmake --build build
		timeout 120 build/calls "$ANSWERS"
		cmake -S systems -B systems/build
	'
	echo "C++ agrees, and CMake picks the library of each system"
}
# shellcheck disable=SC2329
use_go() {
	mkdir package client
	tar -xzf "$packed"/moq_wire-*-go.tar.gz -C package
	(cd "$repo" && "$writer" go rattle/moq_wire "$work/go/client")
	# It also writes the package, which this has to get from the module.
	rm -r client/go
	cp "$repo/snek-ffi/go/replay_test.go" client/
	sed -i.old 's|"replay/go/moqwire"|"moq_wire/go/moqwire"|' client/moq_wire_replay_test.go
	rm client/*.old
	cat >client/go.mod <<-'END'
		module replay

		go 1.27

		require moq_wire v0.0.0

		replace moq_wire => ../package
	END
	cd client
	env -u CGO_LDFLAGS RATTLE="$work/answers" GOTOOLCHAIN=local GOPROXY=off GOCACHE="$work/go/cache" \
		nix develop "$repo#go" --command go test -timeout 120s -count=1 -v .
}
# shellcheck disable=SC2329
use_python() {
	# The archive without a language in its name.
	source_of() { find "$packed" -name "$1-*.tar.gz" | grep -E "/$1-[0-9.]+\.tar\.gz$"; }
	local pythons pip setuptools build version abi wheel
	nix build --inputs-from "$repo" --no-link --print-out-paths \
		"$repo#pythons" nixpkgs#python3Packages.pip^out nixpkgs#python3Packages.setuptools^out nixpkgs#python3^out >paths
	{
		read -r pythons
		read -r pip
		read -r setuptools
		read -r build
	} <paths
	cp "$repo/snek-ffi/python/replay.py" .
	(cd "$repo" && "$writer" python rattle/moq_wire) >calls.py
	installed() {
		"$pythons/$1/bin/python3" -m venv --without-pip "$2"
		PYTHONPATH=$(echo "$pip"/lib/python*/site-packages) "$2/bin/python" -m pip --disable-pip-version-check install --no-index "$3"
		"$2/bin/python" calls.py "$answers"
	}
	for version in oldest newest free-threaded; do
		abi=abi3
		[ "$version" != free-threaded ] || abi=abi3t
		wheel=$(ls "$packed"/moq_wire-*-"$abi"-*.whl)
		installed "$version" "$version" "$wheel"
	done
	# A wheel of the sdist has a library of this platform, so its name must say so.
	PYTHONPATH=$(echo "$pip"/lib/python*/site-packages):$(echo "$setuptools"/lib/python*/site-packages) "$build/bin/python3" -m pip \
		--disable-pip-version-check wheel --no-index --no-build-isolation --no-deps -w built "$(source_of moq_wire)"
	ls built
	if compgen -G 'built/*-any.whl'; then return 1; fi
	"$build/bin/python3" -m venv --without-pip built/venv
	PYTHONPATH=$(echo "$pip"/lib/python*/site-packages) built/venv/bin/python -m pip --disable-pip-version-check install --no-index built/*.whl
	built/venv/bin/python calls.py "$answers"
}
# shellcheck disable=SC2329
use_kotlin() {
	(cd "$repo" && "$writer" kotlin rattle/moq_wire) >Calls.kt
	cp "$packed"/moq_wire-*-maven.jar moq_wire.jar
	# With no java.library.path: the JAR has the library.
	# shellcheck disable=SC2016 # That shell sets them.
	nix develop "$repo#kotlin" --command bash -euc '
		kotlinc -J-Xmx3g -nowarn -cp moq_wire.jar Calls.kt -d calls.jar
		java -Xcheck:jni -cp "calls.jar:moq_wire.jar:$KOTLIN_STDLIB" CallsKt
	'
}
# shellcheck disable=SC2329
use_node() {
	local it
	echo '{ "type": "module", "private": true }' >package.json
	npm install --offline --ignore-scripts --no-audit --no-fund --cache "$work/node/cache" "$packed"/moq_wire-[0-9]*.tgz
	mkdir -p snek-ffi/javascript mir2llvm/tests
	cp "$repo/snek-ffi/javascript/replay.mjs" snek-ffi/javascript/
	cp "$repo"/mir2llvm/tests/{shared,replay}.mjs mir2llvm/tests/
	python3 -c 'import json, sys, tomllib
rs = tomllib.load(open(sys.argv[1], "rb"))["rs"]
print(json.dumps([it.rsplit("::", 1)[1] for it in rs["interpreted"]]))' "$repo/rattle/moq_wire/snek.toml" >cases.json
	cat >calls.mjs <<-'END'
		import { readFile } from "node:fs/promises";
		import { load } from "moq_wire";
		import { recorded } from "./snek-ffi/javascript/replay.mjs";

		const text = (path) => readFile(path, "utf8");
		const table = JSON.parse(await text("node_modules/moq_wire/index.json"));
		const read = (file) => text(`${process.argv[2]}/${file}`).catch(() => undefined);
		const got = await recorded({ api: await load(), table, cases: JSON.parse(await text("cases.json")), read });
		if (!got.calls || !got.cases || got.wrong || got.uncalled.length) throw new Error(JSON.stringify(got));
		console.log(`${got.calls} calls and ${got.cases} cases agree`);
	END
	for it in node bun; do timeout 120 "$it" calls.mjs "$answers"; done
}
# shellcheck disable=SC2329
use_web() {
	echo '{ "type": "module", "private": true }' >package.json
	npm install --offline --ignore-scripts --no-audit --no-fund --cache "$work/web/cache" "$packed"/moq_wire-web-*.tgz
	cp -r "$repo"/mir2llvm/tests harness
	cat >calls.mjs <<-'END'
		import { readFile } from "node:fs/promises";
		import { load } from "moq_wire-web";
		import { replay } from "./harness/replay.mjs";
		import { describe } from "./harness/shared.mjs";
		import { Linear } from "./harness/web.mjs";

		const text = (path) => readFile(path, "utf8");
		const table = await describe(await readFile("node_modules/moq_wire-web/index.wasm"));
		// The package has none of the crate's test functions, of which the interpreter recorded calls too.
		const exported = new Set(table.functions.map((it) => it.call));
		const has = (line) => line === "" || !line.includes('"call"') || exported.has(JSON.parse(line).call);
		const read = async (file) => (await text(`${process.argv[2]}/${file}`)).split("\n").filter(has).join("\n");
		const values = new Linear(await load(), table);
		const got = await replay(values, table.functions, read, []);
		values.dispose();
		if (!got.calls || got.wrong || got.uncalled.length) throw new Error(JSON.stringify(got));
		console.log(`${got.calls} calls agree`);
	END
	timeout 120 node calls.mjs "$answers"
}
# shellcheck disable=SC2329
use_swift() {
	[ "$(uname)" = Darwin ] || { echo "Swift needs a Mac" >&2 && return 1; }
	mkdir -p client/Sources/calls
	/usr/bin/unzip -q "$packed"/moq_wire-*.xcframework.zip -d moq_wire
	/usr/bin/unzip -q "$packed_slab"/slab-*.xcframework.zip -d slab
	(cd "$repo" && "$writer" --swift rattle/moq_wire) | sed 's/Bindings/moq_wire/g' >client/Sources/calls/calls.swift
	cat >client/Package.swift <<-'END'
		// swift-tools-version: 6.2
		import PackageDescription

		let package = Package(
		    name: "client",
		    platforms: [.macOS(.v26)],
		    dependencies: [.package(path: "../moq_wire")],
		    targets: [.executableTarget(name: "calls", dependencies: ["moq_wire"], swiftSettings: [.unsafeFlags(["-parse-as-library"])])]
		)
	END
	cd client
	# Xcode's own tools: Nix's variables name an SDK without Swift.
	env -i HOME="$work" PATH=/usr/bin:/bin:/usr/sbin:/sbin TMPDIR="$work" ${XCODE:+DEVELOPER_DIR="$XCODE"} \
		/usr/bin/swift run --disable-sandbox calls
	mkdir -p ../smoke/Sources/smoke
	cat >../smoke/Package.swift <<-'END'
		// swift-tools-version: 6.0
		import PackageDescription

		let package = Package(
		    name: "smoke",
		    platforms: [.macOS("12.3"), .iOS(.v16)],
		    dependencies: [
		        .package(path: "../moq_wire"),
		        .package(path: "../slab"),
		    ],
		    targets: [.executableTarget(name: "smoke", dependencies: ["moq_wire", "slab"])]
		)
	END
	cat >../smoke/Sources/smoke/main.swift <<-'END'
		import moq_wire
		import slab
		print("SwiftPM bindings loaded")
	END
	env -i HOME="$work" PATH=/usr/bin:/bin:/usr/sbin:/sbin TMPDIR="$work" ${XCODE:+DEVELOPER_DIR="$XCODE"} \
		/usr/bin/swift build --package-path ../smoke --disable-sandbox
}

jobs=() failed=0
for it in "${names[@]}"; do
	it=${it//-/_}
	mkdir "$work/$it"
	(cd "$work/$it" && "use_$it") >"$work/$it.log" 2>&1 &
	jobs+=($!)
done
for i in "${!jobs[@]}"; do
	it=${names[$i]//-/_}
	wait "${jobs[$i]}" || {
		failed=1
		echo "$it failed:" >&2
		tail -40 "$work/$it.log" >&2
		continue
	}
	echo "$it: $(tail -1 "$work/$it.log")"
done
exit "$failed"
