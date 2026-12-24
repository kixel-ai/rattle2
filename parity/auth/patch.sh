#!/usr/bin/env bash
# Adds our `moq-auth` folder to the crate of that name of the moq that `rattle/moq_auth` ports, so that our cases can call what
# is private to it. `snek` gets that moq into `.tmp/auth`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/auth/moq
auth=$moq/rs/moq-auth/src
if ! grep -q "mod leases;" "$auth/lib.rs"; then
	# Our cases choose the jitter that it would draw.
	sed -i 's/kio::clock::rng().random_range(0.75..=1.25)/held::jitter()/; /^\t\tuse rand::RngExt;$/d' "$auth/lease.rs"
	grep -q "held::jitter()" "$auth/lease.rs"
	cat >>"$auth/lease.rs" <<-'RUST'

		#[path = "../../../../../../parity/auth/moq-auth/held.rs"]
		pub(crate) mod held;
	RUST
	cat >>"$auth/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/auth/moq-auth/api.rs"]
		mod api;
		#[path = "../../../../../../rattle/moq_auth/src/cases.rt"]
		#[allow(missing_docs)]
		pub mod cases;
		#[path = "../../../../../../rattle/moq_auth/src/leases.rt"]
		#[allow(missing_docs)]
		pub mod leases;
	RUST
fi
