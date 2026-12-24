#!/usr/bin/env bash
# Adds our `moq-net` and `kixel-net` folders to the crates of those names of the moq that `rattle/moq_route` and `rattle/moq_track`
# port, so that our scripts can call what is private to them. `snek` gets that moq into `.tmp/wire`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/wire/moq
# The scripts of the route layer, without what Rust doesn't know.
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
	# A clock that a script moves, and what the cache has counted.
	perl -0pi -e 's/#\[cfg\(test\)\]\n(#\[derive\(Clone, Copy\)\]\npub\(super\) struct RawCounters)/$1/; s/#\[cfg\(test\)\]\n(\tpub\(super\) fn (?:raw_counters|step)\b)/$1/g; s/#\[cfg\(test\)\]\n(\tfn date\b)/$1/' "$net/model/cache.rs"
	perl -0pi -e 's/#\[cfg\(test\)\]\n(\tpub\(in super::super\) fn date_cache_accesses\b)/$1/' "$net/model/track/state.rs"
	# `ENTRY` of `rattle/moq_track` was counted with a field that the scripts of `rattle/moq_model` need, so a group costs 8 bytes
	# more here than in moq. It goes once `ENTRY` is 1712.
	perl -0pi -e 's/(pub\(super\) struct Report \{\n)/$1\t#[expect(dead_code, reason = "only its size counts")]\n\tprobe: bool,\n/; s/\bReport \{ (?=track|footprint)/Report { probe: false, /g; s/(\bReport \{\n)(\t+)(track|footprint)(:|,)(?! Arc<)/$1$2probe: false,\n$2$3$4/g' "$net/model/cache.rs"
	cat >>"$net/model/track.rs" <<-'RUST'

		#[path = "../../../../../../../parity/wire/moq-net/cached.rs"]
		pub mod cached;
	RUST
	cat >>"$net/model/group.rs" <<-'RUST'

		/// What the log of a group's frames costs for each slot, and for each segment of them.
		pub(super) fn slot_costs() -> [u64; 2] {
			[size_of::<Option<Entry>>() as u64, 2 * size_of::<Vec<Option<Entry>>>() as u64]
		}
	RUST
	cat >>"$net/lib.rs" <<-'RUST'

		/// What `script.rs` calls.
		mod api {
			pub use kixel_net::{Identity, Path};
		}
		#[path = "../../../../../../parity/wire/moq-net/moq.rs"]
		mod moq;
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
