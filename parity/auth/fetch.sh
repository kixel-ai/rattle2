#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_auth` ports into `.tmp`, and adds our `moq-auth` folder to its crate of that name, so that
# our cases can call what is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=2e5af74809cea837435169bdcf2351b4b88d3d07
moq=.tmp/auth/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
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
