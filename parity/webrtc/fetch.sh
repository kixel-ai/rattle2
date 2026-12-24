#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_webrtc` ports into `.tmp`, and adds our `moq-webrtc` folder to its crate of that name, so that
# our scripts can call what is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.webrtc)
moq=.tmp/webrtc/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq" .tmp/webrtc/patched
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
patched=$(sha256sum "$0")
if [ "$(cat .tmp/webrtc/patched 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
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
		printf '\n#[path = "%s"]\npub(crate) mod open;\n' "$PWD/parity/webrtc/moq-webrtc/$2.rs" >>"$src/$1"
	}
	add server/mux.rs mux
	add ice/agent.rs driver
	add ice/answer.rs answer
	add rate/egress.rs rate
	add sdp.rs sdp
	add codec/mod.rs codec
	replace server/mod.rs $'\nmod mux;' $'\npub(crate) mod mux;'
	replace ice/mod.rs $'\nmod agent;\nmod answer;' $'\npub(crate) mod agent;\npub(crate) mod answer;'
	replace rate.rs 'mod egress;' 'pub(crate) mod egress;'
	# The text that str0m parses, and an answer that is a text already.
	replace sdp.rs $'\tlet read =\n\t\tstr0m::change::SdpOffer::from_sdp_string(&format!("{text}\\r\\n{READ_TO_END}")).map_err(|err| err.to_string())?;' $'\tformat!("{text}\\r\\n{READ_TO_END}")\n}\n\npub(crate) fn read_whole(sdp: &str, sections: usize) -> std::result::Result<str0m::change::SdpOffer, String> {\n\tlet read = str0m::change::SdpOffer::from_sdp_string(&whole(sdp)).map_err(|err| err.to_string())?;'
	replace sdp.rs 'pub(crate) fn read_whole(sdp: &str, sections: usize) -> std::result::Result<str0m::change::SdpOffer, String> {
	let mut text' 'pub(crate) fn whole(sdp: &str) -> String {
	let mut text'
	replace sdp.rs 'pub fn render_answer(answer: &str0m::change::SdpAnswer, refused: &Refused) -> String {' $'pub fn render_answer(answer: &str0m::change::SdpAnswer, refused: &Refused) -> String {\n\trender(&answer.to_sdp_string(), refused)\n}\n\npub(crate) fn render(answer: &str, refused: &Refused) -> String {'
	replace sdp.rs $'\tlet answer = answer\n\t\t.to_sdp_string()\n' $'\tlet answer = answer\n'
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
	echo "$patched" >.tmp/webrtc/patched
fi
