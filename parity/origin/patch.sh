#!/usr/bin/env bash
# Adds our `moq-net` folder to the crate of that name of the moq that `rattle/moq_origin` and what it stands on port, since its origin is
# private, and has each event of a front, and each change and question of an origin, go to the port too. `snek` gets that moq into `.tmp/origin`.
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
	printf '\npub mod parity {\n\tpub use crate::model::{front_parity as front, origin_parity as origin, resume_parity as resume};\n}\n' >>"$crate/src/lib.rs"
	printf '\n#[path = "%s"]\npub mod real;\n' "$PWD/parity/origin/moq-net/resume.rs" >>"$crate/src/model/resume.rs"
	printf '\npub use resume::real as resume_parity;\n' >>"$crate/src/model/mod.rs"
	# moq has these for its own tests only.
	gate='#[cfg(any(test, feature = "_fuzz"))]'
	replace src/model/track.rs "$gate"$'\nimpl Info {' 'impl Info {'
	for of in "&self) -> Consumer {"$'\n\t\tConsumer' "&self) -> Consumer {"$'\n\t\tself.request'; do
		replace src/model/track/routed.rs "$gate"$'\n\tpub(crate) fn consume('"$of" 'pub(crate) fn consume('"$of"
	done
	replace $front $'pub(super) struct Front {\n' $'pub(super) struct Front {\n\ttwin: lockstep::Twin,\n'
	replace $front $'\t\tSelf {\n\t\t\tserving: None,\n' $'\t\tSelf {\n\t\t\ttwin: Default::default(),\n\t\t\tserving: None,\n'
	# `lockstep.rs` has this name, and calls both.
	replace $front $'\n\tpub(super) fn step(&mut self, event: Event)' $'\n\tfn step_alone(&mut self, event: Event)'
	# In these three places, the port deals otherwise with a source that a track has left or that has ended.
	replace $front $'track.state = TrackState::Idle;\n\t\tmatch result {\n\t\t\tOk(()) => {' $'track.state = TrackState::Idle;\n\t\ttrack.draining = track.draining.filter(|it| *it != source);\n\t\tmatch result {\n\t\t\tOk(()) => {'
	replace $front $'!serving_closing =>\n\t\t\t{\n\t\t\t\ttrack.state = TrackState::Querying { source };' $'!serving_closing =>\n\t\t\t{\n\t\t\t\ttrack.detour = None;\n\t\t\t\ttrack.state = TrackState::Querying { source };'
	replace $front $'track.lost.get_or_insert_with(|| refusal.error().clone());\n\t\t\treturn;' $'track.lost.get_or_insert_with(|| refusal.error().clone());\n\t\t\tif !serving {\n\t\t\t\tself.fail_over(name, actions);\n\t\t\t}\n\t\t\treturn;'
	origin=src/model/origin.rs
	for name in table:table_twin fronts:fronts_twin origin:scripts; do
		printf '\n#[path = "%s"]\npub mod %s;\n' "$PWD/parity/origin/moq-net/${name%:*}.rs" "${name#*:}" >>"$crate/$origin"
	done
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
	replace $origin $'self.alternates.0 = routes.clone();\n' $'self.alternates.0 = routes.clone();\n\t\t\t\t\tself.heard_there();\n'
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
	# What a standby and a judge see goes to the port too, and a script can make it up.
	standby=src/model/standby.rs
	printf '\n#[path = "%s"]\npub mod lag_twin;\n' "$PWD/parity/origin/moq-net/standby.rs" >>"$crate/$standby"
	printf '\npub(super) use consumer::{Debt, DebtOf};\n' >>"$crate/src/model/track.rs"
	replace $standby $'\t/// It ended, failed, or never opened: it reports nothing more.\n\tOver,\n' $'\t/// It ended, failed, or never opened: it reports nothing more.\n\tOver,\n\tMadeUp { of: u64, is_reading: bool },\n'
	replace $standby $'\t\tmatch meta {\n\t\t\tOk(Some(meta))' $'\t\tif let Some(of) = lag_twin::OPENS.take() {\n\t\t\treturn Self::MadeUp { of, is_reading: false };\n\t\t}\n\t\tmatch meta {\n\t\t\tOk(Some(meta))'
	replace $standby 'matches!(self, Self::Reading { .. })' 'matches!(self, Self::Reading { .. } | Self::MadeUp { is_reading: true, .. })'
	replace $standby 'Self::Over => Ok(())' 'Self::Over | Self::MadeUp { .. } => Ok(())'
	replace $standby $'\t\tif let Self::Subscribing(subscribing) = self {' $'\t\tif let Self::MadeUp { of, is_reading } = self {\n\t\t\tif lag_twin::read(*of, is_reading, &mut report) {\n\t\t\t\t*self = Self::Over;\n\t\t\t}\n\t\t\treturn;\n\t\t}\n\t\tif let Self::Subscribing(subscribing) = self {'
	replace $standby $'struct Evidence {\n' $'struct Evidence {\n\ttwin: lag_twin::Twin,\n'
	replace $standby $'evidence: Evidence {\n' $'evidence: Evidence {\n\t\t\t\ttwin: lag_twin::Twin::new(budget, patience, now),\n'
	for name in report settle; do
		replace $standby $'\n\tfn '"$name(&mut" $'\n\tfn '"${name}_alone(&mut"
	done
	replace $standby 'copy.debts(&kio::Waiter::noop(), ' 'lag_twin::debts(copy, &kio::Waiter::noop(), '
	replace $standby 'copy.debts(waiter, ' 'lag_twin::debts(copy, waiter, '
	replace $standby 'copy.progress(waiter)' 'lag_twin::progress(copy, waiter)'
	replace $standby $'\t\t\tself.accepted = Some(now);\n' $'\t\t\tself.accepted = Some(now);\n\t\t\tself.evidence.twin.accept(now);\n'
	replace $standby $'\t\t\t// A delivery, of a reported frame' $'\t\t\tlet ours = (self.evidence.twin).look(self.evidence.budget, seen.0, self.feed.is_over(), settle, now);\n\t\t\t// A delivery, of a reported frame'
	replace $standby 'return Poll::Ready(Verdict::Lagged);' $'lag_twin::same(ours, ::port::Look::Lagged);\n\t\t\t\treturn Poll::Ready(Verdict::Lagged);'
	replace $standby 'return Poll::Ready(Verdict::Quiet);' $'lag_twin::same(ours, ::port::Look::Quiet);\n\t\t\t\treturn Poll::Ready(Verdict::Quiet);'
	replace $standby 'self.deadline.set(Some(lag.map_or(quiet, |lag| lag.min(quiet))));' $'let until = lag.map_or(quiet, |lag| lag.min(quiet));\n\t\t\tlag_twin::same(ours, ::port::Look::Until(lag_twin::time(until)));\n\t\t\tself.deadline.set(Some(until));'
	rival=src/model/rival.rs
	printf '\n#[path = "%s"]\npub mod tour_twin;\n' "$PWD/parity/origin/moq-net/rival.rs" >>"$crate/$rival"
	replace $rival $'pub(super) struct Examined {\n' $'pub(super) struct Examined {\n\ttwin: tour_twin::Twin,\n'
	replace $rival $'\t\t\tgeneration,\n\t\t\tstate: Examining::Fresh,\n' $'\t\t\ttwin: tour_twin::Twin::new(generation),\n\t\t\tgeneration,\n\t\t\tstate: Examining::Fresh,\n'
	replace $rival $'\n\tpub(super) fn step(' $'\n\tfn step_alone('
	printf '\n#[path = "%s"]\npub mod judge_twin;\n' "$PWD/parity/origin/moq-net/judges.rs" >>"$crate/$origin"
	replace $origin $'struct JudgeTask {\n' $'struct JudgeTask {\n\ttwin: judge_twin::Twin,\n'
	replace $origin $'let task = JudgeTask {\n' $'let task = JudgeTask {\n\t\t\t\t\ttwin: Default::default(),\n'
	replace $origin $'struct Judge<\'a> {\n' $'struct Judge<\'a> {\n\ttwin: &\'a mut judge_twin::Twin,\n'
	replace $origin $'let mut judge = Judge {\n' $'let mut judge = Judge {\n\t\t\t\t\t\ttwin: &mut self.twin,\n'
	replace $origin $'\n\tfn select(&mut self) {' $'\n\tfn select_alone(&mut self) {'
	# The port sees by itself that other routes are wanted now.
	replace $origin $'self.horizons = horizons;\n\t\t\t\tself.select();' $'self.horizons = horizons;\n\t\t\t\tself.select_alone();'
	replace $origin $'\n\tfn rival_stale(' $'\n\tfn rival_stale_alone('
	replace $origin 'probe.weak.poll_budget(waiter)' 'judge_twin::budget(probe, waiter)'
	replace $origin $'\t\t\t\t\tself.quiet.set(None);\n' $'\t\t\t\t\tself.quiet.set(None);\n\t\t\t\t\tlet of = (&self.path, &self.identity);\n\t\t\t\t\tjudge_twin::nothing(&mut self.twin, &self.shared.read(), of, &active, self.timers.now());\n'
	replace $origin 'matches!(rival.reach, RivalReach::Idle) => Judged::Ask(rival.route)' $'matches!(rival.reach, RivalReach::Idle) => {\n\t\t\t\t\tself.twin.begin(&active);\n\t\t\t\t\tJudged::Ask(rival.route)\n\t\t\t\t}'
	replace $origin $'\t\tlet widest = (active.iter())\n' $'\t\tself.twin.begin(active);\n\t\tlet widest = (active.iter())\n'
	replace $origin 'let watch = rival.watches.entry(probe.id)' $'crate::model::standby::lag_twin::opens(probe.id);\n\t\t\t\t\tlet watch = rival.watches.entry(probe.id)'
	replace $origin 'match watch.poll(&mut rival.silence, *budget, now, waiter) {' $'let report = watch.poll(&mut rival.silence, *budget, now, waiter);\n\t\t\t\t\tself.twin.heard(probe.id, watch.is_heard(), &report);\n\t\t\t\t\tmatch report {'
	replace $origin 'let seen = super::rival::Seen::new(probe.copy.as_ref(), waiter);' $'let seen = judge_twin::seen(probe, waiter);\n\t\t\tself.twin.saw(probe.id, &seen);'
	replace $origin $'\t\tmatch judged {\n' $'\t\tself.judged_there(&judged);\n\t\tmatch judged {\n'
	for tabs in $'\t\t\t\t' $'\t\t\t\t\t'; do
		replace $origin $'\n'"$tabs"'rival.reach = reach;' $'\n'"$tabs"'let of = (&self.path, &self.identity);'$'\n'"$tabs"'judge_twin::answered(&mut self.twin, &self.shared.read(), of, &reach);'$'\n'"$tabs"'rival.reach = reach;'
	done
	replace $origin $'\t\t\t\tself.watch_rival(next);\n' $'\t\t\t\tself.watch_rival(next);\n\t\t\t\tself.moved_there();\n'
	replace $origin $'\t\tlet key = (self.path.clone(), self.identity.clone());\n\t\tif (table.judges' $'\t\tjudge_twin::ended(&self.twin, &table);\n\t\tlet key = (self.path.clone(), self.identity.clone());\n\t\tif (table.judges'
	# Both follow a path alike.
	follow=src/model/follow.rs
	printf '\n#[path = "%s"]\npub mod follow_twin;\n' "$PWD/parity/origin/moq-net/follow.rs" >>"$crate/$follow"
	replace $follow $'pub(crate) struct Follow {\n' $'pub(crate) struct Follow {\n\ttwin: follow_twin::Twin,\n'
	replace $follow $'\t\tSelf {\n\t\t\tannounced,\n' $'\t\tSelf {\n\t\t\ttwin: follow_twin::Twin::new(),\n\t\t\tannounced,\n'
	replace $follow 'ready!(self.announced.poll_next(waiter))' 'ready!(follow_twin::next(&mut self.announced, waiter))'
	replace $follow $'\n\tfn fold(' $'\n\tfn fold_alone('
	replace $follow $'\n\tfn settle(' $'\n\tfn settle_alone('
	replace $follow 'identity: Option<Identity>, follow: Follow) -> Self {' $'identity: Option<Identity>, mut follow: Follow) -> Self {\n\t\tfollow.twin.pin(identity.as_ref());'
	replace $follow $'\t\tif (self.handed == Handed::Initial && self.unseen)' $'\t\tself.settles_the_same();\n\t\tif (self.handed == Handed::Initial && self.unseen)'
	replace $follow $'\t\t\t// Report an end before' $'\t\t\tlet ours = self.step_there();\n\t\t\t// Report an end before'
	replace $follow $'self.handed = Handed::Nothing;\n\t\t\t\treturn Poll::Ready(Ok(None));' $'self.handed = Handed::Nothing;\n\t\t\t\tfollow_twin::same(ours, ::port::Step::TellEnd);\n\t\t\t\treturn Poll::Ready(Ok(None));'
	replace $follow $'Some(identity) => last\n\t\t\t\t\t\t.moved\n' $'Some(identity) => follow_twin::is_moved(last\n\t\t\t\t\t\t.moved\n'
	replace $follow $'\t\t\t\t\t\t})\n\t\t\t\t\t\t.poll(waiter)\n\t\t\t\t\t\t.is_ready(),' $'\t\t\t\t\t\t}), waiter),'
	replace $follow $'if !self.unseen {\n\t\t\t\treturn' $'if !self.unseen {\n\t\t\t\tfollow_twin::same(ours, ::port::Step::Wait);\n\t\t\t\treturn'
	replace $follow 'ready!(self.follow.poll_sources_synced(waiter));' $'if follow_twin::told(&self.follow, waiter).is_pending() {\n\t\t\t\t\t\tfollow_twin::same(ours, ::port::Step::Wait);\n\t\t\t\t\t\treturn Poll::Pending;\n\t\t\t\t\t}'
	replace $follow $'\t\t\tlet resolving = self\n' $'\t\t\tlet next = if self.resolving.is_some() { ::port::Step::Wait } else { ::port::Step::Ask };\n\t\t\tfollow_twin::same(ours, next);\n\t\t\tlet resolving = self\n'
	replace $follow 'ready!(kio::Task::poll(resolving, waiter))' 'ready!(follow_twin::resolved(resolving, waiter))'
	replace $follow $'\t\t\t\t\tself.last = None;\n\t\t\t\t\treturn Poll::Ready(Err(err));' $'\t\t\t\t\tself.last = None;\n\t\t\t\t\tself.answered(None, false);\n\t\t\t\t\treturn Poll::Ready(Err(err));'
	replace $follow $'last.absorbed = true;\n' $'last.absorbed = true;\n\t\t\t\tself.answered(Some(&broadcast), true);\n'
	replace $follow $'\t\t\tself.handed = Handed::Live;\n' $'\t\t\tself.handed = Handed::Live;\n\t\t\tself.answered(Some(&broadcast), false);\n'
	replace src/model/announced.rs $'\t\tlet RouteEvent { kind, announce } = event;\n\t\tmatch kind {' $'\t\tlet RouteEvent { kind, announce } = event;\n\t\tlet theirs = match kind {'
	replace src/model/announced.rs $'Some(AnnounceEvent::Absent(announce)),\n\t\t}\n' $'Some(AnnounceEvent::Absent(announce)),\n\t\t};\n\t\tlet is_there = theirs.as_ref().map(|it| matches!(it, AnnounceEvent::Present(_)));\n\t\tsuper::follow::follow_twin::is_present(kind, is_there);\n\t\ttheirs\n'
	echo "$patched" >"$moq/.git/patched"
fi
