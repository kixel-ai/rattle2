#!/usr/bin/env bash
# Adds our `moq-net` and `kixel-net` folders to the crates of those names of the moq that `rattle/moq_wire`, `rattle/moq_route`,
# `rattle/moq_model` and `rattle/moq_track` port, so that our scripts can call what is private to them. `snek` gets that moq into
# `.tmp/wire`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/wire/moq
# The scripts of the route layer, without what Rust doesn't know. moq-net has those of `rattle/moq_wire` too.
scripts=.tmp/wire/scripts
mkdir -p "$scripts"
for script in drain hub mesh moved script show tree; do
	sed -e '/^#\[derive(Drop)\]$/d' "rattle/moq_route/src/$script.rt" >"$scripts/new"
	if [ $script = moved ]; then sed -i 's/crate::script/crate::steps/' "$scripts/new"; fi
	# So that Cargo doesn't build what hasn't changed.
	if ! cmp -s "$scripts/new" "$scripts/$script.rs"; then mv "$scripts/new" "$scripts/$script.rs"; fi
done
patched=$(sha256sum "$0")
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	net=$moq/rs/moq-net/src
	# Private to a folder.
	sed -Ei 's/^(\t*)pub\((super|in crate::ietf)\) (const )?fn /\1pub(crate) \3fn /' "$net"/ietf/{error,fetch,namespace,object,priority,token}.rs
	sed -i 's/^mod priority;/pub(crate) mod priority;/' "$net/ietf/mod.rs"
	# Private to a file.
	sed -i 's/^const RUN_OVERHEAD/pub(super) &/' "$net/model/skips.rs"
	sed -i 's/^fn offset/pub(super) &/' "$net/model/clock.rs"
	sed -i 's/^\tfn new(widest/\tpub(in crate::model) fn new(widest/' "$net/model/subscription/window.rs"
	# Of a hash that a script picks, and not only of the clock's.
	sed -i 's/Duration::from_millis(1 + hasher.finish() % 69_419)/jitter(hasher.finish())/' "$net/model/clock.rs"
	cat >>"$net/model/clock.rs" <<-'RUST'

		pub(super) fn jitter(hash: u64) -> Duration {
			Duration::from_millis(1 + hash % 69_419)
		}
	RUST
	# Reports that go to a script, and not to a track's budget.
	perl -0pi -e 's/(fn update\(&self, change: impl FnOnce\(&mut Window\)\) \{\n)/$1\t\tif self.probe {\n\t\t\treturn probe::update(change);\n\t\t}\n/; s/(\/\/\/ A reader took a frame the group still holds.\n\tpub\(super\) fn took\(&self\) \{\n)/$1\t\tif self.probe {\n\t\t\treturn probe::took();\n\t\t}\n/; s/(pub\(super\) struct Report \{\n)/$1\tprobe: bool,\n/; s/\bReport \{ (?=track|footprint)/Report { probe: false, /g; s/(\bReport \{\n)(\t+)(track|footprint)(:|,)(?! Arc<)/$1$2probe: false,\n$2$3$4/g' "$net/model/cache.rs"
	cat >>"$net/model/cache.rs" <<-'RUST'

		#[path = "../../../../../../../parity/wire/moq-net/probe.rs"]
		pub(super) mod probe;
	RUST
	# A smaller head, so that a script needn't write megabytes.
	sed -i 's/^pub(super) const WARM: u64 = 1024 \* 1024;/pub(super) const WARM: u64 = 2048;/' "$net/model/group.rs"
	# How much it has, which only its own tests ask.
	perl -0pi -e 's/#\[cfg\(test\)\]\n(impl\b)/$1/' "$net"/model/{expiry,weak_cache}.rs
	# A clock that a script moves, and what the cache has counted.
	perl -0pi -e 's/#\[cfg\(test\)\]\n(#\[derive\(Clone, Copy\)\]\npub\(super\) struct RawCounters)/$1/; s/#\[cfg\(test\)\]\n(\tpub\(super\) fn (?:raw_counters|step)\b)/$1/g; s/#\[cfg\(test\)\]\n(\tfn date\b)/$1/' "$net/model/cache.rs"
	perl -0pi -e 's/#\[cfg\(test\)\]\n(\tpub\(in super::super\) fn date_cache_accesses\b)/$1/' "$net/model/track/state.rs"
	# That clock also notes what was used of a track that ended, as a sweep does.
	perl -0pi -e 's/if let Some\(state\) = track\.track\(\) \{\n(\t+)state\.read\(\)\.date_cache_accesses\(self\.now\(\)\);/if let Some(state) = &track.state {\n$1state.read(|state| state.date_cache_accesses(self.now()));/' "$net/model/cache.rs"
	perl -0pi -e 's/#\[cfg\(test\)\]\n(\tpub fn holds\(&self, groups)/$1/' "$net/model/track/miss.rs"
	sed -i 's/^pub(super) struct Captured(Box/pub(super) struct Captured(pub(super) Box/' "$net/model/clock.rs"
	cat >>"$net/model/datagram.rs" <<-'RUST'

		#[path = "../../../../../../../parity/wire/moq-net/datagrams.rs"]
		pub mod datagrams;
	RUST
	cat >>"$net/model/track.rs" <<-'RUST'

		#[path = "../../../../../../../parity/wire/moq-net/ahead.rs"]
		pub mod ahead;
		#[path = "../../../../../../../parity/wire/moq-net/asked.rs"]
		pub mod asked;
		#[path = "../../../../../../../parity/wire/moq-net/cached.rs"]
		pub mod cached;
		#[path = "../../../../../../../parity/wire/moq-net/heads.rs"]
		pub mod heads;
		#[path = "../../../../../../../parity/wire/moq-net/late.rs"]
		pub mod late;
		#[path = "../../../../../../../parity/wire/moq-net/moves.rs"]
		pub mod moves;
		#[path = "../../../../../../../parity/wire/moq-net/wanted.rs"]
		pub mod wanted;
	RUST
	cat >>"$net/model/group.rs" <<-'RUST'

		/// What a group's codec is billed to.
		pub(super) fn extra(group: &Handle) -> cache::Extra {
			group.state.read().charge.extra()
		}

		/// What the log of a group's frames costs for each slot, and for each segment of them.
		pub(super) fn slot_costs() -> [u64; 2] {
			[size_of::<Option<Entry>>() as u64, 2 * size_of::<Vec<Option<Entry>>>() as u64]
		}
	RUST
	cat >>"$net/model/mod.rs" <<-'RUST'

		#[path = "../../../../../../../parity/wire/moq-net/facade.rs"]
		pub(crate) mod facade;
	RUST
	cat >>"$net/lib.rs" <<-'RUST'

		use model::facade;
		#[path = "../../../../../../parity/wire/moq-net/api.rs"]
		mod api;
		#[path = "../../../../../../parity/wire/moq-net/moq.rs"]
		mod moq;
		#[path = "../../../../../../rattle/moq_wire/src/script.rt"]
		mod script;
		#[path = "../../../../scripts/script.rs"]
		mod steps;
		#[path = "../../../../../../parity/wire/moq-net/open.rs"]
		pub mod open;
	RUST
	route=$moq/rs/kixel-net/src
	sed -Ei 's/^(\t*)pub\(super\) (fn|enum|struct) /\1pub(crate) \2 /' "$route"/route/relay.rs
	# What each stream flushes, a mount's own key, and what wakes a request that waits.
	sed -Ei 's/^\tfn (lock|flush)\(/\tpub(crate) fn \1(/; s/^struct (State|Locked)/pub(crate) struct \1/; s/^\t(key: Key|moved: kio::Shared<u64>),$/\tpub(crate) \1,/' "$route"/route/node.rs
	cat >>"$route/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/wire/kixel-net/api.rs"]
		mod api;
		#[path = "../../../../../../parity/wire/kixel-net/open.rs"]
		pub mod open;
		#[path = "../../../../scripts/script.rs"]
		mod script;
		#[path = "../../../../scripts/show.rs"]
		mod show;
	RUST
	echo "$patched" >"$moq/.git/patched"
fi
