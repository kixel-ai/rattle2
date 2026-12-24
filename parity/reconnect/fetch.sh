#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_redial` and `moq_dialer` port into `.tmp`, and adds our `moq-net` folder to its crate of that
# name, since what it calls is private.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.reconnect)
moq=.tmp/reconnect/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
file=$moq/rs/moq-net/src/reconnect.rs
if ! grep -q "mod parity;" "$file"; then
	cat >>"$file" <<-'RUST'

		#[path = "../../../../../../parity/reconnect/moq-net/real.rs"]
		pub mod parity;
	RUST
fi
