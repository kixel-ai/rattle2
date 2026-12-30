#!/usr/bin/env bash
# stdlib.sh OUTPUT [COMPILER SHA256]
#
# Builds the bundle that `snek toolchain` downloads, from the pinned source: the compiler, the logic, and the standard
# library with its proofs. It also has `antt` and Rattle's own `rattle_format`, for `snek fmt`, which no proof covers. OUTPUT is a
# .tar.zst file, which this replaces.
#
# On ARM64 it also has the tools that x86-64 hosts compile themselves, and `helpers.sha256` with the hash of each one's sources.
# Linux makes static executables in `nix develop .#bootstrap`, on x86-64 too. macOS makes native Mach-O executables in the LLVM shell, with what
# `bootstrap-arm64.sh` made as COMPILER, and with SNEK_BOOTSTRAP naming the folder that `packages.sh` wrote from this revision.
set -euo pipefail

[ $# = 1 ] || [ $# = 3 ] || {
	echo "usage: $0 OUTPUT [COMPILER SHA256]" >&2; exit 2
}
output=$(realpath "$1")
if [ $# = 3 ]; then
	compiler=$(realpath "$2")
	[[ $3 =~ ^[a-f0-9]{64}$ ]] || {
		echo "error: expected a SHA-256" >&2; exit 2
	}
fi
if [ "$(uname -s):$(uname -m)" = Linux:aarch64 ] || [ "$(uname -s):$(uname -m)" = Darwin:arm64 ]; then
	bootstrap=$(realpath "${SNEK_BOOTSTRAP:?set it to the folder that rattle/packages.sh wrote from this revision}")
fi
cd "$(dirname "$0")/.."
pins=$(rattle/snek.sh pins)
eval "$pins"
repo=$PWD
native=0
if [ "$(uname -s)" = Darwin ]; then
	native=1
fi

if [ $# = 1 ]; then
	# The pinned bundle has the pinned compiler. The source has it before there is a bundle, where `bootstrap.sh` built it, and may also
	# have one of an older pin of the same commit.
	compiler=$STDLIB/rattle
	[ -e "$compiler" ] || compiler=$RATTLE_CACHE/src/rattle/build/rattle
else
	RATTLE_SHA256=$3
fi

work=$(mktemp -d "$RATTLE_CACHE/work.XXXXXX")
# What it copies of the cached source can't be written to.
trap 'chmod -R u+w "$work" && rm -rf "$work"' EXIT
mkdir -p "$work/bundle/stdlib"
if [ "$native" = 1 ]; then
	# Each native step gets the same cleared environment and a private writable directory. This is the macOS counterpart of the
	# trusted Linux staged runner, without pretending that a mount namespace exists.
	mkdir -p "$work"/{home,tmp,call-table}
	cargo_home="$work/home/cargo"
	rustup_home="$work/home/rustup"
	mkdir -p "$cargo_home" "$rustup_home"
	sdk_env=()
	sdk_path=""
	if [ -n "${SDKROOT:-}" ]; then
		sdk_path=$SDKROOT
	elif command -v xcrun >/dev/null 2>&1; then
		sdk_path=$(xcrun --sdk macosx --show-sdk-path)
	fi
	[ -z "$sdk_path" ] || sdk_env=("SDKROOT=$sdk_path" "LIBRARY_PATH=$sdk_path/usr/lib")
	# Nix supplies libiconv separately from its SDK. Pass just that directory to the AnTT build, whose program uses nothing of it.
	sdk_env+=("RUSTFLAGS=${SNEK_ICONV_LIB:+-Lnative=$SNEK_ICONV_LIB }-Clink-arg=-Wl,-dead_strip_dylibs")
	native_exec() {
		local folder=$1
		shift
		(
			cd "$folder"
			env -i \
				PATH="$PATH" HOME="$work/home" TMPDIR="$work/tmp" CARGO_HOME="$cargo_home" RUSTUP_HOME="$rustup_home" \
				LANG=C.UTF-8 TERM=dumb RATTLE_COMMIT="$RATTLE_COMMIT" \
				"${sdk_env[@]}" \
				RATTLE_STDLIB="$work/bundle/stdlib" \
				RATTLE_CALL_TABLE="$work/call-table" "$@"
		)
	}
fi
cp "$compiler" "$work/bundle/stdlib/rattle"
sha256sum --check <<<"$RATTLE_SHA256  $work/bundle/stdlib/rattle"

# Only antt can print listings.rt, and `snek fmt` runs it to format proofs, so the bundle has it too.
listings() {
	cp -r "$RATTLE_CACHE/src" "$work/build"
	# The source tree is shared read-only. The bootstrap mutates this private copy.
	chmod -R u+rwX "$work/build"
	rm -rf "$work/build/rattle/build"
	mkdir "$work/build/rattle/build"
	if [ "$native" = 1 ]; then
		rattle/remapped-rustc.sh "$work/bin" "$work/build" "$(realpath "$cargo_home")"
		native_exec "$work/build/antt" cargo fetch --locked
	else
		rattle/sandbox.sh --build "$work/build" /ours/fetch.sh
	fi
	if [ "$native" = 1 ]; then
		# shellcheck disable=SC2016 # The inner Bash expands it.
		native_exec "$work/build/rattle" bash -euo pipefail -c '
			PATH=$1:$PATH cargo build --manifest-path ../antt/Cargo.toml --release --offline --locked --package antt \
				--target-dir build/cargo \
				--config profile.release.lto=false --config profile.release.codegen-units=16 >&2
			cat compiler/backend/abi/tables/listings/line.rt
			build/cargo/release/antt nf --whole --no-cache compiler/backend/abi/tables/assembly/src/Print.antt text | tr -d "\""' bash "$work/bin" >"$work/listings.rt"
		cp "$work/build/rattle/build/cargo/release/antt" "$work/antt"
	else
		# Rattle's own steps build a static antt, but only name x86-64. The memory functions beside their allocator are in its
		# assembly, so ARM64 has musl's.
		if [ "$(uname -m)" = aarch64 ]; then
			python3 -I rattle/antt-arm64.py "$work/build/rattle/bootstrap"
		fi
		rattle/sandbox.sh --offline --build "$work/build" bash -euo pipefail -c '
			source bootstrap/steps.sh
			build_antt --config profile.release.lto=false --config profile.release.codegen-units=16
			generate_sources'
		rattle/sandbox.sh --offline --build "$work/build" cat build/compiler/backend/abi/tables/listings/src/lib.rt >"$work/listings.rt"
		rattle/sandbox.sh --offline --build "$work/build" cat build/cargo/release/antt >"$work/antt"
	fi
	chmod +x "$work/antt"
}
listings &
antt=$!
# ARM64 has it among the tools below.
formatter() {
	[ "$(uname -m)" = x86_64 ] || return 0
	mkdir -p "$work"/{compiler,tools}
	cp "$work/bundle/stdlib/rattle" "$work/compiler"
	rattle/sandbox.sh --offline --empty-home --ro-bind "$work/compiler" /stdlib --bind "$work/tools" /proofs \
		python3 -I /ours/steps.py rattle_format
}
formatter &
format=$!
status=0
if [ "$native" = 1 ]; then
	native_exec "$RATTLE_CACHE/src/rattle" python3 -I "$repo/rattle/native-stdlib.py" stdlib || status=$?
else
	rattle/sandbox.sh --offline --empty-home --bind "$work/bundle/stdlib" /stdlib python3 -I /ours/steps.py stdlib || status=$?
fi
listing_status=0
wait "$antt" || listing_status=$?
format_status=0
wait "$format" || format_status=$?
[ "$status" = 0 ] || exit "$status"
[ "$format_status" = 0 ] || exit "$format_status"
[ "$listing_status" = 0 ] || exit "$listing_status"
mv "$work/listings.rt" "$work/bundle/stdlib/"

case "$(uname -s):$(uname -m)" in
Darwin:arm64)
	compiler_magic=$(od -An -tx1 -N8 "$work/bundle/stdlib/rattle" | tr -d ' \n')
	[ "$compiler_magic" = cffaedfe0c000001 ] || {
		echo "error: the bundled compiler is not a Mach-O ARM64 executable" >&2
		exit 1
	}
	;;
Linux:x86_64 | Linux:aarch64)
	expected_machine=0
	case "$(uname -m)" in
	x86_64) expected_machine=62 ;;
	aarch64) expected_machine=183 ;;
	esac
	compiler_magic=$(od -An -tx1 -N4 "$work/bundle/stdlib/rattle" | tr -d ' \n')
	compiler_machine=$(od -An -tu2 -j18 -N2 "$work/bundle/stdlib/rattle" | tr -d ' \n')
	if [ "$compiler_magic" != 7f454c46 ] || [ "$compiler_machine" != "$expected_machine" ]; then
		echo "error: the bundled compiler is not an ELF for $(uname -m)" >&2
		exit 1
	fi
	;;
*)
	echo "error: unsupported helper host $(uname -s) $(uname -m)" >&2
	exit 1
	;;
esac

if [ "$(uname -s):$(uname -m)" = Linux:aarch64 ] || [ "$(uname -s):$(uname -m)" = Darwin:arm64 ]; then
	rattle/helpers.sh >"$work/bundle/stdlib/helpers.sha256"
	cmp "$bootstrap/helpers.sha256" "$work/bundle/stdlib/helpers.sha256" || {
		echo "error: the packages in $bootstrap are of other sources than this revision" >&2
		exit 1
	}
	rattle/bootstrap-arm64-tools.sh "$bootstrap" "$work/bundle/stdlib"
else
	cp "$work/tools/rattle_format" "$work/bundle/stdlib/"
	rattle/static.sh "$work/bundle/stdlib/rattle_format"
fi
llvm-strip "$work/antt"
if [ "$native" = 1 ]; then rattle/darwin.sh "$work/antt" rattle-antt; else rattle/static.sh "$work/antt"; fi
mv "$work/antt" "$work/bundle/stdlib/"
# Of what is linked into the static ones: by Rust into `antt`, and by `mir2llvm/examples/hosted.rs` and `bootstrap-arm64.sh` into the
# rest on ARM64, which alone have mimalloc.
if [ "$native" = 0 ]; then
	mkdir "$work/bundle/stdlib/licenses/static"
	cp "$RATTLE_CACHE"/src/rattle/bootstrap/LICENSE-{MUSL,LIBUNWIND} "$work/bundle/stdlib/licenses/static"
	if [ "$(uname -m)" = aarch64 ]; then cp "$MIR2LLVM_MUSL/LICENSE-MIMALLOC" "$work/bundle/stdlib/licenses/static"; fi
fi

# Every step starts without AnTT's cache, so nobody needs one. A file in both logics is stored once.
# shellcheck disable=SC2016 # The inner Bash expands it.
if [ "$native" = 1 ]; then
	native_exec "$work/bundle" bash -euo pipefail -c '
	rm -rf stdlib/crates/*.cache
	(cd stdlib/checked_logic && find . -type f -print0) | while IFS= read -r -d "" file; do
		if cmp -s "stdlib/checked_logic/$file" "stdlib/checked_linux_logic/$file"; then
			ln -f "stdlib/checked_logic/$file" "stdlib/checked_linux_logic/$file"
		fi
	done
	tar --create --sort=name --format=gnu --owner=0 --group=0 --numeric-owner --mode=u=rwX,go=rX --mtime=@0 stdlib' |
		zstd -3 -T0 -q -f -o "$output"
else
	rattle/sandbox.sh --offline --empty-home --bind "$work/bundle" /bundle bash -euo pipefail -c '
	cd /bundle
	rm -rf stdlib/crates/*.cache
	(cd stdlib/checked_logic && find . -type f -print0) | while IFS= read -r -d "" file; do
		if cmp -s "stdlib/checked_logic/$file" "stdlib/checked_linux_logic/$file"; then
			ln -f "stdlib/checked_logic/$file" "stdlib/checked_linux_logic/$file"
		fi
	done
	tar --create --sort=name --format=gnu --owner=0 --group=0 --numeric-owner --mode=u=rwX,go=rX --mtime=@0 stdlib' |
		zstd -3 -T0 -q -f -o "$output"
fi
sha256sum "$output"
