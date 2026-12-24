#!/usr/bin/env bash
# fetch.sh [lockstep]
#
# Fetches the moq that `rattle/moq_webrtc` ports into `.tmp`, and adds our `moq-webrtc` folder to its crate of that name, so that
# our scripts can call what is private to it. With `lockstep`, adds that folder instead, and the crate runs the port beside its
# own code.
set -euo pipefail

cd "$(dirname "$0")/../.."
mode=${1:-moq-webrtc}
commit=$(rattle/snek.sh pins moq.webrtc)
moq=.tmp/webrtc/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq" .tmp/webrtc/patched
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
src=$moq/rs/moq-webrtc/src
replace() {
	if ! perl -0ne 'BEGIN { $from = shift } exit !/\Q$from\E/' -- "$2" "$src/$1"; then
		echo "$1 has no \`$2\`" >&2
		exit 1
	fi
	perl -0pi -e 'BEGIN { ($from, $to) = splice @ARGV, 0, 2 } s/\Q$from\E/$to/' -- "$2" "$3" "$src/$1"
}
# Inside the module whose private items it calls.
add() {
	printf '\n#[path = "%s"]\npub(crate) mod open;\n' "$PWD/parity/webrtc/$mode/$2.rs" >>"$src/$1"
}
# The scripts, and what they call.
scripts() {
	add rate/egress.rs rate
	add codec/mod.rs codec
	replace rate.rs 'mod egress;' 'pub(crate) mod egress;'
	cat >>"$src/lib.rs" <<-RUST

		mod api {
			pub(crate) use crate::codec::open::*;
			pub(crate) use crate::ice::agent::open::*;
			pub(crate) use crate::ice::answer::open::*;
			pub(crate) use crate::rate::egress::open::*;
			pub(crate) use crate::sdp::open::*;
			pub(crate) use crate::server::mux::open::*;
		}
		#[path = "$PWD/rattle/moq_webrtc/src/cases.rt"]
		#[allow(missing_docs, unused_labels, clippy::all)]
		pub mod open;
	RUST
}
# The port in each place that has its part of the code. A function that keeps its name calls both.
lockstep() {
	local port="moq_webrtc_port = { package = \"moq_webrtc\", path = \"$PWD/generated/moq_webrtc\" }"
	replace ../Cargo.toml $'[dependencies]\n' "[dependencies]"$'\n'"$port"$'\n'
	replace server/mux.rs $'\tclosed: bool,\n}' $'\tclosed: bool,\n\ttwin: open::Twin,\n}'
	replace server/mux.rs $'\t\t\tclosed: false,\n' $'\t\t\tclosed: false,\n\t\t\ttwin: Default::default(),\n'
	replace server/mux.rs 'self.closed = true;' 'self.closed = true; self.twin.shut();'
	replace server/mux.rs $'sender: mpsc::Sender<Packet>) {\n' $'sender: mpsc::Sender<Packet>) {\n\t\tself.twin.register(creds);\n'
	replace server/mux.rs 'fn route(&mut self' 'fn route_alone(&mut self'
	replace server/mux.rs $'\t\tfor addr in session.addrs {\n\t\t\tregistry.release(&session.entry, addr);\n\t\t}\n' $'\t\tfor addr in session.addrs {\n\t\t\tregistry.release(&session.entry, addr);\n\t\t}\n\t\tregistry.twin.end(&self.ufrag);\n\t\tregistry.same();\n'
	replace server/mux.rs $'\t\t\t\tregistry.forget(&holder.ufrag, src);\n\t\t\t}\n\t\t}\n' $'\t\t\t\tregistry.forget(&holder.ufrag, src);\n\t\t\t}\n\t\t}\n\t\tregistry.confirmed(&self.ufrag, src);\n'
	replace ice/agent.rs 'driver: Driver<Event>,' 'driver: open::Both,'
	replace ice/agent.rs 'driver: Driver::new(now, socket' 'driver: open::Both::new(now, socket'
	replace ice/agent.rs 'self.driver.events.pop_front()' 'self.driver.queued()'
	replace ice/agent.rs 'self.driver.events.push_back(event)' 'self.driver.push(event)'
	replace ice/agent.rs 'self.driver.timeout = Instant::from_std(timeout);' 'self.driver.set_timeout(Instant::from_std(timeout));'
	replace ice/agent.rs $'Err(err) => return self.driver.fail(Error::output(err, &self.driver.phase)),' $'Err(err) => {\n\t\t\t\t\tlet err = Error::output(err, &self.driver.phase);\n\t\t\t\t\treturn self.driver.fail(err);\n\t\t\t\t}'
	replace ice/agent.rs $'let answer = super::answer::Unmapped::parse(data)?;\n\t\tlet hmac = rind_str0m::default_provider().sha1_hmac_provider;' $'let hmac = rind_str0m::default_provider().sha1_hmac_provider;\n\t\tlet answer = super::answer::Unmapped::parse(data);\n\t\tsuper::answer::open::same(data, answer.as_ref(), password, hmac);\n\t\tlet answer = answer?;'
	replace ice/agent/test.rs $'agent.driver.phase = Phase::Establishing {\n\t\tstarted: held,\n\t\tclosing: false,\n\t\tanswered: None,\n\t};' 'agent.driver.start(held);'
	replace ice/agent/test.rs $'agent.driver.phase = Phase::Establishing {\n\t\tstarted: Instant::now().checked_sub(ESTABLISH_TIMEOUT).unwrap(),\n\t\tclosing: false,\n\t\tanswered: None,\n\t};' 'agent.driver.start(Instant::now().checked_sub(ESTABLISH_TIMEOUT).unwrap());'
	replace sdp.rs 'fn whole(' 'fn whole_alone('
	replace sdp.rs 'fn render(' 'fn render_alone('
	replace sdp.rs 'pub fn cap_answer(' 'pub fn cap_answer_alone('
	replace sdp.rs 'pub fn parse_offer(' 'pub fn parse_offer_alone('
	printf 'pub(crate) use open::{cap_answer, parse_offer};\nuse open::{render, whole};\n' >>"$src/sdp.rs"
}
patched="$mode $(sha256sum "$0")"
if [ "$(cat .tmp/webrtc/patched 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	add server/mux.rs mux
	add ice/agent.rs driver
	add ice/answer.rs answer
	add sdp.rs sdp
	replace server/mod.rs $'\nmod mux;' $'\npub(crate) mod mux;'
	replace ice/mod.rs $'\nmod agent;\nmod answer;' $'\npub(crate) mod agent;\npub(crate) mod answer;'
	# The text that str0m parses, and an answer that is a text already.
	replace sdp.rs $'\tlet read =\n\t\tstr0m::change::SdpOffer::from_sdp_string(&format!("{text}\\r\\n{READ_TO_END}")).map_err(|err| err.to_string())?;' $'\tformat!("{text}\\r\\n{READ_TO_END}")\n}\n\npub(crate) fn read_whole(sdp: &str, sections: usize) -> std::result::Result<str0m::change::SdpOffer, String> {\n\tlet read = str0m::change::SdpOffer::from_sdp_string(&whole(sdp)).map_err(|err| err.to_string())?;'
	replace sdp.rs 'pub(crate) fn read_whole(sdp: &str, sections: usize) -> std::result::Result<str0m::change::SdpOffer, String> {
	let mut text' 'pub(crate) fn whole(sdp: &str) -> String {
	let mut text'
	replace sdp.rs 'pub fn render_answer(answer: &str0m::change::SdpAnswer, refused: &Refused) -> String {' $'pub fn render_answer(answer: &str0m::change::SdpAnswer, refused: &Refused) -> String {\n\trender(&answer.to_sdp_string(), refused)\n}\n\npub(crate) fn render(answer: &str, refused: &Refused) -> String {'
	replace sdp.rs $'\tlet answer = answer\n\t\t.to_sdp_string()\n' $'\tlet answer = answer\n'
	if [ "$mode" = lockstep ]; then
		lockstep
	else
		scripts
	fi
	echo "$patched" >.tmp/webrtc/patched
fi
