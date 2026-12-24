#!/usr/bin/env bash
# Adds our `moq-net` folder to the crate of that name of the moq that `rattle/moq_redial` and `moq_dialer` port, since what it calls
# is private, and has each call of moq's policy go to the port too. `snek` gets that moq into `.tmp/reconnect`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/reconnect/moq
crate=$moq/rs/moq-net
replace() {
	if ! perl -0ne 'BEGIN { $from = shift } exit !/\Q$from\E/' -- "$2" "$crate/$1"; then
		echo "$1 has no \`$2\`" >&2
		exit 1
	fi
	perl -0pi -e 'BEGIN { ($from, $to) = splice @ARGV, 0, 2 } s/\Q$from\E/$to/' -- "$2" "$3" "$crate/$1"
}
add() {
	printf '\n#[path = "%s"]\n%s;\n' "$PWD/parity/reconnect/moq-net/$1.rs" "$2" >>"$crate/src/reconnect.rs"
}
patched=$(sha256sum "$0")
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs Cargo.lock
	replace Cargo.toml $'\n[dependencies]\n' $'\n[dependencies]\n'"port = { package = \"moq_reconnect\", path = \"$PWD/generated/moq_reconnect\" }"$'\n'
	add real 'pub mod parity'
	add lockstep 'mod lockstep'
	policy=src/reconnect.rs
	replace $policy $'struct Core<A, E, S, P, D, C> {\n' $'struct Core<A, E, S, P, D, C> {\n\ttwin: lockstep::Twin,\n'
	replace $policy $'\t\t\tqueue: VecDeque::new(),\n' $'\t\t\tqueue: VecDeque::new(),\n\t\t\ttwin: Default::default(),\n'
	# `lockstep.rs` has these names, and calls both.
	replace $policy $'\n\tfn poll(&mut self, now: Instant, waiter' $'\n\tfn poll_alone(&mut self, now: Instant, waiter'
	replace $policy $'\n\tfn connected(' $'\n\tfn connected_alone('
	replace $policy $'\n\tfn failed(&mut self, now: Instant, err' $'\n\tfn failed_alone(&mut self, now: Instant, err'
	replace $policy $'\n\tfn probed(' $'\n\tfn probed_alone('
	replace $policy $'\n\tfn fallback(' $'\n\tfn fallback_alone('
	replace $policy $'\n\tfn handover(&mut self)' $'\n\tfn handover_alone(&mut self)'
	# This does the same.
	replace $policy 'self.core.fail(now, err, Verdict::Settled)' 'self.core.failed(now, err, Verdict::Settled)'
	# Both wait equally long.
	replace $policy 'delay.mul_f64(0.5 + kio::clock::rng().random::<f64>() / 2.0)' 'lockstep::probe_wait(delay, kio::clock::rng().random())'
	replace $policy 'delay.mul_f64(0.25 + kio::clock::rng().random::<f64>() * 0.75)' 'lockstep::retry_wait(delay, kio::clock::rng().random())'
	replace src/reconnect/model.rs $'fn probe_jitter(delay: Duration) -> Duration {\n\t\tdelay\n' $'fn probe_jitter(delay: Duration) -> Duration {\n\t\tlockstep::probe_wait(delay, u32::MAX)\n'
	replace src/reconnect/model.rs $'fn retry_jitter(delay: Duration) -> Duration {\n\t\tdelay\n' $'fn retry_jitter(delay: Duration) -> Duration {\n\t\tlockstep::retry_wait(delay, u32::MAX)\n'
	# What the port has to know, and nobody says.
	replace $policy $'trait Signer<A, E, P, D> {\n' $'trait Signer<A, E, P, D> {\n\tfn is_signed(&self) -> bool;\n'
	replace $policy $'for Runtime<A, E> {\n\tfn urls(' $'for Runtime<A, E> {\n\tfn is_signed(&self) -> bool {\n\t\tself.dials.is_some()\n\t}\n\tfn urls('
	replace src/reconnect/model.rs $'for World {\n\tfn urls(' $'for World {\n\tfn is_signed(&self) -> bool {\n\t\tself.mode == Mode::Dials\n\t}\n\tfn urls('
	replace src/reconnect/redirect.rs $'\nfn scheme_tier(' $'\npub(super) fn scheme_tier('
	replace src/reconnect/redirect.rs $'\nfn is_local(' $'\npub(super) fn is_local('
	cat >>"$crate/src/reconnect/redirect.rs" <<-'RUST'

		impl Redirects {
			pub(super) fn seen(&self) -> (Option<String>, u64, u64, bool) {
				(self.mark.as_ref().map(Url::to_string), self.span, self.hops, self.looped)
			}
		}
	RUST
	echo "$patched" >"$moq/.git/patched"
fi
