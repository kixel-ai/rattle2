#!/usr/bin/env bash
# kodecs.sh debug | release | asan | sim | bench
#
# Puts the translated comb filter into a copy of kodecs-opus, in .tmp/kodecs-comb/, and there runs its tests, in debug, in
# release or with AddressSanitizer, or compares its speed with the original's by `swole`.
set -euo pipefail

cd "$(dirname "$0")/../.."
# tests/kodecs/comb.rs is this commit's.
commit=6fd4959dda2f60ad68ff2d06033ee9b54bdd8178
mode=${1:-}
root=$PWD
ours=$root/generated/comb
# Each mode has a copy of its own, so they can run at once.
case $mode in
debug | release | asan | sim | bench) copy=$root/.tmp/kodecs-comb/$mode ;;
*)
	sed -n '2,5p' "$ours/kodecs.sh" >&2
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
opus=kodecs-opus/src/safe/celt/comb.rs
cmp "$opus" "$ours/tests/kodecs/comb.rs"
mkdir -p comb/src
(cd "$root" && cargo run -q -p mir2rs -- "$ours/mir2rs.toml" "$copy/comb/src")
cp "$ours/tests/kodecs/adapter.rs" "$opus"
printf '[package]\nname = "comb"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n' >comb/Cargo.toml
sed -i 's/^\[dependencies\]$/&\ncomb = { path = "..\/comb" }/' kodecs-opus/Cargo.toml
nix develop --command cargo metadata --format-version 1 >/dev/null
# `swole` compares commits. This one stays in the copy.
git add -A
git -c user.name=rattle2 -c user.email=rattle2@localhost commit -q --no-verify -m "Use the translated comb filter"

case $mode in
debug | release)
	nix develop --command just fetch-tests
	profile=dev
	if [ "$mode" = release ]; then profile=release; fi
	nix develop --command cargo test --locked --profile "$profile" -p kodecs-opus -p kodecs-opus-harness
	;;
asan)
	nix develop --command just fetch-tests
	nix develop --command "$root/mir2rs/tests/asan.sh" test --locked -p kodecs-opus -p kodecs-opus-harness --tests
	;;
sim | bench)
	# The kernel filters into another slice, and a decoder in place. A whole stream changes by less than its time varies.
	echo 'kodecs-opus/benches/kernels.rs::kernel[comb_filter]' >"$copy.benchmarks"
	if [ "$mode" = sim ]; then
		printf 'kodecs-opus-harness/benches/opus.rs::%s\n' 'decode[kodecs-opus/celt-fb-stereo]' \
			'decode[kodecs-opus/celt-fb-stereo/loss]' 'encode[kodecs-opus/celt-fb-stereo]' >>"$copy.benchmarks"
	fi
	nix develop .#bench --command swole "$mode" "$commit" --benchmarks "$copy.benchmarks" -- \
		-p kodecs-opus -p kodecs-opus-harness --bench kernels --bench opus
	;;
esac
