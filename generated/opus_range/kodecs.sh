#!/usr/bin/env bash
# kodecs.sh debug | release | asan | sim
#
# Puts the translated range decoder into a copy of kodecs-opus, in .tmp/kodecs-range/, and there runs its tests, in debug, in
# release or with AddressSanitizer, or counts the instructions of its decoder beside the original's by `swole`.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins kodecs.syntax)
mode=${1:-}
root=$PWD
# Each mode has a copy of its own, so they can run at once.
case $mode in
debug | release | asan | sim) copy=$root/.tmp/kodecs-range/$mode ;;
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
mkdir -p opus_range/src
(cd "$root" && rattle/snek.sh rs emit opus_range --out "$copy/opus_range/src")
cp "$root/generated/opus_range/tests/kodecs/adapter.rs" kodecs-opus/src/safe/range/decoder.rs
printf '[package]\nname = "opus_range"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n' >opus_range/Cargo.toml
sed -i 's/^\[dependencies\]$/&\nopus_range = { path = "..\/opus_range" }/' kodecs-opus/Cargo.toml
nix develop --command cargo metadata --format-version 1 >/dev/null
# `swole` compares commits. This one stays in the copy.
git add -A
git -c user.name=rattle2 -c user.email=rattle2@localhost commit -q --no-verify -m "Use the translated range decoder"

case $mode in
debug | release)
	nix develop --command just fetch-tests
	profile=dev
	if [ "$mode" = release ]; then profile=release; fi
	nix develop --command cargo test --locked --profile "$profile" -p kodecs-opus -p kodecs-opus-harness
	;;
asan)
	nix develop --command just fetch-tests
	# It was built above, and that shell may have another Rust.
	nix develop --command "${CARGO_TARGET_DIR:-$root/target}/debug/snek" test --target asan -- test --locked -p kodecs-opus -p kodecs-opus-harness --tests
	;;
sim)
	printf 'kodecs-opus-harness/benches/opus.rs::%s\n' 'decode[kodecs-opus/celt-fb-stereo]' \
		'decode[kodecs-opus/silk-wb]' 'decode[kodecs-opus/hybrid-fb]' \
		'decode[kodecs-opus/celt-fb-stereo/loss]' >"$copy.benchmarks"
	nix develop .#bench --command swole sim "$commit" --benchmarks "$copy.benchmarks" -- \
		-p kodecs-opus -p kodecs-opus-harness --bench opus
	;;
esac
