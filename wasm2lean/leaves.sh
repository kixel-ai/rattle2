#!/usr/bin/env bash
# leaves.sh [--planted] [LEAF...]
#
# Compiles each leaf in this folder to WebAssembly, and has Lean check the proofs about those bytes: every leaf if none is
# named. With --planted, `mir2rs` gets one comparison wrong in each: then its proof has to fail, and Lean has to accept one
# that the claim is wrong.
set -euo pipefail

cd "$(dirname "$0")/.."
kind=proof
if [ "${1:-}" = --planted ]; then
	kind=planted
	shift
fi
work=$PWD/.tmp/wasm2lean/$kind

# Sets what a leaf has. A proof names what LLVM made of its functions, so another compiler needs another look at it.
#
# - lift: the functions to lift. The rest of a module is Rust's panics.
# - program: whose functions these are, and what Rattle's interpreter gave.
# - exports: the functions that its `module.rs` exports.
# - theorems: what has to be proven with no axioms but Lean's own.
# - planted: the comparison that `mir2rs` gets wrong, and what for.
# - sha256: the module's, and that of the planted one.
describe() {
	case $1 in
	auth)
		namespace=Auth lift=(0 1 2) program=moq_auth planted=('Gt => Some(">")' 'Gt => Some(">=")')
		exports=(moq_auth::leaf::asked moq_auth::leaf::ends moq_auth::leaf::due)
		theorems=(asked_correct due_correct ends_correct only)
		sha256=(8e776a812132b8f4b166f06e207e6d166681318a3e30b65de68ed7b06b22de94
			ec6a09c60271b79079065f36c77d6e299e8628f953362f2ede64aeac3bead198)
		;;
	lite)
		namespace=Lite lift=(0 1 2) program=moq_wire planted=('Lt => Some(plant!("<",' 'Lt => Some(plant!("<=",')
		exports=(moq_wire::leaf::group moq_wire::leaf::datagram)
		theorems=(group_reads datagram_reads only fresh)
		sha256=(0b2d1155a63bf99e27f47de238267929f37674ef839a61bd4de7b38de4c30dc0
			cb4ad143fb78b51a7f4b9eac491e0f6840672af1ea97a399580b18f1417f45cd)
		;;
	packet)
		namespace=Packet lift=(0 1 2 16) program=kuic_wire planted=('Lt => Some(plant!("<",' 'Lt => Some(plant!("<=",')
		exports=(kuic_wire::leaf::header)
		theorems=(reads only fresh)
		sha256=(7a0b142f8a8a65901902b96c3c7e67e9f335fd3bcbc4c5fa55bbed44ad78a820
			b1b5a4a5a97dfcbd08dec7a98616cf80764ade166435f696c7052025db9da864)
		;;
	varint)
		namespace=Varint lift=(0 1 3) program=varint planted=('Lt => Some(plant!("<",' 'Lt => Some(plant!("<=",')
		exports=(varint::value varint::rest)
		theorems=(value_correct rest_correct only fresh)
		sha256=(204d2f82744d3270e794b88cf20a48142e2126fe8131da8e92241df2b21f944b
			ed75be85430ec0b5b34528460fcdd41d29d269663842f65b933613ffb85fa9b3)
		;;
	*)
		echo "error: no leaf is named $1" >&2
		exit 1
		;;
	esac
}

# Compiles files in a folder, each after those that it imports, and as many at once as that allows.
compile() {
	local folder=$1 file import ready failed=0
	shift
	local left=("$@")
	while [ ${#left[@]} -gt 0 ]; do
		local now=() later=() jobs=()
		for file in "${left[@]}"; do
			ready=1
			while read -r import; do
				if [ -e "$folder/$import.lean" ] && [ ! -e "$folder/$import.olean" ]; then ready=; fi
			done < <(sed -n 's/^import //p' "$folder/$file.lean")
			if [ "$ready" ]; then now+=("$file"); else later+=("$file"); fi
		done
		[ ${#now[@]} -gt 0 ] || return 1
		for file in "${now[@]}"; do
			wasm2lean/sandbox.sh "$folder" lean -o "$file.olean" "$file.lean" >"$folder/$file.log" 2>&1 &
			jobs+=($!)
		done
		for job in "${jobs[@]}"; do wait "$job" || failed=1; done
		if [ $failed = 1 ]; then
			for file in "${now[@]}"; do cat "$folder/$file.log"; done
			return 1
		fi
		left=("${later[@]}")
	done
}

# Checks a file whose theorems may have only the axioms of Lean itself: a proof by evaluation, or none, has others.
kernel() {
	local folder=$1 file=$2
	shift 2
	wasm2lean/sandbox.sh "$folder" python3 -m wasm2lean lean "$file" -d . "${@/#/--require-kernel=$namespace.}"
}

one() {
	local leaf=$1 checkout=$PWD proof=$work/$1/lean file
	describe "$leaf"
	local pinned=${sha256[0]}
	mkdir -p "$proof"
	if [ $kind = planted ]; then
		checkout=$work/$leaf/checkout pinned=${sha256[1]}
		mkdir "$checkout"
		git ls-files -z -co --exclude-standard | xargs -0 cp -d --parents -t "$checkout"
		local rule="Binary::${planted[0]}" broken="Binary::${planted[1]}"
		[ "$(grep -cF "$rule" "$checkout/mir2rs/src/ops.rs")" = 1 ]
		sed -i "s/$rule/$broken/" "$checkout/mir2rs/src/ops.rs"
	fi
	wasm2lean/build.sh "$checkout" "$leaf" "$work/$leaf/target" "$program" "${exports[@]}"
	sha256sum --check <<<"$pinned  $work/$leaf/target/$leaf.wasm"

	# Only this folder can be written to in the sandbox.
	cp "$work/$leaf/target/$leaf.wasm" "$work"/shared/* wasm2lean/"$leaf"/*.lean "$proof"
	wasm2lean/sandbox.sh "$proof" python3 -m wasm2lean check "$leaf.wasm" --name Wasm "${lift[@]/#/--func=}" --no-callees \
		--keep-custom --single -d . >"$proof/lift.log" 2>&1 || {
			cat "$proof/lift.log"
			return 1
		}
	compile "$proof" Spec Statement

	local steps=()
	for file in "$proof"/*.lean; do
		file=$(basename "$file" .lean)
		if [ ! -e "$proof/$file.olean" ] && [[ $file != @(Check|Planted|Proof) ]]; then steps+=("$file"); fi
	done
	if [ $kind = planted ]; then
		kernel "$proof" Planted.lean wrong
		if compile "$proof" "${steps[@]}" Proof >"$proof/proof.log" 2>&1; then
			echo "error: the proof of $leaf holds for the broken translator too" >&2
			return 1
		fi
		grep -q '\.lean:.*error' "$proof/proof.log"
		echo "$leaf: seen, as the proof fails and the claim is proven wrong"
	else
		cp "rattle/$program/mir"/{cases,leaf_cases,value,rest}.txt "$proof" 2>/dev/null || true
		wasm2lean/sandbox.sh "$proof" lean --run Check.lean
		SECONDS=0
		compile "$proof" "${steps[@]}"
		kernel "$proof" Proof.lean "${theorems[@]}"
		echo "$leaf: proven, checked in $SECONDS s"
	fi
}

leaves=("$@")
if [ ${#leaves[@]} = 0 ]; then leaves=(auth lite packet varint); fi
# Without this, a host that proves nothing only finds out after minutes that it lacks the MIR.
for leaf in "${leaves[@]}"; do
	describe "$leaf"
	rattle/snek.sh fetch "$program"
done
rm -rf "$work"
mkdir -p "$work/shared"
WASM2LEAN_ROOT=$(rattle/sandbox.sh --root)
export WASM2LEAN_ROOT
cp wasm2lean/*.lean "$work/shared"
compile "$work/shared" Cases Leaf Varints VarintInput
rm "$work"/shared/*.log

# All at once, in one run of Lean.
jobs=()
for leaf in "${leaves[@]}"; do
	(one "$leaf") >"$work/$leaf.log" 2>&1 &
	jobs+=($!)
done
failed=0
for at in "${!leaves[@]}"; do
	status=0
	wait "${jobs[$at]}" || status=$?
	echo "== ${leaves[$at]}"
	cat "$work/${leaves[$at]}.log"
	if [ $status != 0 ]; then
		echo "error: ${leaves[$at]} failed" >&2
		failed=1
	fi
done
exit $failed
