#!/usr/bin/env bash
# Adds our `moq-net` folder to the crate of that name of the moq that `rattle/moq_wire` and `rattle/moq_model` port, so that our
# scripts can call what is private to it. `snek` gets that moq into `.tmp/net`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/net/moq
patched=$(sha256sum "$0")
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	net=$moq/rs/moq-net/src
	# Private to a folder.
	sed -Ei 's/^(\t*)pub\((super|in crate::ietf)\) (const )?fn /\1pub(crate) \3fn /' "$net"/ietf/{error,fetch,namespace,object,priority,token}.rs
	sed -i 's/^mod priority;/pub(crate) mod priority;/' "$net/ietf/mod.rs"
	# Private to a file.
	sed -i 's/^const RUN_OVERHEAD/pub(super) &/' "$net/model/skips.rs"
	sed -i 's/^const CHUNK/pub(super) &/' "$net/model/flate.rs"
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

		#[path = "../../../../../../../parity/net/moq-net/probe.rs"]
		pub(super) mod probe;
	RUST
	# How much it has, which only its own tests ask.
	perl -0pi -e 's/#\[cfg\(test\)\]\n(impl\b)/$1/' "$net"/model/{expiry,weak_cache}.rs
	cat >>"$net/model/mod.rs" <<-'RUST'

		#[path = "../../../../../../../parity/net/moq-net/facade.rs"]
		pub(crate) mod facade;
	RUST
	cat >>"$net/lib.rs" <<-'RUST'

		use model::facade;
		#[path = "../../../../../../parity/net/moq-net/api.rs"]
		mod api;
		#[path = "../../../../../../rattle/moq_wire/src/script.rt"]
		mod script;
		#[path = "../../../../../../parity/net/moq-net/open.rs"]
		pub mod open;
	RUST
	echo "$patched" >"$moq/.git/patched"
fi
