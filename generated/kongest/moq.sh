#!/usr/bin/env bash
# moq.sh replace | lockstep  debug | release | asan | sims | cc-sim
# moq.sh count controllers | kuic | kuic-kbr
#
# Puts the translated kongest into a copy of moq, in .tmp/moq-kongest/, as moq/patch.py says, and there runs moq's own
# tests or its simulations, or counts the instructions that it and the original take.
set -euo pipefail

cd "$(dirname "$0")/../.."
root=$PWD
# rattle/kongest is this commit's.
commit=$(grep -m1 rs/kongest/src/bbr3/mod.rs rattle/moq.tsv | cut -f1)
patch=${1:-} what=${2:-}
case "$patch $what" in
"replace debug" | "replace release" | "replace asan" | "replace sims" | "replace cc-sim") ;;
"lockstep debug" | "lockstep release" | "lockstep asan" | "lockstep sims" | "lockstep cc-sim") ;;
"count controllers" | "count kuic" | "count kuic-kbr") ;;
*)
	sed -n '2,6p' generated/kongest/moq.sh >&2
	exit 2
	;;
esac
# Each has a copy of its own, so they can run at once.
copy=$root/.tmp/moq-kongest/$patch-$what
mkdir -p "${copy%/*}"
exec 9>"$copy.lock"
flock 9
git init -q "$copy"
if ! git -C "$copy" cat-file -e "$commit^{commit}" 2>/dev/null; then
	git -C "$copy" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
fi
cd "$copy"
git checkout -q --force "$commit"
git clean -fdq rs bench

cc_sim() { nix develop --command cargo run --release --locked --manifest-path bench/cc-sim/Cargo.toml; }
apply() { python3 -I "$root/generated/kongest/moq/patch.py" "$1" .; }

tests=(-p kongest -p kuic --features "kongest/lab,kuic/lab" --tests)
case $what in
debug | release)
	apply "$patch"
	profile=dev
	if [ "$what" = release ]; then
		profile=release
	else
		tests+=(-p moq-tokio -p moq-uring)
	fi
	nix develop --command bash sh/rs/nextest.sh cargo nextest run --locked --no-fail-fast --cargo-profile "$profile" "${tests[@]}"
	;;
asan)
	apply "$patch"
	# These leak in the original too.
	leaks='package(kuic) & test(/^crypto::(provider|rustls)::tests::(hmac_matches_rind|configs_probe_once_off_the_handshake|multipath_needs_every_suite_per_path|path_zero_seals_as_before|refused_seal_panics|seals_and_opens_on_path_3)$|^tests::provider::endpoint_needs_the_initial_suite$/)'
	# Here, as that shell may have another Rust.
	(cd "$root" && cargo build -q -p snek)
	nix develop --command "${CARGO_TARGET_DIR:-$root/target}/debug/snek" test --target asan -- nextest run --locked --no-fail-fast -E "not ($leaks)" "${tests[@]}"
	;;
sims)
	apply "$patch"
	nix develop --command just rs quic-sim
	;;
cc-sim)
	cc_sim >"$copy.expected"
	apply "$patch"
	cc_sim >"$copy.scorecard"
	cmp "$copy.expected" "$copy.scorecard"
	echo "cc-sim: the scorecard is the original's"
	;;
controllers | kuic | kuic-kbr)
	cp "$root/generated/kongest/moq/congestion.rs" rs/kuic/benches/
	printf '\n[[bench]]\nname = "congestion"\nharness = false\n' >"$copy.bench"
	sed -i "/^# Kani builds/{
		r $copy.bench
		N
	}" rs/kuic/Cargo.toml
	targets=(--bench congestion)
	if [ "$what" != controllers ]; then
		targets=(--features _fuzz --bench endpoint --bench receive --bench streams --bench sent_packets)
	fi
	only=()
	if [ "$what" = kuic-kbr ]; then
		# Some of them can't end with a window that fills.
		printf 'rs/kuic/benches/%s\n' 'endpoint.rs::endpoint_tls::one_rtt' \
			'receive.rs::receive_lease_counted[read/streams_1/packets_2]' \
			'receive.rs::receive_lease_counted[read/streams_16/packets_16]' \
			'receive.rs::receive_loss[streams_256/packets_16]' 'receive.rs::receive_reset[streams_1024/bytes_16384]' \
			'streams.rs::send_write_counted[streams_1/bytes_16384]' 'streams.rs::send_priority[streams_256/priorities_8]' \
			'streams.rs::send_write_size[streams_64/bytes_1024]' >"$copy.benchmarks"
		only=(--benchmarks "$copy.benchmarks")
		# kuic's benchmarks have a controller that does nothing. Only a probe needs that one.
		sed -i 's/^\ttransport.congestion = Arc::new(Unlimited { probe });$/\tif probe { transport.congestion = Arc::new(Unlimited { probe }); }/' rs/kuic/benches/common/mod.rs
		if git diff --quiet rs/kuic/benches/common/mod.rs; then exit 1; fi
	fi
	# `swole` compares commits. These stay in the copy.
	save() { git add -A && git -c user.name=rattle2 -c user.email=rattle2@localhost commit -q --no-verify -m "$1"; }
	save "Add benchmarks"
	base=$(git rev-parse HEAD)
	apply replace
	save "Use the translated kongest"
	nix run .#swole -- sim "$base" "${only[@]}" --all-details --report "$copy.json" -- -p kuic "${targets[@]}"
	;;
esac
