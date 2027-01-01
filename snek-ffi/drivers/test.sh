#!/usr/bin/env bash
# With a comma-separated list, exercise the real SDK links and export checks for those targets.
# Without one, test this host, including the sanitizer and negative cases on Linux x64.
set -euo pipefail
cd "$(dirname "$0")/../.."
case "$(uname -sm)" in
"Linux x86_64") host=linux-x64 ;;
"Linux aarch64") host=linux-arm64 ;;
"Darwin arm64") host=mac-arm64 ;;
"Darwin x86_64") host=mac-x64 ;;
*) host= ;;
esac
targets=${1:-$host}
: "${targets:?pass the target list for this SDK}"
mkdir -p .tmp
# Build it before a test's linker or sanitizer could apply to it too.
if [ -z "${SNEK_BIN:-}" ]; then
	cargo build -q -p snek --no-default-features --features ffi,llvm --bin snek --target-dir .tmp/targets/drivers
	export SNEK_BIN=$PWD/.tmp/targets/drivers/debug/snek
fi
work=$(mktemp -d "$PWD/.tmp/drivers.XXXXXX")
trap 'rm -rf "$work"' EXIT
cp "$(git rev-parse --git-path index)" "$work/index"
tree=$(export GIT_INDEX_FILE=$work/index && git add -A && git write-tree)
commit=$(git -c user.name=test -c user.email=test@example.com commit-tree "$tree" -p HEAD -m "courier test")
git clone -q --shared --no-checkout . "$work/repo"
(
	cd "$work/repo"
	git checkout -q --detach "$commit"
	rattle/snek.sh fetch courier courier_c courier_kt courier_node courier_py
	if [ "$#" -gt 0 ]; then
		rattle/snek.sh ffi pack courier --lang c --target "$targets" --out "$work/pack" >/dev/null
		exit
	fi
	rattle/snek.sh ffi pack courier --lang c,go,python,node --target "$host" --out "$work/pack" >/dev/null
	# Even on a host without the Linux sanitizer runtimes, link and call the archive.
	mkdir "$work/c"
	tar -C "$work/c" -xf "$work"/pack/courier-*-c.tar.gz
	flags=$(cat "$work/c/lib/$host/native-libs")
	# shellcheck disable=SC2086 # Rust reports a sequence of linker arguments.
	clang -std=c11 -I "$work/c/include" snek-ffi/drivers/calls.c "$work/c/lib/$host/libcourier_c.a" $flags -o "$work/calls"
	"$work/calls"
	mkdir -p "$work/node/node_modules/courier"
	tar -C "$work/node/node_modules/courier" --strip-components 1 -xf "$work"/pack/courier-*.tgz
	cp snek-ffi/drivers/calls.mjs "$work/node"
	node "$work/node/calls.mjs" >"$work/node/actual"
	"$work/calls" | diff -u - "$work/node/actual"
	# Links the JNI library and checks its exports. Nothing calls it.
	rattle/snek.sh c courier_kt >/dev/null

	# A driver may not leave a name to the process, not even where that has others, as Python's and Node's do.
	sed -i 's/^    drop(send);$/&\n    unsafe extern "C" { fn courier_missing(); }\n    unsafe { courier_missing() };/' rattle/courier/driver.rs
	git -c user.name=test -c user.email=test@example.com commit -qam "a driver that lacks a symbol"
	for lang in c python node; do
		if rattle/snek.sh ffi pack courier --lang "$lang" --target "$host" --out "$work/missing" >"$work/missing.log" 2>&1; then
			echo "accepted an unresolved driver symbol for $lang" >&2
			exit 1
		fi
		# ld64 lists undefined names on separate lines below the architecture.
		if [[ "$host" == mac-* ]]; then
			grep -F 'Undefined symbols for architecture' "$work/missing.log" &&
				grep -F '"_courier_missing", referenced from:' "$work/missing.log"
		else
			grep -i 'undefined.*courier_missing' "$work/missing.log"
		fi || {
			cat "$work/missing.log" >&2; exit 1
		}
	done
	# Reject missing runtime symbols in the static object before the SDK link.
	sed -i 's/courier_missing/__rust_courier_missing/g' rattle/courier/driver.rs
	if rattle/snek.sh c courier_c >"$work/runtime.log" 2>&1; then
		echo "accepted a missing Rust runtime symbol" >&2
		exit 1
	fi
	grep -F 'undefined Rust runtime symbol in filtered.o: __rust_courier_missing' "$work/runtime.log" || {
		cat "$work/runtime.log" >&2; exit 1
	}
	git restore rattle/courier/driver.rs
	git checkout -q --detach "$commit"
	[ "$host" = linux-x64 ] || exit 0

	# Simulate a platform linker which exposed a driver symbol despite our allowlist.
	cat >"$work/leak" <<-'LINKER'
		#!/usr/bin/env bash
		set -eu
		sed -i 's/global:/global: courier_driver_open;/' work/exports.map
		exec clang "$@"
	LINKER
	chmod +x "$work/leak"
	if CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$work/leak rattle/snek.sh c courier_c >"$work/link.log" 2>&1; then
		echo "accepted a driver export" >&2
		exit 1
	fi
	grep -F 'Nobody asked for: courier_driver_open' "$work/link.log" || {
		cat "$work/link.log" >&2; exit 1
	}

	snek-ffi/drivers/consume.sh "$work"
	sed -i '/^axiom courier_raw::open/,$d' rattle/courier/imports.axioms
	if rattle/snek.sh prove --check courier >"$work/prove.log" 2>&1; then
		echo "accepted a proof missing a driver axiom" >&2
		exit 1
	fi
	grep -F 'imports.axioms: the proof takes other contracts' "$work/prove.log" || {
		cat "$work/prove.log" >&2; exit 1
	}
	# Removing the mapping as well must still fail against the MIR declarations.
	sed -i '/^"courier_raw::open"/d' rattle/courier/snek.toml
	if rattle/snek.sh prove --check courier >"$work/mapping.log" 2>&1; then
		echo "accepted a proof missing both mapping and axiom" >&2
		exit 1
	fi
	grep -F 'courier_raw::open is missing from [c.imports]' "$work/mapping.log" || {
		cat "$work/mapping.log" >&2; exit 1
	}
)
