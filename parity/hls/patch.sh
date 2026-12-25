#!/usr/bin/env bash
# Adds our folders to the `moq-hls` that `rattle/hls_export` ports: `moq-hls`, so that our scripts can move what is private to it,
# and for its own tests `lockstep`, which has the port do and say the same. `snek` gets that moq into `.tmp/hls`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/hls/moq
hls=$moq/rs/moq-hls
# Everything between the crate and ours, from its `src`, and one more for each folder below.
up=../../../../../../parity/hls
replace() {
	if ! perl -0ne 'BEGIN { $from = shift } exit !/\Q$from\E/' -- "$2" "$hls/$1"; then
		echo "$1 has no \`$2\`" >&2
		exit 1
	fi
	perl -0pi -e 'BEGIN { ($from, $to) = splice @ARGV, 0, 2 } s/\Q$from\E/$to/' -- "$2" "$3" "$hls/$1"
}
# Has a line see what a function returns, as `result`. It takes the file, the signature up to the name, the name, the rest up to the
# brace, the arguments and the line.
watch() {
	local await='' async=''
	if [[ $2 == *async* ]]; then
		await=.await async='async '
	fi
	replace "$1" "$2$3$4" "$2$3$4"$'\n\t\tlet result = self.'"$3_alone($5)$await"$';\n\t\t#[cfg(test)]\n\t\t'"$6"$'\n\t\tresult\n\t}\n\n\t'"${async}fn $3_alone$4"
}
# What moq-hls gets wrong, and the port doesn't: it hides the open segment if the one before covers it, but only compares the two
# times if they have the same scale, and with the segment's line instead of its first group. The README says so.
#
# It also says `EXT-X-ENDLIST` too early: if the catalog drops a rendition whose track it has just replaced, the older track may still
# list a segment, but players never load that playlist again.
mistakes() {
	replace src/export/rendition.rs $'\t\t\tif poll_retired(&self.claim, waiter).is_ready() {\n' $'\t\t\tif poll_retired(&self.claim, waiter).is_ready() {\n\t\t\t\tif let Some(previous) = self.rendition.upgrade().and_then(|it| it.unlisted()) {\n\t\t\t\t\tready!(previous.live.poll_closed(waiter));\n\t\t\t\t}\n'
	replace src/export/rendition.rs $'\tpub(crate) fn after(' $'\tfn unlisted(&self) -> Option<Arc<Rendition>> {\n\t\tmatch &*self.lineage_mut() {\n\t\t\tLineage::Owned(list) => list.last().cloned(),\n\t\t\tLineage::Replaced(_) => None,\n\t\t}\n\t}\n\n\tpub(crate) fn after('
	replace src/export/rendition.rs $'(claim.covered, self.grid.open_start())\n\t\t\t&& let Some(delta) = covered\n\t\t\t\t.checked_sub(start)\n\t\t\t\t.ok()\n\t\t\t\t.and_then(|timestamp| Duration::try_from(timestamp).ok())\n\t\t\t&& delta > ' $'(claim.covered, self.grid.open_pts())\n\t\t\t&& super::span(covered).saturating_sub(super::span(start)) > '
	replace src/export/grid.rs $'\t/// The groups of the open segment so far.\n' $'\tpub fn open_pts(&self) -> Option<Timestamp> {\n\t\tself.open.as_ref().map(|open| open.pts)\n\t}\n\n\t/// The groups of the open segment so far.\n'
}
# What the scripts move. A child sees what is private to its parent, so nothing of moq's own changes.
scripts() {
	for it in rendition renditions segments; do
		printf '\n#[path = "../%s/moq-hls/%s.rs"]\npub(crate) mod open;\n' "$up" "$it" >>"$hls/src/export/$it.rs"
	done
	printf '\n#[path = "../../%s/moq-hls/parts.rs"]\npub(crate) mod open;\n' "$up" >>"$hls/src/export/rendition/parts.rs"
	printf '\n#[path = "../%s/moq-hls/api.rs"]\npub(crate) mod api;\n' "$up" >>"$hls/src/export/mod.rs"
	printf '\n#[path = "../%s/moq-hls/routes.rs"]\npub(crate) mod asked;\n' "$up" >>"$hls/src/server/routes.rs"
	printf '\npub(crate) use routes::asked;\n' >>"$hls/src/server/mod.rs"
	cat >>"$hls/src/lib.rs" <<-'RUST'

		use export::api;
		#[path = "../../../../../../rattle/hls_export/src/cases.rt"]
		#[allow(missing_docs)]
		pub mod open;
	RUST
}
# The port beside its own code, only in its own tests.
lockstep() {
	local rendition=src/export/rendition.rs
	replace Cargo.toml $'[dev-dependencies]\n' $'[dev-dependencies]\nport = { package = "hls_export", path = "../../../../../generated/hls_export" }\n'
	replace $rendition $'pub struct Rendition {\n' $'pub struct Rendition {\n\t#[cfg(test)]\n\ttwin: twin::Twin,\n'
	perl -pi -e 's/^(\t+)max_age: Mutex::default\(\),$/$&\n$1#[cfg(test)]\n$1twin: Default::default(),/' "$hls/$rendition"
	replace $rendition $'\tgrid: grid::Grid,\n' $'\t#[cfg(not(test))]\n\tgrid: grid::Grid,\n\t#[cfg(test)]\n\tgrid: twin::Numbers,\n'
	replace $rendition $'\t\t\tgrid: grid::Grid::new(rendition.segment, segments::MAX_SEGMENTS),\n' $'\t\t\t#[cfg(not(test))]\n\t\t\tgrid: grid::Grid::new(rendition.segment, segments::MAX_SEGMENTS),\n\t\t\t#[cfg(test)]\n\t\t\tgrid: twin::Numbers::new(rendition.segment, segments::MAX_SEGMENTS),\n'
	replace $rendition $'\t) -> Option<Result<()>> {\n\t\tlet done = self.place(rendition, slots, read, size, ended);' $'\t) -> Option<Result<()>> {\n\t\tlet done = self.list_alone(rendition, slots, read, size, ended);\n\t\t#[cfg(test)]\n\t\tself.beside(rendition, read, size, done.is_some());\n\t\tdone\n\t}\n\n\tfn list_alone(\n\t\t&mut self,\n\t\trendition: &Weak<Rendition>,\n\t\tslots: Vec<grid::Slot>,\n\t\tread: Option<Read>,\n\t\tsize: Option<(u32, u32)>,\n\t\tended: bool,\n\t) -> Option<Result<()>> {\n\t\tlet done = self.place(rendition, slots, read, size, ended);'
	for it in $'\t\t\trendition.live.set_open(None);\n\t\t}\n\t}\n' $'\t\t} else {\n\t\t\tself.pending_gap = Some(gap);\n\t\t}\n\t}\n'; do
		replace $rendition "$it" "${it%$'\t}\n'}"$'\t\t#[cfg(test)]\n\t\tself.beside_doubt(rendition);\n\t}\n'
	done
	replace $rendition $'\t\tself.live.end();\n' $'\t\t#[cfg(test)]\n\t\tlet was_listing = self.live.lists();\n\t\tself.live.end();\n\t\t#[cfg(test)]\n\t\tself.port_ended(was_listing);\n'
	replace $rendition $'\t\tself.live.fail(err);\n' $'\t\t#[cfg(test)]\n\t\tlet why = err.clone();\n\t\tself.live.fail(err);\n\t\t#[cfg(test)]\n\t\tself.port_failed(&why);\n'
	replace $rendition $'\t\tself.live.close();\n' $'\t\tself.live.close();\n\t\t#[cfg(test)]\n\t\tself.port_closed();\n'
	replace $rendition $'\t\tself.live.cut();\n' $'\t\tself.live.cut();\n\t\t#[cfg(test)]\n\t\tself.port_cut();\n'
	replace $rendition $'\t\tself.run_mut().generation = generation;\n' $'\t\tself.run_mut().generation = generation;\n\t\t#[cfg(test)]\n\t\tself.port_label();\n'
	replace $rendition $'\t\t\tepoch: run.epoch + 1,\n\t\t};\n' $'\t\t\tepoch: run.epoch + 1,\n\t\t};\n\t\t#[cfg(test)]\n\t\t{\n\t\t\tdrop(run);\n\t\t\tself.port_restart();\n\t\t}\n'
	replace $rendition $'\t\tself.inherited(&[]);\n\t\tself\n' $'\t\tself.inherited(&[]);\n\t\t#[cfg(test)]\n\t\tself.port_after(&handoff.retired);\n\t\tself\n'
	replace $rendition $'\t\tlet lists = pending || !self.live.window().segments.is_empty();\n' $'\t\tlet lists = pending || !self.live.window().segments.is_empty();\n\t\t#[cfg(test)]\n\t\tself.port_retired();\n'
	replace $rendition $'\t\trendition.media.handle.lock().expect("media lock poisoned").capture = Capture::Idle;\n' $'\t\t#[cfg(test)]\n\t\trendition.apart("nothing read it for a while");\n\t\trendition.media.handle.lock().expect("media lock poisoned").capture = Capture::Idle;\n'
	replace $rendition $'\t\tOk(Some((super::render_media(&snapshot, &init, query), sources)))' $'\t\tlet text = super::render_media(&snapshot, &init, query);\n\t\t#[cfg(test)]\n\t\tif low_latency.is_none() {\n\t\t\tself.same_playlist(query, &text);\n\t\t}\n\t\tOk(Some((text, sources)))'
	local low_latency=$'\t\tquery: Option<&str>,\n\t\tlow_latency: Option<LowLatency>,\n\t) -> Result<Option<(String, Sources)>> {\n'
	replace $rendition $'\tpub(crate) fn render_playlist(\n\t\t&self,\n'"$low_latency" $'\tpub(crate) fn render_playlist(\n\t\t&self,\n'"$low_latency"$'\t\tlet result = self.render_alone(query, low_latency);\n\t\t#[cfg(test)]\n\t\tif let Some(low_latency) = low_latency {\n\t\t\tself.same_low_latency(query, low_latency, &result);\n\t\t}\n\t\tresult\n\t}\n\n\tfn render_alone(\n\t\t&self,\n'"$low_latency"
	replace $rendition $'\t\t*rendition.parts.write_any() = Arc::default();\n' $'\t\t*rendition.parts.write_any() = Arc::default();\n\t\t#[cfg(test)]\n\t\trendition.port_clear();\n'
	local parts=src/export/rendition/parts.rs
	replace $parts $'\t\t\t\t*published = Arc::new(next);\n\t\t\t}\n' $'\t\t\t\t*published = Arc::new(next);\n\t\t\t}\n\t\t\tdrop(published);\n\t\t\t#[cfg(test)]\n\t\t\trendition.port_parts();\n'
	watch $parts $'\tpub(crate) fn ' poll_reload '(&self, waiter: &kio::Waiter, reload: Option<(u64, Option<usize>, u64)>) -> Poll<bool> {' 'waiter, reload' 'self.same_reload(reload, &result);'
	replace $rendition $'\t\tlet (framerate, sample_rate, channel_count) = match &self.config {\n' $'\t\t#[cfg(test)]\n\t\tself.same_timeline(&segments, depth);\n\t\tlet (framerate, sample_rate, channel_count) = match &self.config {\n'
	watch $rendition $'\tpub(crate) fn ' poll_indexed '(&self, waiter: &kio::Waiter, id: &segments::Id) -> Poll<()> {' 'waiter, id' 'self.same_wait(id, &result);'
	watch $rendition $'\tpub(crate) fn ' share $'(\n\t\tself: &Arc<Self>,\n\t\tid: &segments::Id,\n\t\tlisted: bool,\n\t\tshared: bool,\n\t) -> Result<Option<segments::Parts>> {' 'id, listed, shared' 'self.same_fetch(id, listed, &result);'
	watch $rendition $'\tpub(crate) async fn ' init_with_sources '(&self, hash: &str) -> Result<Option<(Bytes, Sources)>> {' hash 'self.same_init(hash, &result);'
	replace $rendition $'\t\tself.served.fetch_max(rate, Ordering::Relaxed);\n' $'\t\t#[cfg(test)]\n\t\toffers::same_rate(bytes, duration, self.segment, rate);\n\t\tself.served.fetch_max(rate, Ordering::Relaxed);\n'
	for it in 'twin twin' 'parts beside' 'offers offers'; do
		read -r file name <<<"$it"
		printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/%s.rs"]\npub(super) mod %s;\n' "$up" "$file" "$name" >>"$hls/$rendition"
	done
	local renditions=src/export/renditions.rs
	local same=$'\t\t#[cfg(test)]\n\t\tfor rendition in &live {\n\t\t\trendition.port_same();\n\t\t}\n'
	replace $renditions $'pub(crate) struct Fanout {\n' $'pub(crate) struct Fanout {\n\t#[cfg(test)]\n\tpub(super) names: Arc<std::sync::Mutex<super::rendition::twin::Names>>,\n'
	replace $renditions $'\t\t\tfanout: Arc::new(Fanout {\n' $'\t\t\tfanout: Arc::new(Fanout {\n\t\t\t\t#[cfg(test)]\n\t\t\t\tnames: Arc::new(std::sync::Mutex::new(super::rendition::twin::Names::new())),\n'
	replace $renditions $'\t\t\tfeed.discontinuities.restart();\n' $'\t\t\tfeed.discontinuities.restart();\n\t\t\t#[cfg(test)]\n\t\t\tself.names.lock().expect("names lock poisoned").restart();\n'
	replace $renditions $'\t\t\t\trendition.label_run(generation.clone());\n\t\t\t}\n\t\t}\n\t\tdrop(feed);\n' $'\t\t\t\trendition.label_run(generation.clone());\n\t\t\t}\n\t\t}\n\t\tdrop(feed);\n'"$same"
	replace $renditions $'\t\t\trendition.cut();\n\t\t}\n\t\tdrop(feed);\n' $'\t\t\trendition.cut();\n\t\t}\n\t\tdrop(feed);\n'"$same"
	replace $renditions $'\t\t\trendition.close();\n\t\t}\n\t\tdrop(feed);\n' $'\t\t\trendition.close();\n\t\t}\n\t\tdrop(feed);\n'"$same"
	replace $renditions $'\t\tif !failed && !self.fanout.lazy {\n' $'\t\t#[cfg(test)]\n\t\t{\n\t\t\tadded.iter().for_each(Rendition::port_joined);\n\t\t\tself.fanout.names.lock().expect("names lock poisoned").forget();\n\t\t}\n\t\tif !failed && !self.fanout.lazy {\n'
	watch $renditions $'\tpub fn ' poll_ready '(&self, waiter: &kio::Waiter) -> Poll<()> {' waiter 'self.same_ready(&result);'
	watch $renditions $'\tpub(crate) fn ' poll_advertised '(&self, waiter: &kio::Waiter) -> Poll<()> {' waiter 'self.same_settled(&result);'
	watch $renditions $'\tpub fn ' listable '(&self, waiter: &kio::Waiter) -> bool {' waiter 'self.same_listable(result);'
	watch $renditions $'\tpub(crate) fn ' poll_video_init '(&self, waiter: &kio::Waiter) -> Poll<()> {' waiter 'self.same_video(&result);'
	printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/lists.rs"]\nmod lists;\n' "$up" >>"$hls/$renditions"
	local export=src/export/mod.rs
	replace $export $'\t\t\t|waiter| match renditions.iter().find(|rendition| rendition.poll_servable(waiter)) {\n\t\t\t\tSome(rendition) => rendition.poll_represented(waiter),\n\t\t\t\tNone => Poll::Ready(()),\n\t\t\t},\n' $'\t\t\t|waiter| {\n\t\t\t\tlet result = match renditions.iter().find(|rendition| rendition.poll_servable(waiter)) {\n\t\t\t\t\tSome(rendition) => rendition.poll_represented(waiter),\n\t\t\t\t\tNone => Poll::Ready(()),\n\t\t\t\t};\n\t\t\t\t#[cfg(test)]\n\t\t\t\tself.renditions.same_started(&renditions, &result);\n\t\t\t\tresult\n\t\t\t},\n'
	watch $export $'\tpub(crate) fn ' manifest_with_sources '(&self, query: Option<&str>) -> crate::Result<Option<(String, Sources)>> {' query $'match &result {\n\t\t\tErr(_) => self.renditions.same_presentation(port::Presentation::Refused),\n\t\t\tOk(None) => self.renditions.same_presentation(port::Presentation::Nothing),\n\t\t\tOk(Some(_)) => {}\n\t\t}'
	replace $export $'\t\tlet body = mpd::render_manifest(\n' $'\t\t#[cfg(test)]\n\t\tself.renditions.same_presentation(port::Presentation::Of {\n\t\t\twindow: window.as_nanos(),\n\t\t\tis_finished: finished,\n\t\t});\n\t\tlet body = mpd::render_manifest(\n'
	watch $export $'\tpub fn ' poll_advertised '(&self, waiter: &kio::Waiter) -> Poll<()> {' waiter $'if let Some(include) = &self.include {\n\t\t\tself.renditions.same_whole(include.port_counts(), &result);\n\t\t}'
	local include=src/export/include.rs
	replace $include $'struct Context {\n' $'struct Context {\n\t#[cfg(test)]\n\tbeside: std::sync::Arc<beside::Beside>,\n'
	replace $include $'\t\t\tcontext: Context {\n' $'\t\t\tcontext: Context {\n\t\t\t\t#[cfg(test)]\n\t\t\t\tbeside: beside::Beside::new(sources.named),\n'
	replace $include $'\t\tlet State { entries, settling } = &mut *state;\n' $'\t\t#[cfg(test)]\n\t\tself.context.beside.sync(&catalog.include, &state.entries);\n\t\tlet State { entries, settling } = &mut *state;\n'
	replace $include $'\t\t\tlet (current, owner) = self\n' $'\t\t\t#[cfg(test)]\n\t\t\tself.context.beside.start(id);\n\t\t\tlet (current, owner) = self\n'
	replace $include $'\t\t\tentries.insert(\n\t\t\t\tid.clone(),\n' $'\t\t\t#[cfg(test)]\n\t\t\tself.context.beside.started(&current.read(), source);\n\t\t\tentries.insert(\n\t\t\t\tid.clone(),\n'
	replace $include $'\t\tlet _ = self.context.root.close();\n' $'\t\tlet _ = self.context.root.close();\n\t\t#[cfg(test)]\n\t\tself.context.beside.end();\n'
	replace $include $'\t\tlet owner = self.spawner.spawn(FollowIdentities {\n' $'\t\tlet owner = self.spawner.spawn(FollowIdentities {\n\t\t\t#[cfg(test)]\n\t\t\tname: self.beside.starting(),\n'
	replace $include $'struct FollowIdentities {\n' $'struct FollowIdentities {\n\t#[cfg(test)]\n\tname: beside::Name,\n'
	replace $include $'\t\t\tlet next = match self.identities.poll_available(waiter) {\n' $'\t\t\tlet heard = self.identities.poll_available(waiter);\n\t\t\t#[cfg(test)]\n\t\t\tself.context.beside.hear(&self.name, &heard, || self.identities.poll_synced(waiter).is_ready());\n\t\t\tlet next = match heard {\n'
	replace $include $'\t\t\t\tPoll::Ready(Ok(Some(broadcast))) => self.context.online(broadcast),\n' $'\t\t\t\tPoll::Ready(Ok(Some(broadcast))) => {\n\t\t\t\t\t#[cfg(test)]\n\t\t\t\t\tlet is_minted = beside::is_minted(&broadcast);\n\t\t\t\t\tlet next = self.context.online(broadcast);\n\t\t\t\t\t#[cfg(test)]\n\t\t\t\t\tself.context.beside.online(&self.name, is_minted, &next);\n\t\t\t\t\tnext\n\t\t\t\t}\n'
	watch $include $'\tpub fn ' poll_advertised '(&self, waiter: &kio::Waiter, listable: bool) -> Poll<bool> {' 'waiter, listable' 'self.same_advertised(listable, &result);'
	watch $include $'\tpub(super) fn ' playlists '(&self, parent: &str, query: Option<&str>) -> Vec<(Arc<Rendition>, String, String)> {' 'parent, query' 'self.same_listed(&result);'
	watch $include $'\tpub fn ' poll_rendition $'(\n\t\t&self,\n\t\twaiter: &kio::Waiter,\n\t\tat: &super::route::Include,\n\t\tkind: Kind,\n\t\tname: &str,\n\t) -> Poll<crate::Result<Lookup>> {' 'waiter, at, kind, name' 'self.same_lookup(at, kind, name, &result);'
	printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/includes.rs"]\npub(super) mod beside;\n' "$up" >>"$hls/$include"
	replace src/export/segments.rs $'\trules.and_then(|rules| rules.parse::<u32>().ok()) == Some(super::grid::RULES)\n' $'\tlet result = rules.and_then(|rules| rules.parse::<u32>().ok()) == Some(super::grid::RULES);\n\t#[cfg(test)]\n\tsuper::text::same_rules(tag, result);\n\tresult\n'
	local routes=src/server/routes.rs
	printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/server.rs"]\npub(crate) mod players;\n' "$up" >>"$hls/$routes"
	printf '\n#[cfg(test)]\npub(crate) use routes::players::Players;\n' >>"$hls/src/server/mod.rs"
	replace $routes $'\t\tlet low_latency = hold_back.map(' $'\t\t#[cfg(test)]\n\t\t{\n\t\t\tlet all = siblings.iter().map(|it| &*it.0).chain([&*rendition]);\n\t\t\tcrate::export::text::same_hold_back(all.filter_map(|it| it.known_playlist_target()), hold_back);\n\t\t}\n\t\tlet low_latency = hold_back.map('
	replace $routes $'\t\t\t\t\t\tuse std::fmt::Write;\n' $'\t\t\t\t\t\tuse std::fmt::Write;\n\t\t\t\t\t\t#[cfg(test)]\n\t\t\t\t\t\tlet before = body.len();\n'
	replace $routes $',LAST-PART={part}"\n\t\t\t\t\t\t);\n' $',LAST-PART={part}"\n\t\t\t\t\t\t);\n\t\t\t\t\t\t#[cfg(test)]\n\t\t\t\t\t\tcrate::export::text::same_report(at.route.include.is_some(), &uri, (msn, part), &body[before..]);\n'
	replace $rendition $'\t\tsuper::master::LiveAudio {\n\t\t\tvariant' $'\t\t#[cfg(test)]\n\t\tsuper::text::same_audio_name(metadata.label.as_deref(), include, &self.name, &name);\n\t\tsuper::master::LiveAudio {\n\t\t\tvariant'
	for it in 'master render_live' 'master rendition_uri' 'master include_uri' 'mpd render_manifest'; do
		read -r file name <<<"$it"
		replace "src/export/$file.rs" "pub(crate) fn $name(" "pub(crate) fn ${name}_alone("
		printf '\n#[cfg(test)]\npub(crate) use super::text::%s;\n#[cfg(not(test))]\npub(crate) use %s_alone as %s;\n' "$name" "$name" "$name" >>"$hls/src/export/$file.rs"
	done
	for it in log text answers; do
		printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/%s.rs"]\npub(crate) mod %s;\n' "$up" "$it" "$it" >>"$hls/src/export/mod.rs"
	done
	printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/streams.rs"]\nmod streams;\n' "$up" >>"$hls/src/export/fuzz.rs"
}
patched=$(sha256sum "$0")
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	mistakes
	scripts
	lockstep
	echo "$patched" >"$moq/.git/patched"
fi
