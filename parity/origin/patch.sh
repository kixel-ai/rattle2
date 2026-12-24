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
	printf '\npub mod parity {\n\tpub use crate::model::{front_parity as front, origin_parity as origin};\n}\n' >>"$crate/src/lib.rs"
	replace $front $'pub(super) struct Front {\n' $'pub(super) struct Front {\n\ttwin: lockstep::Twin,\n'
	replace $front $'\t\tSelf {\n\t\t\tserving: None,\n' $'\t\tSelf {\n\t\t\ttwin: Default::default(),\n\t\t\tserving: None,\n'
	# `lockstep.rs` has this name, and calls both.
	replace $front $'\n\tpub(super) fn step(&mut self, event: Event)' $'\n\tfn step_alone(&mut self, event: Event)'
	# In these three places, the port deals otherwise with a source that a track has left or that has ended.
	replace $front $'track.state = TrackState::Idle;\n\t\tmatch result {\n\t\t\tOk(()) => {' $'track.state = TrackState::Idle;\n\t\ttrack.draining = track.draining.filter(|it| *it != source);\n\t\tmatch result {\n\t\t\tOk(()) => {'
	replace $front $'!serving_closing =>\n\t\t\t{\n\t\t\t\ttrack.state = TrackState::Querying { source };' $'!serving_closing =>\n\t\t\t{\n\t\t\t\ttrack.detour = None;\n\t\t\t\ttrack.state = TrackState::Querying { source };'
	replace $front $'track.lost.get_or_insert_with(|| refusal.error().clone());\n\t\t\treturn;' $'track.lost.get_or_insert_with(|| refusal.error().clone());\n\t\t\tif !serving {\n\t\t\t\tself.fail_over(name, actions);\n\t\t\t}\n\t\t\treturn;'
	origin=src/model/origin.rs
	printf '\n#[path = "%s"]\npub mod table_twin;\n' "$PWD/parity/origin/moq-net/table.rs" >>"$crate/$origin"
	printf '\n#[path = "%s"]\npub mod scripts;\n' "$PWD/parity/origin/moq-net/origin.rs" >>"$crate/$origin"
	printf '\npub mod origin_parity {\n\tpub use super::origin_impl::scripts::*;\n}\n' >>"$crate/src/model/mod.rs"
	replace $origin $'struct RouteTable {\n' $'struct RouteTable {\n\ttwin: table_twin::Twin,\n'
	# `table.rs` has these names, and asks both.
	for name in best_of ranked covers absent; do
		replace $origin $'\n\tfn '"$name(" $'\n\tfn '"${name}_alone("
	done
	replace $origin $'\n\tfn best_route(\n\t\t&self,\n\t\tpath: &Path,\n\t\thorizon: Horizon,\n\t\texcluded: &HashSet<u64>,\n\t\tonly: impl Fn(&RouteEntry) -> bool,\n\t) -> Option<&RouteEntry> {\n\t\tlet own' $'\n\tfn best_route_alone(\n\t\t&self,\n\t\tpath: &Path,\n\t\thorizon: Horizon,\n\t\texcluded: &HashSet<u64>,\n\t\tonly: impl Fn(&RouteEntry) -> bool,\n\t) -> Option<&RouteEntry> {\n\t\tlet own'
	# It hears of each change.
	replace $origin $'shared.reannounced(prefix, &route.hops);\n\t\t\tlet id' $'shared.routes.twin.pause();\n\t\t\tshared.reannounced(prefix, &route.hops);\n\t\t\tlet id'
	replace $origin $'shared.sync_changed(prefix, Gone::End, Changed::Added(id));' $'shared.routes.announced(prefix, id);\n\t\t\tshared.sync_changed(prefix, Gone::End, Changed::Added(id));'
	replace $origin $'shared.reannounced(prefix, &route.hops);\n\t\t\tlet stale' $'shared.routes.twin.pause();\n\t\t\tshared.reannounced(prefix, &route.hops);\n\t\t\tlet stale'
	replace $origin $'shared.sync_route(prefix, Gone::End);\n\t\t\tshared.prune_withdrawn(prefix);' $'shared.routes.updated(prefix, *id);\n\t\t\tshared.sync_route(prefix, Gone::End);\n\t\t\tshared.prune_withdrawn(prefix);'
	replace $origin $'if withdrawn == Some(true) {\n' $'if withdrawn == Some(true) {\n\t\t\t\tshared.routes.withdrew(prefix, *id);\n'
	replace $origin $'servers.extend(entry.server.clone());' $'shared.routes.twin.pause();\n\t\t\tservers.extend(entry.server.clone());'
	replace $origin $'shared.sync_changed(&entry.prefix, gone, changed);' $'shared.routes.retracted(&entry, how);\n\t\t\tshared.sync_changed(&entry.prefix, gone, changed);'
	replace $origin $'let epoch = (self.routes.node(path)' $'self.routes.demotes(path, &silent, &live);\n\t\tlet epoch = (self.routes.node(path)'
	echo "$patched" >"$moq/.git/patched"
fi
