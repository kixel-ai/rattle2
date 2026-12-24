#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_drain`, `moq_handoff` and `moq_rotate` port into `.tmp`, and adds our tests to its crate
# `moq-relay`, since what they call is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.handoff)
moq=.tmp/handoff/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
crate=$moq/rs/moq-relay
if ! grep -q "mod parity;" "$crate/src/lib.rs"; then
	add() {
		printf '\n#[cfg(test)]\n#[path = "%s"]\npub(crate) mod parity;\n' "$PWD/parity/handoff/$2.rs" >>"$crate/src/$1"
	}
	add lib.rs scripts
	add shutdown.rs drains
	add cluster.rs links
	# This one calls what is private to a module inside the file.
	sed -i "0,/^mod imp {\$/s|^mod imp {\$|&\n\t#[cfg(test)]\n\t#[path = \"$PWD/parity/handoff/sockets.rs\"]\n\tmod parity;\n|" "$crate/src/handoff.rs"
	# Our scripts choose the jitter, and take much less time than the steps between them.
	sed -i 's/self.ceiling.mul_f64(rng.random())/{ let _: f64 = rng.random(); parity::wait(self.ceiling) }/' "$crate/src/cluster.rs"
	grep -q "parity::wait" "$crate/src/cluster.rs"
	sed -i 's/^pub const LATENCY: Duration = .*/pub const LATENCY: Duration = Duration::from_micros(1);/' "$crate/src/sim.rs"
	grep -q "from_micros(1)" "$crate/src/sim.rs"
	# A script says when a session has reported its end, and `phases.rs` runs the relay's own `drain`.
	sed -i 's/^\t\treported.await;$/&\n\t\t#[cfg(test)]\n\t\tcrate::shutdown::parity::phases::reported().await;/' "$crate/src/connection.rs"
	grep -q "phases::reported" "$crate/src/connection.rs"
	sed -i 's/^async fn drain($/pub(crate) &/' "$crate/src/relay.rs"
	grep -q "^pub(crate) async fn drain(" "$crate/src/relay.rs"
	sed -i "s|^\[dev-dependencies\]\$|&\ntranslated = { package = \"moq_relay\", path = \"$PWD/generated/moq_relay\" }|" "$crate/Cargo.toml"
fi
