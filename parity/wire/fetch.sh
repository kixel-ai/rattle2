#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_wire` and `rattle/moq_model` port into `.tmp`, and adds our `moq-net` folder to its crate of that name, so that our
# scripts can call what is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=34c9411dce8ed3830d034a0c8575f1771139c344
moq=.tmp/wire/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
net=$moq/rs/moq-net/src
if ! grep -q "use model::facade;" "$net/lib.rs"; then
	git -C "$moq" checkout -q .
	# Private to a folder.
	sed -Ei 's/^(\t*)pub\((super|in crate::ietf)\) (const )?fn /\1pub(crate) \3fn /' "$net"/ietf/{error,fetch,namespace,object,priority,token}.rs
	sed -i 's/^mod priority;/pub(crate) mod priority;/' "$net/ietf/mod.rs"
	# Private to a file.
	sed -i 's/^const RUN_OVERHEAD/pub(super) &/' "$net/model/skips.rs"
	sed -i 's/^const CHUNK/pub(super) &/' "$net/model/flate.rs"
	sed -i 's/^fn offset/pub(super) &/' "$net/model/clock.rs"
	sed -i 's/^\tfn new(widest/\tpub(in crate::model) fn new(widest/' "$net/model/subscription/window.rs"
	# How much it has, which only its own tests ask.
	perl -0pi -e 's/#\[cfg\(test\)\]\n(impl\b)/$1/' "$net"/model/{expiry,weak_cache}.rs
	cat >>"$net/model/mod.rs" <<-'RUST'

		#[path = "../../../../../../../parity/wire/moq-net/facade.rs"]
		pub(crate) mod facade;
	RUST
	cat >>"$net/lib.rs" <<-'RUST'

		use model::facade;
		#[path = "../../../../../../parity/wire/moq-net/api.rs"]
		mod api;
		#[path = "../../../../../../rattle/moq_wire/src/script.rt"]
		mod script;
		#[path = "../../../../../../parity/wire/moq-net/open.rs"]
		pub mod open;
	RUST
fi
