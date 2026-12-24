#!/usr/bin/env bash
# Adds our `moq-net` folder to the crate of that name of the moq that `rattle/front_track` and `moq_front` port, since its front is
# private, and has each event of a front go to the port too. `snek` gets that moq into `.tmp/origin`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/origin/moq
crate=$moq/rs/moq-net
replace() {
	if ! perl -0ne 'BEGIN { $from = shift } exit !/\Q$from\E/' -- "$2" "$crate/$1"; then
		echo "$1 has no \`$2\`" >&2
		exit 1
	fi
	perl -0pi -e 'BEGIN { ($from, $to) = splice @ARGV, 0, 2 } s/\Q$from\E/$to/' -- "$2" "$3" "$crate/$1"
}
patched=$(sha256sum "$0")
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs Cargo.lock
	replace Cargo.toml $'\n[dependencies]\n' $'\n[dependencies]\n'"port = { package = \"moq_origin\", path = \"$PWD/generated/moq_origin\" }"$'\n'
	front=src/model/front.rs
	for name in lockstep real; do
		printf '\n#[path = "%s"]\npub mod %s;\n' "$PWD/parity/origin/moq-net/$name.rs" "$name" >>"$crate/$front"
	done
	printf '\npub use front::real as front_parity;\n' >>"$crate/src/model/mod.rs"
	printf '\npub mod parity {\n\tpub use crate::model::front_parity::*;\n}\n' >>"$crate/src/lib.rs"
	replace $front $'pub(super) struct Front {\n' $'pub(super) struct Front {\n\ttwin: lockstep::Twin,\n'
	replace $front $'\t\tSelf {\n\t\t\tserving: None,\n' $'\t\tSelf {\n\t\t\ttwin: Default::default(),\n\t\t\tserving: None,\n'
	# `lockstep.rs` has this name, and calls both.
	replace $front $'\n\tpub(super) fn step(&mut self, event: Event)' $'\n\tfn step_alone(&mut self, event: Event)'
	# The port lets go of a copy once it has ended, where moq keeps its source until the next copy.
	replace $front $'track.state = TrackState::Idle;\n\t\tmatch result {\n\t\t\tOk(()) => {' $'track.state = TrackState::Idle;\n\t\ttrack.draining = track.draining.filter(|it| *it != source);\n\t\tmatch result {\n\t\t\tOk(()) => {'
	# The port asks the serving source without the detour that the drained copy is read on.
	replace $front $'!serving_closing =>\n\t\t\t{\n\t\t\t\ttrack.state = TrackState::Querying { source };' $'!serving_closing =>\n\t\t\t{\n\t\t\t\ttrack.detour = None;\n\t\t\t\ttrack.state = TrackState::Querying { source };'
	# A closing source that no longer serves has no successor to wait for, so the port asks the one that serves.
	replace $front $'track.lost.get_or_insert_with(|| refusal.error().clone());\n\t\t\treturn;' $'track.lost.get_or_insert_with(|| refusal.error().clone());\n\t\t\tif !serving {\n\t\t\t\tself.fail_over(name, actions);\n\t\t\t}\n\t\t\treturn;'
	echo "$patched" >"$moq/.git/patched"
fi
