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
patched=$(sha256sum <"$0")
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
	printf '\n#[path = "%s"]\npub mod fronts_twin;\n' "$PWD/parity/origin/moq-net/fronts.rs" >>"$crate/$origin"
	printf '\n#[path = "%s"]\npub mod scripts;\n' "$PWD/parity/origin/moq-net/origin.rs" >>"$crate/$origin"
	printf '\npub mod origin_parity {\n\tpub use super::origin_impl::scripts::*;\n}\n' >>"$crate/src/model/mod.rs"
	replace $origin $'struct RouteTable {\n' $'struct RouteTable {\n\ttwin: table_twin::Twin,\n'
	# `table.rs` has these names, and asks both.
	for name in best_of ranked covers absent; do
		replace $origin $'\n\tfn '"$name(" $'\n\tfn '"${name}_alone("
	done
	replace $origin $'\n\tfn best_route(\n\t\t&self,\n\t\tpath: &Path,\n\t\thorizon: Horizon,\n\t\texcluded: &HashSet<u64>,\n\t\tonly: impl Fn(&RouteEntry) -> bool,\n\t) -> Option<&RouteEntry> {\n\t\tlet own' $'\n\tfn best_route_alone(\n\t\t&self,\n\t\tpath: &Path,\n\t\thorizon: Horizon,\n\t\texcluded: &HashSet<u64>,\n\t\tonly: impl Fn(&RouteEntry) -> bool,\n\t) -> Option<&RouteEntry> {\n\t\tlet own'
	# The port has nothing of this rule for moving on from moq-lite-06, so our scripts turn it off.
	replace $origin $'\t\tif entry.node.is_some() || entry.link == Link::Local {\n\t\t\treturn false;\n\t\t}\n\t\tself.dominators' $'\t\tif entry.node.is_some() || entry.link == Link::Local || !table_twin::is_migrating() {\n\t\t\treturn false;\n\t\t}\n\t\tself.dominators'
	# A listing hands out what the port's does, but for one that a session starts over by hand.
	replace $origin $'struct OriginConsumerState {\n' $'struct OriginConsumerState {\n\ttwin: Option<table_twin::ListTwin>,\n'
	for name in take_prefix synced sources_synced; do
		replace $origin $'\n\tfn '"$name("$'&' $'\n\tfn '"${name}_alone("$'&'
	done
	replace $origin $'\t\tself.sources_synced() && self.owed' $'\t\tself.sources_synced_alone() && self.owed'
	replace $origin $'\t\tlet best = match presented.is_empty() {\n' $'\t\tcursor.left_where_dominated(routes, &absolute);\n\t\tlet best = match presented.is_empty() {\n'
	replace $origin $'\t\tself.ended = true;\n' $'\t\tself.ended_there();\n\t\tself.ended = true;\n'
	replace $origin $'\t\t\t\tfor cursor in cursors {\n\t\t\t\t\tlet id' $'\t\t\t\tlet is_alone = cursors.len() == 1;\n\t\t\t\tfor cursor in cursors {\n\t\t\t\t\tlet id'
	replace $origin $'\t\t\t\t\tids.push(id);' $'\t\t\t\t\ttable.listed(id, is_alone);\n\t\t\t\t\tids.push(id);'
	replace $origin $'if let Some(cursor) = state.cursors.remove(id) {\n' $'if let Some(cursor) = state.cursors.remove(id) {\n\t\t\t\tstate.unlisted(&cursor);\n'
	replace $origin $'\t\tfor id in &self.ids {\n\t\t\tlet Some(cursor) = table.cursors.get(id)' $'\t\tstate.twin = None;\n\t\tfor id in &self.ids {\n\t\t\tlet Some(cursor) = table.cursors.get(id)'
	replace $origin $'fn add_snapshot(&mut self, prefix: &Path, snapshot: SnapshotEntry) {\n' $'fn add_snapshot(&mut self, prefix: &Path, snapshot: SnapshotEntry) {\n\t\tself.awaits(prefix, &snapshot);\n'
	replace $origin $'fn remove_snapshot(&mut self, prefix: &Path, id: u64) {\n' $'fn remove_snapshot(&mut self, prefix: &Path, id: u64) {\n\t\tself.landed(id);\n'
	# A request gets the same front, and each front reads the same.
	for name in 'select(&mut self) -> Event {' 'standing(&self, route' 'stale(&self, route' 'alternate_stale(&self, route' 'ask(&self, route: u64)'; do
		replace $origin $'\n\tfn '"$name" $'\n\tfn '"${name%%(*}_alone(${name#*(}"
	done
	replace $origin $'\t\tlet miss = |state: &OriginState| {' $'\t\tlet ours = state.routes.seat(&absolute, self, identity, serving);\n\t\tlet miss = |state: &OriginState| {'
	replace $origin 'match serving && state.routes.absent(&absolute, horizon, identity) {' 'match fronts_twin::missed(&ours, serving && state.routes.absent(&absolute, horizon, identity)) {'
	replace $origin $'return kio::Pending::new(Lookup::refused());' $'fronts_twin::refused(&ours);\n\t\t\t\t\treturn kio::Pending::new(Lookup::refused());'
	replace $origin $'\t\t\tif let Some(held) = held {\n' $'\t\t\tif let Some(held) = held {\n\t\t\t\tstate.routes.shared(&ours, &front.request);\n'
	replace $origin $'\t\tstate.fronts.insert(\n\t\t\tkey,' $'\t\tstate.routes.minted(&ours, &request);\n\t\tstate.fronts.insert(\n\t\t\tkey,'
	replace $origin $'\t\t\t\tif serving != previous {\n' $'\t\t\t\tif serving != previous {\n\t\t\t\t\tself.serves_there(serving);\n'
	replace $origin $'\t\t\t\t\t\tAction::End { err } => {\n' $'\t\t\t\t\t\tAction::End { err } => {\n\t\t\t\t\t\t\tself.ended_there();\n'
	# The table hears of each change.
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
