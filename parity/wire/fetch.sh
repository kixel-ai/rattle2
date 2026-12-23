#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_wire` ports into `.tmp`, and adds our `moq-net` folder to its crate of that name, so that our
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
if ! grep -q "mod open;" "$net/lib.rs"; then
	# Private to a folder.
	sed -Ei 's/^(\t*)pub\((super|in crate::ietf)\) (const )?fn /\1pub(crate) \3fn /' "$net"/ietf/{error,fetch,namespace,object,priority,token}.rs
	sed -i 's/^mod priority;/pub(crate) mod priority;/' "$net/ietf/mod.rs"
	cat >>"$net/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/wire/moq-net/api.rs"]
		mod api;
		#[path = "../../../../../../rattle/moq_wire/src/script.rt"]
		mod script;
		#[path = "../../../../../../parity/wire/moq-net/open.rs"]
		pub mod open;
	RUST
fi
