# shellcheck shell=bash
# What `patch.sh` here and that of `parity/kuic_connection` change in the streams of a `kuic` whose `src/` is `$kuic`.

# Replaces the first such text in a file, which has to have it.
replace() {
	if ! perl -0ne 'BEGIN { $from = shift } exit !/\Q$from\E/' -- "$2" "${kuic:?}/$1"; then
		echo "$1 has no \`$2\`" >&2
		exit 1
	fi
	perl -0pi -e 'BEGIN { ($from, $to) = splice @ARGV, 0, 2 } s/\Q$from\E/$to/' -- "$2" "$3" "$kuic/$1"
}

patch_streams() {
	# The stream that eviction waits for is the first in a hash set, which has no order. The port takes the lowest ID.
	replace connection/streams/state.rs 'unlooked: FxHashSet<StreamId>' 'unlooked: std::collections::BTreeSet<StreamId>'
	replace connection/streams/state.rs 'unlooked: FxHashSet::default()' 'unlooked: Default::default()'
	replace connection/streams/state.rs 'self.unlooked = FxHashSet::default()' 'self.unlooked = Default::default()'
	replace connection/streams/state.rs 'if self.unlooked.capacity() > self.unlooked.len().saturating_mul(4) {' 'if false {'
	replace connection/streams/state.rs 'self.unlooked.shrink_to_fit();' ''
	# It charges the send window for whole segments of its caller's memory. The port copies the bytes, and charges for its slabs.
	# The benchmark of single packets does without, as its flows never fill the window.
	replace connection/send_buffer.rs $'\t\tlet data = self.offset - self.held;\n' $'\t\tlet data = if super::edge::counts_slabs() { self.slabs.heap() } else { self.offset - self.held };\n'
	replace connection/send_buffer.rs $'\t/// Previously transmitted ranges deemed lost\n' $'\tslabs: slabs::Slabs,\n\t/// Previously transmitted ranges deemed lost\n'
	replace connection/send_buffer.rs $'\t\tlimit - left\n' $'\t\tif super::edge::counts_slabs() {\n\t\t\tself.slabs.write(self.offset - (limit - left) as u64, self.offset);\n\t\t}\n\t\tlimit - left\n'
	replace connection/send_buffer.rs $'\t\tself.unacked_len -= (prefix.end - prefix.start) as usize;\n' $'\t\tself.unacked_len -= (prefix.end - prefix.start) as usize;\n\t\tif super::edge::counts_slabs() {\n\t\t\tself.slabs.ack(prefix.end);\n\t\t}\n'
	replace connection/send_buffer.rs $'\t\tself.held = base_offset;\n\t\tself.unacked_len = keep;\n' $'\t\tself.held = base_offset;\n\t\tif super::edge::counts_slabs() {\n\t\t\tself.slabs.cut(end);\n\t\t}\n\t\tself.unacked_len = keep;\n'
	cat >>"$kuic/connection/send_buffer.rs" <<-'RUST'

		#[path = "../../../../../../../parity/kuic_streams/kuic/slabs.rs"]
		mod slabs;
	RUST
	replace connection/streams/send.rs $'\t\tlet written = match stream.write(data, limit) {\n' $'\t\tlet held = stream.pending.buffered();\n\t\tlet written = match stream.write(data, limit) {\n'
	replace connection/streams/send.rs $'\t\tself.state.buffered_data += written as u64;\n' $'\t\tself.state.buffered_data += stream.pending.buffered() - held;\n'
	# Only for its own tests.
	replace connection/streams/send.rs $'#[cfg(any(test, feature = "_fuzz"))]\n\tpub(crate) fn rewind' 'pub(crate) fn rewind'
	cat >>"$kuic/connection/streams/state.rs" <<-'RUST'

		impl StreamsState {
			/// `send::Stream`'s `offset`, `acked_len` and `sent_len`, which need no change.
			pub(crate) fn progress(&self, id: StreamId) -> (u64, u64, u64) {
				match self.send.get(&id) {
					Some(Some(stream)) => (stream.offset(), stream.acked_len(), stream.sent_len()),
					Some(None) => (0, 0, 0),
					None => self.ends.get(&id).map_or((0, 0, 0), |&(_, acked, sent)| (0, acked, sent)),
				}
			}
		}

		/// What `ENTRY` of `rattle/kuic_send/src/observe.rt` says.
		const _: () = assert!(size_of::<Observation>() == 80);
	RUST
	cat >>"$kuic/frame.rs" <<-'RUST'

		impl FrameType {
			pub(crate) fn number(self) -> u64 {
				self.0
			}
		}
	RUST
}
