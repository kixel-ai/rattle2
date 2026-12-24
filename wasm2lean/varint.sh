#!/usr/bin/env bash
# varint.sh [--planted]
#
# Compiles generated/varint to WebAssembly, and has Lean check the proof about those bytes. With --planted, `mir2rs`
# writes `<=` for `<`: then the proof has to fail, and Lean has to accept one that the claim is wrong.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$PWD/.tmp/wasm2lean/proof
checkout=$PWD
sha256=5131629ba7fd422af985b771bd30232dd047c0d46d051fe0bd0080b5811c7bf3
if [ "${1:-}" = --planted ]; then
	work=$PWD/.tmp/wasm2lean/planted
	sha256=20c2ba8dd4de186caf86e6f9ff492ccd901db889e7f72e4747c28fd874f4bb41
fi
rm -rf "$work"
mkdir -p "$work"
if [ "${1:-}" = --planted ]; then
	checkout=$work/checkout
	mkdir "$checkout"
	git ls-files -z -co --exclude-standard -- Cargo.toml Cargo.lock rust-toolchain.toml mir2rs generated/{build,lib}.rs generated/varint \
		rattle/varint wasm2lean | xargs -0 cp --parents -t "$checkout"
	rule='Binary::Lt => Some(plant!("<",'
	[ "$(grep -cF "$rule" "$checkout/mir2rs/src/ops.rs")" = 1 ]
	sed -i "s/$rule/${rule/</<=}/" "$checkout/mir2rs/src/ops.rs"
fi

wasm2lean/varint/build.sh "$checkout" "$work/target"
# The proof names what LLVM made of the function, so another compiler needs another look at it.
sha256sum --check <<<"$sha256  $work/target/varint.wasm"

# Only this folder can be written to in the sandbox.
proof=$work/lean
mkdir "$proof"
cp "$work/target/varint.wasm" wasm2lean/varint/*.lean "$proof"
run() { wasm2lean/sandbox.sh "$proof" "$@"; }

# Lifts the two exports and the function that both call, which is number 1. The rest of the module is Rust's panics.
run python3 -m wasm2lean check varint.wasm --name Wasm --func value --func rest --func 1 --no-callees --keep-custom --single -d .
run lean -o Spec.olean Spec.lean &
run lean -o Leaf.olean Leaf.lean
wait $!
run lean -o Statement.olean Statement.lean

# Only the axioms of Lean itself: a proof by evaluation, or none, has others.
kernel() {
	local file=$1
	shift
	run python3 -m wasm2lean lean "$file" -d . "${@/#/--require-kernel=Varint.}"
}
if [ "${1:-}" = --planted ]; then
	kernel Planted.lean wrong &
	if run lean Proof.lean >"$work/proof.log" 2>&1; then
		echo "the proof holds for the broken translator too" >&2
		exit 1
	fi
	grep -q '^Proof.lean:.*error' "$work/proof.log"
	wait $!
	echo "seen: the proof fails, and the claim is proven wrong"
else
	run lean --run Check.lean varint.wasm /answers &
	time kernel Proof.lean value_correct rest_correct only fresh
	wait $!
fi
