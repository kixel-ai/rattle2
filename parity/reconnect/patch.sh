#!/usr/bin/env bash
# Adds our `moq-net` folder to the crate of that name of the moq that `rattle/moq_redial` and `moq_dialer` port, since what it calls
# is private. `snek` gets that moq into `.tmp/reconnect`.
set -euo pipefail

cd "$(dirname "$0")/../.."
file=.tmp/reconnect/moq/rs/moq-net/src/reconnect.rs
if ! grep -q "mod parity;" "$file"; then
	cat >>"$file" <<-'RUST'

		#[path = "../../../../../../parity/reconnect/moq-net/real.rs"]
		pub mod parity;
	RUST
fi
