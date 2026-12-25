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
	# The number of a server's first packet is taken too, so that packet isn't read again if it comes twice.
	replace connection/mod.rs 'self.on_packet_authenticated(
			PacketTime::live(now),
			path,
			SpaceId::Initial,' 'self.paths[path].spaces[SpaceId::Initial].dedup.insert(packet_number);
		self.on_packet_authenticated(
			PacketTime::live(now),
			path,
			SpaceId::Initial,'
	# A Retry acknowledges nothing.
	replace connection/mod.rs 'if let Some(info) = self.paths[R::ZERO].spaces[SpaceId::Initial].sent_packets.remove(0)' \
		'if let Some(info) = None'
	# A closed connection answers the 1st, 2nd, 4th, 8th packet and so on that a key opened, and no other.
	replace connection/mod.rs $'\t\t\tOk((mut packet, number)) => {\n' $'\t\t\tOk((_, None)) if was_closed => return Step::Next,\n\t\t\tOk((mut packet, number)) => {\n'
	replace connection/mod.rs 'self.state.answer(on_path);' 'if !was_closed {
			self.state.answer(on_path);
		} else if self.rng.is_answered() {
			self.state.answer(true);
		}'
	# A mark of congestion has a packet acknowledged at once only if it asks for an ACK at all.
	replace connection/mod.rs $'\t\t\tif x.is_ce() {\n\t\t\t\tspace.pending_acks.set_immediate_ack_required();\n\t\t\t}\n' $'\t\t\tspace.pending_acks.marked = x.is_ce();\n'
	replace connection/spaces.rs $'\timmediate_ack_required: bool,\n' $'\timmediate_ack_required: bool,\n\tpub(super) marked: bool,\n'
	replace connection/spaces.rs $'\t\t\timmediate_ack_required: false,\n' $'\t\t\timmediate_ack_required: false,\n\t\t\tmarked: false,\n'
	replace connection/spaces.rs $'\t) -> bool {\n\t\tif !ack_eliciting {\n' $'\t) -> bool {\n\t\tlet marked = std::mem::take(&mut self.marked);\n\t\tself.immediate_ack_required |= marked && ack_eliciting;\n\t\tif !ack_eliciting {\n'
	# Once a server confirms the handshake, what it already sent in 1-RTT has its probe timeout, and not only after the next packet.
	replace connection/mod.rs $'\t\t\t\tself.state.establish();\n' $'\t\t\t\tself.state.establish();\n\t\t\t\tif self.side.is_server() {\n\t\t\t\t\tself.set_loss_detection_timer(now, path);\n\t\t\t\t}\n'
	# Keys change only as RFC 9001, section 6.1, allows: once the handshake is confirmed, and the peer acknowledged a packet of this phase.
	replace connection/mod.rs $'\t\tself.update_keys(None, false);\n\t\ttrue\n' $'\t\tif self.spaces[SpaceId::Handshake].crypto.is_some()\n\t\t\t|| self.paths[R::ZERO].spaces.data.largest_acked_packet.is_none_or(|acked| acked < self.rng.phase_start)\n\t\t{\n\t\t\treturn false;\n\t\t}\n\t\tself.update_keys(None, false);\n\t\ttrue\n'
	replace connection/mod.rs $'\t\tif !self.state.is_established() {\n\t\t\tdebug!("ignoring forced' $'\t\tif self.state.is_handshake() {\n\t\t\tdebug!("ignoring forced'
	replace connection/mod.rs $'\t\ttrace!("executing key update");\n' $'\t\ttrace!("executing key update");\n\t\tself.rng.phase_start = self.paths[R::ZERO].spaces.data.next_packet_number;\n'
	# The port closes in time to seal that with the same key.
	replace connection/packet_builder.rs $'\t\t// Only a space with keys sends, which no discard has freed\n' $'\t\tif !conn.state.is_closed() && super::edge::is_last_seal(conn, space_id) {\n\t\t\tsuper::edge::differs("a key has no seal left but that of a close");\n\t\t}\n\n\t\t// Only a space with keys sends, which no discard has freed\n'
	# The streams are of a later moq, by which a stream that starts with less than its window gets the rest only once its reader took some.
	replace connection/streams/recv.rs '(diff >= threshold || short)' '(diff >= threshold && (self.window.is_some() || taken >= self.sent_max_stream_data / 8) || short)'
	# A datagram from another address doesn't change when a packet to this one counts as lost.
	replace connection/mod.rs $'\t\tself.end_datagram(now, path, was_anti_amplification_blocked);\n\t\tNone' $'\t\tself.end_datagram(now, path, was_anti_amplification_blocked && credited);\n\t\tNone'
	# Handshake data that waits to go again needs no PING with it.
	replace connection/mod.rs $'\t\tlet any = !recovered.is_empty();\n\t\tspaces::queue_crypto(&mut space.pending.crypto, recovered);\n\t\tany\n' $'\t\tspaces::queue_crypto(&mut space.pending.crypto, recovered);\n\t\t!space.pending.crypto.is_empty()\n'
	# A packet from another address than the server's isn't kept for later keys, and nobody answers it.
	replace connection/mod.rs $'\t\t\t// The ServerHello may be lost instead of delayed, even when the buffer is full.\n' $'\t\t\tif remote != self.paths[path].data.remote {\n\t\t\t\treturn Step::Next;\n\t\t\t}\n\t\t\t// The ServerHello may be lost instead of delayed, even when the buffer is full.\n'
	# A datagram is one read, however many packets it has.
	replace connection/mod.rs $'\t\tself.stats.udp_rx.ios += 1;\n' ''
	replace connection/mod.rs $'\t\tself.stats.udp_rx.datagrams += 1;\n' $'\t\tself.stats.udp_rx.datagrams += 1;\n\t\tself.stats.udp_rx.ios += 1;\n'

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
