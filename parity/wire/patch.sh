#!/usr/bin/env bash
# Adds our `moq-net` folder to the crate of that name of the moq that `rattle/moq_track` ports, so that our scripts can call what
# is private to it. `snek` gets that moq into `.tmp/wire`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/wire/moq
patched=$(sha256sum "$0")
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	net=$moq/rs/moq-net/src
	# A smaller head, so that a script needn't write megabytes.
	sed -i 's/^pub(super) const WARM: u64 = 1024 \* 1024;/pub(super) const WARM: u64 = 2048;/' "$net/model/group.rs"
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
	cat >>"$net/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/wire/moq-net/open.rs"]
		pub mod open;
	RUST
	echo "$patched" >"$moq/.git/patched"
fi
