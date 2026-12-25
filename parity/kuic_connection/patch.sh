#!/usr/bin/env bash
# Adds the scripts to the crate `kuic` of the moq that `rattle/kuic_conn` ports, with `kuic`'s own connection behind them. `snek`
# gets that moq into `.tmp/kuic_connection`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/kuic_connection/moq
# Without what Rust doesn't know, with a note of each answer for `explain`, and with `kuic`'s simulated network if someone wants that.
scripts=.tmp/kuic_connection/scripts
mkdir -p "$scripts"
for script in kuic_connection/src/{hash,net,script,types} kuic_crypto/src/toy; do
	name=${script##*/}
	sed '
		/^#\[derive(Drop)\]$/d
		s/^        for _ in 0..4 {$/        if let Some((marked, arrivals)) = crate::links::carry(from_client, link, self.now, bytes.len()) {\n            let mark = ecn.then_some(if marked { Mark::Ce } else { Mark::Ect0 });\n            for at in arrivals {\n                self.leave(at, Flight { to_server: from_client, link, from, to, mark, bytes: bytes.to_vec() });\n            }\n            return;\n        }\n&/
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
	replace connection/mod.rs $'\t\tself.update_keys(None, false);\n\t\ttrue\n' $'\t\tif self.spaces[SpaceId::Handshake].crypto.is_some()\n\t\t\t|| !self.rng.is_phase_heard\n\t\t{\n\t\t\treturn false;\n\t\t}\n\t\tself.update_keys(None, false);\n\t\ttrue\n'
	replace connection/mod.rs $'\t\tif !self.state.is_established() {\n\t\t\tdebug!("ignoring forced' $'\t\tif self.state.is_handshake() {\n\t\t\tdebug!("ignoring forced'
	replace connection/mod.rs $'\t\ttrace!("executing key update");\n' $'\t\ttrace!("executing key update");\n\t\tlet mut starts = Vec::new();\n\t\tlet mut next = Some(self.paths.lowest());\n\t\twhile let Some(path) = next {\n\t\t\tstarts.push((R::id(path).0, self.paths[path].spaces.data.next_packet_number));\n\t\t\tnext = self.paths.after(path);\n\t\t}\n\t\tself.rng.start_phase(starts);\n'
	replace connection/mod.rs $'\t\tif open && p.spurious_loss(' $'\t\tif space == SpaceId::Data {\n\t\t\tself.rng.on_acked(R::id(path).0, ack.largest);\n\t\t}\n\t\tif open && p.spurious_loss('
	# The port tells after each ACK how the streams stand.
	replace connection/mod.rs $'\t\t\t\t\tself.on_ack_received(time, acked, SpaceId::Data, ack.into())?;\n' $'\t\t\t\t\tsuper::edge::next_ack();\n\t\t\t\t\tself.on_ack_received(time, acked, SpaceId::Data, ack.into())?;\n'
	replace connection/mod.rs $'\t\t\t\t\tself.on_ack_received(time, R::ZERO, SpaceId::Data, ack)?;\n' $'\t\t\t\t\tsuper::edge::next_ack();\n\t\t\t\t\tself.on_ack_received(time, R::ZERO, SpaceId::Data, ack)?;\n'
	# The port closes in time to seal that with the same key.
	replace connection/packet_builder.rs $'\t\tlet version = conn.version.wire();\n' $'\t\tlet version = conn.version.wire();\n\t\tlet was_closed = conn.state.is_closed();\n'
	replace connection/packet_builder.rs $'\t\t// Only a space with keys sends, which no discard has freed\n' $'\t\tif !was_closed && super::edge::is_last_seal(conn, space_id) {\n\t\t\tsuper::edge::differs("a key has no seal left but that of a close");\n\t\t} else if super::edge::is_used_up(conn, space_id) {\n\t\t\tsuper::edge::differs("a key has no seal left");\n\t\t}\n\n\t\t// Only a space with keys sends, which no discard has freed\n'
	# The streams are of a later moq, by which a stream that starts with less than its window gets the rest only once its reader took some.
	replace connection/streams/recv.rs '(diff >= threshold || short)' '(diff >= threshold && (self.window.is_some() || taken >= self.sent_max_stream_data / 8) || short)'
	# A datagram from another address doesn't change when a packet to this one counts as lost.
	replace connection/mod.rs $'\t\tself.end_datagram(now, path, was_anti_amplification_blocked);\n\t\tNone' $'\t\tself.end_datagram(now, path, was_anti_amplification_blocked && credited);\n\t\tNone'
	# Handshake data that waits to go again needs no PING with it.
	replace connection/mod.rs $'\t\tlet any = !recovered.is_empty();\n\t\tspaces::queue_crypto(&mut space.pending.crypto, recovered);\n\t\tany\n' $'\t\tspaces::queue_crypto(&mut space.pending.crypto, recovered);\n\t\t!space.pending.crypto.is_empty()\n'
	# A packet from another address than the server's isn't kept for later keys, and nobody answers it.
	replace connection/mod.rs $'\t\t\t// The ServerHello may be lost instead of delayed, even when the buffer is full.\n' $'\t\t\tif remote != self.paths[path].data.remote {\n\t\t\t\treturn Step::Next;\n\t\t\t}\n\t\t\t// The ServerHello may be lost instead of delayed, even when the buffer is full.\n'
	# The bytes of a 0-RTT packet that is skipped came too.
	replace connection/mod.rs $'\t\tself.stats.udp_rx.bytes += (first_decode.len()' $'\t\tlet skipped = std::mem::take(&mut self.rng.skipped);\n\t\tself.stats.udp_rx.bytes += (skipped + first_decode.len()'
	replace connection/mod.rs $'\t\tlet data_len = first_decode.len();\n' $'\t\tlet data_len = skipped + first_decode.len() + remaining.as_ref().map_or(0, |rest| rest.len());\n'
	# A datagram counts for the address that the path is at once all its packets were read, and not only the first.
	replace connection/mod.rs $'\t\tlet rest = match step {
			Step::Promote => Some(remaining),
			Step::Next => {
				remaining.and_then(|data| self.handle_coalesced(now, path, remote, local_ip, ecn, data, credited))
			}
		};
' ''
	replace connection/mod.rs $'ecn, first_decode);\n' $'ecn, first_decode);
		let rest = match step {
			Step::Promote => Some(remaining),
			Step::Next => remaining.and_then(|data| self.handle_coalesced(now, path, remote, local_ip, ecn, data, false)),
		};
'
	# An established connection answers a close in a packet of the handshake too.
	replace connection/mod.rs $'\t\t\t\t\tself.lose(reason.into());\n\t\t\t\t\tself.state.start_draining(false);\n' $'\t\t\t\t\tself.lose(reason.into());\n\t\t\t\t\tself.state.start_draining(self.state.is_established());\n'
	# Packets behind the first one count only if they name the same ID, as RFC 9000, section 12.2, asks.
	replace connection/mod.rs $'\t\tlet skipped = std::mem::take(&mut self.rng.skipped);\n' $'\t\tlet skipped = std::mem::take(&mut self.rng.skipped);\n\t\tlet first_id = first_decode.dst_cid();\n'
	replace connection/mod.rs 'ecn, data, false)' 'ecn, data, false, first_id)'
	replace connection/mod.rs $'\t\tlet len = packet.header_data.len()' $'\t\tlet first_id = packet.header.dst_cid;\n\t\tlet len = packet.header_data.len()'
	replace connection/mod.rs 'R::local(self, path), ecn, data, true)' 'R::local(self, path), ecn, data, true, first_id)'
	replace connection/mod.rs $'\t\tcredited: bool,\n\t) -> Option<Option<BytesMut>> {\n' $'\t\tcredited: bool,\n\t\tfirst_id: ConnectionId,\n\t) -> Option<Option<BytesMut>> {\n'
	replace connection/mod.rs $'\t\t\t\t\tremaining = rest;\n' $'\t\t\t\t\tremaining = rest;\n\t\t\t\t\tif partial_decode.dst_cid() != first_id {\n\t\t\t\t\t\tcontinue;\n\t\t\t\t\t}\n'
	replace connection/mod.rs 'let promoted = self.handle_coalesced(now, R::ZERO, remote, local_ip, ecn, data, true);' 'let promoted = self.handle_coalesced(now, R::ZERO, remote, local_ip, ecn, data, false, first_id);'
	replace connection/mod.rs $'\trest: Option<BytesMut>,\n' $'\trest: Option<BytesMut>,\n\tfirst_id: ConnectionId,\n'
	replace connection/mod.rs $'\t\t\t\trest,\n' $'\t\t\t\trest,\n\t\t\t\tfirst_id,\n'
	replace connection/mod.rs $'\t\t\trest,\n\t\t\twas_anti' $'\t\t\trest,\n\t\t\tfirst_id,\n\t\t\twas_anti'
	replace connection/mod.rs $'return Ok(Some(Promote {\n' $'return Ok(Some(Promote {\n\t\t\t\tfirst_id,\n'
	replace connection/mod.rs 'self.end_datagram(now, R::ZERO, was_anti_amplification_blocked);' 'let is_unset = self.paths[R::ZERO].timers.get(PathTimer::LossDetection).is_none();
		self.end_datagram(now, R::ZERO, was_anti_amplification_blocked && is_unset);'
	# Who waits for a path whose state changed asks, and isn't woken, so nobody has to ask anew once there may be several.
	replace connection/multipath.rs $'\t\tstreams.waits.wake_closed();\n' ''
	# A HANDSHAKE_DONE that comes again lets no path send that couldn't before.
	replace connection/mod.rs $'\t\t\t\t\tif self.spaces[SpaceId::Handshake].crypto.is_some() {\n\t\t\t\t\t\tself.discard_space(now, SpaceId::Handshake);\n' $'\t\t\t\t\tlet is_first = self.spaces[SpaceId::Handshake].crypto.is_some();\n\t\t\t\t\tif is_first {\n\t\t\t\t\t\tself.discard_space(now, SpaceId::Handshake);\n'
	replace connection/mod.rs $'\t\t\t\t\tif self.paths.len() > 1 {\n\t\t\t\t\t\tself.streams.waits.wake_transmit();\n' $'\t\t\t\t\tif is_first && self.paths.len() > 1 {\n\t\t\t\t\t\tself.streams.waits.wake_transmit();\n'
	# A path that is up again takes the data once the marks of its ACK count, as what it asks of the peer's ACKs goes by its window.
	replace connection/mod.rs $'\t\t// Explicit congestion notification\n\t\tlet numbers = &mut self.paths[path].spaces[space];\n\t\tnumbers.ecn_accounted += ecn_acked + ecn_acked_prior;\n\t\tif numbers.ecn_prior_forgotten != 0 {\n\t\t\tnumbers.on_forgotten_marks(ack.ecn);\n\t\t}\n\t\tif open && self.paths[path].data.sending_ecn {\n\t\t\tif let Some(ecn) = ack.ecn {\n\t\t\t\t// We only examine ECN counters from ACKs that we are certain we received in transmit\n\t\t\t\t// order, allowing us to compute an increase in ECN counts to compare against the number\n\t\t\t\t// of newly acked packets that remains well-defined in the presence of arbitrary packet\n\t\t\t\t// reordering.\n\t\t\t\tif new_largest {\n\t\t\t\t\tself.process_ecn(now, path, space, ecn_acked, ecn);\n\t\t\t\t}\n\t\t\t} else if ecn_acked > 0 {\n\t\t\t\t// A marked packet acknowledged without counts means the marks went unseen\n\t\t\t\t// (RFC 9000 §13.4.2.1).\n\t\t\t\tdebug!("ECN not acknowledged by peer");\n\t\t\t\tself.paths[path].data.sending_ecn = false;\n\t\t\t}\n\t\t}\n\n' ''
	replace connection/mod.rs $'\t\tself.acked = acked;\n\t\tlet validated' $'\t\tself.acked = acked;\n\t\t// Explicit congestion notification\n\t\tlet numbers = &mut self.paths[path].spaces[space];\n\t\tnumbers.ecn_accounted += ecn_acked + ecn_acked_prior;\n\t\tif numbers.ecn_prior_forgotten != 0 {\n\t\t\tnumbers.on_forgotten_marks(ack.ecn);\n\t\t}\n\t\tif open && self.paths[path].data.sending_ecn {\n\t\t\tif let Some(ecn) = ack.ecn {\n\t\t\t\t// We only examine ECN counters from ACKs that we are certain we received in transmit\n\t\t\t\t// order, allowing us to compute an increase in ECN counts to compare against the number\n\t\t\t\t// of newly acked packets that remains well-defined in the presence of arbitrary packet\n\t\t\t\t// reordering.\n\t\t\t\tif new_largest {\n\t\t\t\t\tself.process_ecn(now, path, space, ecn_acked, ecn);\n\t\t\t\t}\n\t\t\t} else if ecn_acked > 0 {\n\t\t\t\t// A marked packet acknowledged without counts means the marks went unseen\n\t\t\t\t// (RFC 9000 §13.4.2.1).\n\t\t\t\tdebug!("ECN not acknowledged by peer");\n\t\t\t\tself.paths[path].data.sending_ecn = false;\n\t\t\t}\n\t\t}\n\n\t\tlet validated'
	# The scripts see which path each datagram leaves on.
	replace connection/mod.rs $'\t\tdebug_assert!(self.sends_on(path), "{path} may not send");\n' $'\t\tdebug_assert!(self.sends_on(path), "{path} may not send");\n\t\tself.rng.sent_on = R::id(path).0;\n'
	replace connection/forward.rs $'\nfn replace_inner(' $'\npub(super) fn replace_inner('
	# Anyone can send a Retry, so a server that gets one goes on, and one that a client discards doesn't put off the end of the handshake.
	replace connection/mod.rs 'return Err(TransportError::PROTOCOL_VIOLATION("client sent Retry").into());' 'return Ok(());'
	replace connection/mod.rs 'if packet.is_some() || self.is_handshaking() {' 'if packet.is_some() {'
	replace connection/mod.rs $'\t\t\t\tself.retry_src_cid = Some(rem_cid);\n' $'\t\t\t\tself.retry_src_cid = Some(rem_cid);\n\t\t\t\tself.reset_idle_timeout(now, SpaceId::Initial);\n'
	# What counts is whether the address that the path is at now was at its limit, as the datagram may have moved it. One that the datagram
	# validated keeps the timer that its packets set.
	replace connection/mod.rs $'\t\tif credited {\n\t\t\tlet data = &mut' $'\t\tlet is_blocked = data.anti_amplification_blocked(1);\n\t\tif credited {\n\t\t\tlet data = &mut'
	replace connection/mod.rs 'was_anti_amplification_blocked && credited)' 'credited && (is_blocked || (was_anti_amplification_blocked && self.paths[path].timers.get(PathTimer::LossDetection).is_none())))'
	# The answer that validates the address sets the timer.
	replace connection/mod.rs $'\t\t\t\tself.finish_validation(now, path);\n\t\t\t}\n\t\t} else if' $'\t\t\t\tself.finish_validation(now, path);\n\t\t\t}\n\t\t\tself.set_loss_detection_timer(now, path);\n\t\t} else if'
	# A probe of the handshake has room for what was lost in Initial, which nothing else sends while Handshake packets fill the window.
	replace connection/mod.rs $'\t\t\tself.requeue_crypto(SpaceId::Handshake);\n\t\t}\n' $'\t\t\tself.requeue_crypto(SpaceId::Handshake);
			if space == SpaceId::Handshake && self.spaces.get_mut(SpaceId::Initial).is_some_and(|it| !it.pending.crypto.is_empty()) {
				let numbers = &mut self.paths[path].spaces;
				numbers[SpaceId::Initial].loss_probes = numbers[SpaceId::Initial].loss_probes.saturating_add(1);
				numbers[SpaceId::Handshake].loss_probes = numbers[SpaceId::Handshake].loss_probes.saturating_sub(count - 1);
			}
		}
'
	# Two delays compare in nanoseconds, where an `f32` can call 37.5 ms more than a quarter over 30.
	replace connection/ack_frequency.rs 'let error = (desired.max_ack_delay.as_secs_f32() / current.max_ack_delay.as_secs_f32()) - 1.0;' 'let (old, new) = (current.max_ack_delay.as_nanos(), desired.max_ack_delay.as_nanos());'
	replace connection/ack_frequency.rs 'error.abs() > MAX_DELAY_ERROR' 'new.abs_diff(old) * 4 > old'
	replace connection/ack_frequency.rs $'const MAX_DELAY_ERROR: f32 = 0.25;\n' $'#[allow(dead_code)]\nconst MAX_DELAY_ERROR: f32 = 0.25;\n'
	# A stateless reset has the connection drain, as RFC 9000, section 10.3.1, says, and not end at once.
	replace connection/mod.rs $'\t\t\t\tError::Reset\n\t\t\t\t| Error::TransportError(TransportError {' $'\t\t\t\tError::TransportError(TransportError {'
	replace connection/mod.rs 'Error::VersionMismatch => self.state.start_draining(false)' 'Error::VersionMismatch | Error::Reset => self.state.start_draining(false)'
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
		#[path = "../../../../../../parity/kuic_connection/kuic/links.rs"]
		#[allow(missing_docs, clippy::all)]
		pub mod links;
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
