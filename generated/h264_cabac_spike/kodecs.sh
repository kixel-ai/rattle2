#!/usr/bin/env bash
# kodecs.sh debug | release | asan
#
# Puts the translated CABAC engine into a copy of kodecs-h264, in .tmp/kodecs-cabac/, and there runs that crate's tests and its
# decoder on all 99 streams of ITU-T H.264.1, in debug, in release or with AddressSanitizer.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins kodecs.h264-decoder)
mode=${1:-}
root=$PWD
# Each mode has a copy of its own, so they can run at once.
case $mode in
debug | release | asan) copy=$root/.tmp/kodecs-cabac/$mode ;;
*)
	sed -n '2,5p' "$0" >&2
	exit 2
	;;
esac
mkdir -p "${copy%/*}"
exec 9>"$copy.lock"
flock 9

git init -q "$copy"
if ! git -C "$copy" cat-file -e "$commit^{commit}" 2>/dev/null; then
	git -C "$copy" fetch -q --depth 1 https://github.com/moq-dev/kodecs "$commit"
fi
cd "$copy"
git checkout -q --force "$commit"
mkdir -p h264_cabac_spike/src
(cd "$root" && rattle/snek.sh rs emit h264_cabac_spike --out "$copy/h264_cabac_spike/src")
python3 -I "$root/generated/h264_cabac_spike/tests/kodecs/replace.py" kodecs-h264/src/decode/cabac.rs \
	"$root/generated/h264_cabac_spike/tests/kodecs/adapter.rs"
printf '[package]\nname = "h264_cabac_spike"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n' >h264_cabac_spike/Cargo.toml
sed -i 's/^\[dependencies\]$/&\nh264_cabac_spike = { path = "..\/h264_cabac_spike" }/' kodecs-h264/Cargo.toml
nix develop --command cargo metadata --format-version 1 >/dev/null

grep '^h264-' inputs.txt | nix develop --command just fetch -
tests=(-p kodecs-h264 --lib -p kodecs-h264-harness --test conformance)
case $mode in
debug) nix develop --command cargo test --locked "${tests[@]}" ;;
release) nix develop --command cargo test --locked --release "${tests[@]}" ;;
asan)
	# It was built above, and that shell may have another Rust.
	nix develop --command "${CARGO_TARGET_DIR:-$root/target}/debug/snek" test --target asan -- test --locked "${tests[@]}"
	;;
esac
