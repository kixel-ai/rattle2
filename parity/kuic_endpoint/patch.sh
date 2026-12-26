#!/usr/bin/env bash
# Adds the scripts to the crate `kuic` of the moq that `rattle/kuic_endpoint` ports, with `kuic`'s own endpoint behind them. `snek`
# gets that moq into `.tmp/kuic_endpoint`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/kuic_endpoint/moq
kuic=$moq/rs/kuic/src
scripts=.tmp/kuic_endpoint/scripts
mkdir -p "$scripts"
# Without what Rust doesn't know, and with the names of the two sides.
copy() {
	sed '
		/^#\[derive(Drop)\]$/d
		s/<T: Drop>/<T>/
		s/crate::endpoint::/crate::edge::/
		s/kuic_connection::edge::/crate::edge::/
		s/kuic_connection::types::/crate::connection_types::/
		s/kuic_crypto::toy::/crate::toy::/
		s/kuic_tables::tokens::/crate::edge::/
		s/moq_dial::names::/crate::edge::/
		s/kuic_demux::\(admission\|flows\)::/crate::edge::/
		s/crate::queue::/crate::edge::/
		s/pub\((super)\|(in crate::connection)\)/pub(crate)/
	' "$1" >"$scripts/new"
	# So that Cargo doesn't build what hasn't changed.
	if ! cmp -s "$scripts/new" "$scripts/$2.rs"; then mv "$scripts/new" "$scripts/$2.rs"; fi
}
for script in forge hash script sockets types; do
	copy "rattle/kuic_endpoint/src/$script.rt" "$script"
done
copy rattle/kuic_connection/src/types.rt connection_types
copy rattle/kuic_crypto/src/toy.rt toy
copy parity/kuic_connection/kuic/crypto.rs toys
# For its `replace` alone.
# shellcheck source=parity/kuic_streams/streams.sh
source parity/kuic_streams/streams.sh
patched=$(sha256sum "$0" parity/kuic_streams/streams.sh)
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	# Random numbers as the port draws them. Those that a connection starts with, or its parameters are greased with, don't count.
	replace endpoint.rs 'use rand::{Rng, RngExt, rngs::StdRng};' $'use edge::Rng as StdRng;\nuse rand::{Rng, RngExt};'
	replace endpoint.rs $'\t\tuse rand::SeedableRng;\n\n' ''
	replace endpoint.rs $'\t\tlet mut rng = match config.rng_seed {
			Some(seed) => StdRng::from_seed(seed),
			None => crate::entropy::std_rng(),
		};
' $'\t\tlet mut rng = StdRng;\n'
	for _ in 1 2; do
		replace endpoint.rs $'\t\t\t&mut self.rng,\n\t\t);\n' $'\t\t\t&mut rand::rng(),\n\t\t);\n'
		replace endpoint.rs $'\t\tself.rng.fill_bytes(&mut rng_seed);\n' $'\t\trand::rng().fill_bytes(&mut rng_seed);\n'
		replace token.rs 'kio::clock::wall()' 'crate::edge::wall()'
	done
	replace endpoint.rs 'self.rng.random_range(IDEAL_MIN_PADDING_LEN..max_padding_len)' 'edge::range(IDEAL_MIN_PADDING_LEN, max_padding_len)'
	replace endpoint.rs 'issued: kio::clock::wall()' 'issued: edge::wall()'
	replace cid_generator.rs 'crate::entropy::rng().random_range(0..256 / count)' 'crate::edge::stride(256 / count)'
	replace cid_generator.rs 'crate::entropy::rng().fill_bytes(&mut bytes_arr[..self.cid_len])' 'crate::edge::fill_id(&mut bytes_arr[..self.cid_len])'
	replace cid_generator.rs 'crate::entropy::rng().fill_bytes(nonce)' 'crate::edge::Rng.fill_bytes(nonce)'
	# The slot of an address, by the hash and the key of the port.
	replace endpoint.rs $'\tkey: u64,\n' $'\tkey: (u64, u64),\n'
	replace endpoint.rs $'\t\t\tkey: rng.random(),\n' $'\t\t\tkey: (rng.random(), rng.random()),\n'
	replace endpoint.rs $'\t\tuse std::hash::{DefaultHasher, Hash, Hasher};\n' ''
	replace endpoint.rs $'\t\tlet mut hasher = DefaultHasher::new();
		hasher.write_u64(self.key);
		source.hash(&mut hasher);
		hasher.finish() as usize % Self::SLOTS
' $'\t\tedge::slot(self.key, source)\n'
	# What a datagram costs beside its bytes, which is the size of a type of its own.
	replace endpoint.rs $'\t(datagram_len + mem::size_of::<DatagramConnectionEvent>()) as u64\n' $'\tedge::buffered_size(datagram_len)\n'
	# A connection without IDs that ends takes only its own address along, and not that of the next one there.
	# shellcheck disable=SC2016
	for side in incoming:addresses outgoing:addresses.remote; do
		map=${side%:*}_connection_remotes key='&conn.'${side#*:}
		replace endpoint.rs $'\t\tself.'"$map.remove($key);" $'\t\tif self.'"$map.get($key)"$' == Some(&ch) {\n\t\t\tself.'"$map.remove($key);"$'\n\t\t}'
	done
	# No ID of ours is one that a client's first packets go to, which find our IDs first. With IDs of a byte, that happens after a Retry.
	replace endpoint.rs $'\t\tif self.path_cids.contains_key(&cid) {' $'\t\tif self.path_cids.contains_key(&cid) || self.connection_ids_initial.contains_key(&cid) {'
	replace endpoint.rs $'\t\tif self.connection_ids.contains_key(&cid) {' $'\t\tif self.connection_ids.contains_key(&cid) || self.connection_ids_initial.contains_key(&cid) {'
	# Only for its own tests.
	replace cid_generator.rs $'\tfn from_sip_key(' $'\tpub(crate) fn from_sip_key('

	# So that the scripts, which know all of its cases, compile.
	perl -0pi -e 's/#\[non_exhaustive\]\n(pub enum Route )/$1/ or die' "$moq/rs/kuic-sock/src/demux.rs"

	# `poll_close` also drains it.
	cat >>"$moq/rs/kuic-sock/src/admission.rs" <<-'RUST'

		impl Admission {
			pub fn is_closed(&self) -> bool {
				matches!(self.state.read().phase, Phase::Closed(_))
			}
		}
	RUST
	cat >>"$kuic/token.rs" <<-'RUST'

		impl Token {
			pub(crate) fn with_nonce(payload: TokenPayload, nonce: u128) -> Self {
				Self { payload, nonce }
			}
		}
	RUST
	cat >>"$kuic/frame.rs" <<-'RUST'

		impl FrameType {
			pub(crate) fn from_number(number: u64) -> Self {
				Self(number)
			}
		}
	RUST
	cat >>"$kuic/endpoint.rs" <<-'RUST'

		#[path = "../../../../../../parity/kuic_endpoint/kuic/edge.rs"]
		#[allow(dead_code, missing_docs, clippy::all)]
		pub mod edge;
	RUST
	cat >>"$kuic/lib.rs" <<-'RUST'

		pub use endpoint::edge;
		use cid_generator::HashedConnectionIdGenerator;
	RUST
	for script in connection_types forge hash script toy toys types; do
		cat >>"$kuic/lib.rs" <<-RUST
			#[path = "../../../../scripts/$script.rs"]
			#[allow(missing_docs, dead_code, unused_labels, clippy::all)]
			pub mod $script;
		RUST
	done
	echo "$patched" >"$moq/.git/patched"
fi
