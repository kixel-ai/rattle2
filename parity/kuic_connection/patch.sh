#!/usr/bin/env bash
# Adds the scripts to the crate `kuic` of the moq that `rattle/kuic_conn` ports, with `kuic`'s own connection behind them. `snek`
# gets that moq into `.tmp/kuic_connection`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/kuic_connection/moq
# Without what Rust doesn't know, and with a note of each answer for `explain`.
scripts=.tmp/kuic_connection/scripts
mkdir -p "$scripts"
for script in kuic_connection/src/{hash,net,script,types} kuic_crypto/src/toy; do
	name=${script##*/}
	sed '
		/^#\[derive(Drop)\]$/d
		s/pub fn word(&mut self, word: u64) {/&\n        crate::edge::log(word);/
		s/pub fn mark(&mut self, name: &str) {/pub fn mark(\&mut self, name: \&'"'"'static str) {\n        crate::edge::mark(name);/
	' "rattle/$script.rt" >"$scripts/new"
	# So that Cargo doesn't build what hasn't changed.
	if ! cmp -s "$scripts/new" "$scripts/$name.rs"; then mv "$scripts/new" "$scripts/$name.rs"; fi
done
# shellcheck source=parity/kuic_streams/streams.sh
source parity/kuic_streams/streams.sh
patched=$(sha256sum "$0" parity/kuic_streams/streams.sh)
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	kuic=$moq/rs/kuic/src
	patch_streams
	# Random numbers as the port draws them, and tokens without the time and a secret in them.
	replace connection/mod.rs 'use rand::{RngExt, SeedableRng, rngs::StdRng};' 'use edge::Rng as StdRng;'
	replace connection/spaces.rs 'fn new(rng: &mut (impl Rng + ?Sized)' 'fn new(rng: &mut super::edge::Rng'
	replace connection/spaces.rs 'allocate(&mut self, rng: &mut (impl Rng + ?Sized)' 'allocate(&mut self, rng: &mut super::edge::Rng'
	replace connection/mod.rs $'\t\t\tlet token = Token::new(
				TokenPayload::Validation {
					ip: remote_addr.ip(),
					issued: kio::clock::wall(),
				},
				&mut self.rng,
			);
			// The connection only started on a config with a token key.
			let Some(token_key) = server_config.token_key.as_deref() else {
				break;
			};
			let new_token = NewToken {
				token: token.encode(token_key).into(),
			};
' $'\t\t\tlet Some(token) = self.rng.ticket(remote_addr.port()) else {
				break;
			};
			let new_token = NewToken { token };
'
	cat >>"$kuic/connection/mod.rs" <<-'RUST'

		#[path = "../../../../../../../parity/kuic_connection/kuic/edge.rs"]
		#[allow(dead_code, missing_docs, clippy::all)]
		pub mod edge;
	RUST
	cat >>"$kuic/lib.rs" <<-'RUST'

		pub use connection::edge;
		#[path = "../../../../scripts/hash.rs"]
		#[allow(missing_docs, clippy::all)]
		mod hash;
		#[path = "../../../../scripts/net.rs"]
		#[allow(missing_docs, clippy::all)]
		mod net;
		#[path = "../../../../scripts/script.rs"]
		#[allow(missing_docs, unused_labels, clippy::all)]
		pub mod script;
		#[path = "../../../../scripts/toy.rs"]
		#[allow(missing_docs, dead_code, clippy::all)]
		mod toy;
		#[path = "../../../../scripts/types.rs"]
		#[allow(missing_docs, dead_code, clippy::all)]
		pub mod types;
	RUST
	echo "$patched" >"$moq/.git/patched"
fi
