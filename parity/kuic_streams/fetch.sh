#!/usr/bin/env bash
# Fetches the moq that `rattle/kuic_streams` ports into `.tmp`, and adds the scripts to its crate `kuic`, with `kuic`'s own streams
# behind them.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.quic-streams)
moq=.tmp/kuic_streams/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq" .tmp/kuic_streams/patched
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
# Without what Rust doesn't know, and with a note of each answer for `explain`.
scripts=.tmp/kuic_streams/scripts
mkdir -p "$scripts"
for script in pair script steps wire; do
	sed '/^#\[derive(Drop)\]$/d; s/pub fn word(&mut self, word: u64) {/&\n        crate::edge::log(word);/' "rattle/kuic_streams/src/$script.rt" >"$scripts/new"
	# So that Cargo doesn't build what hasn't changed.
	if ! cmp -s "$scripts/new" "$scripts/$script.rs"; then mv "$scripts/new" "$scripts/$script.rs"; fi
done
patched=$(sha256sum "$0")
if [ "$(cat .tmp/kuic_streams/patched 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	kuic=$moq/rs/kuic/src
	replace() {
		if ! perl -0ne 'BEGIN { $from = shift } exit !/\Q$from\E/' -- "$2" "$kuic/$1"; then
			echo "$1 has no \`$2\`" >&2
			exit 1
		fi
		perl -0pi -e 'BEGIN { ($from, $to) = splice @ARGV, 0, 2 } s/\Q$from\E/$to/' -- "$2" "$3" "$kuic/$1"
	}
	# The stream that eviction waits for is the first in a hash set, which has no order. The port takes the lowest ID.
	replace connection/streams/state.rs 'unlooked: FxHashSet<StreamId>' 'unlooked: std::collections::BTreeSet<StreamId>'
	replace connection/streams/state.rs 'unlooked: FxHashSet::default()' 'unlooked: Default::default()'
	replace connection/streams/state.rs 'self.unlooked = FxHashSet::default()' 'self.unlooked = Default::default()'
	replace connection/streams/state.rs 'if self.unlooked.capacity() > self.unlooked.len().saturating_mul(4) {' 'if false {'
	replace connection/streams/state.rs 'self.unlooked.shrink_to_fit();' ''
	# It charges the send window for whole segments of its caller's memory. The port copies the bytes, and charges for its slabs.
	# The benchmark has no debug assertions, and does without: its flows never fill the window.
	replace connection/send_buffer.rs $'\t\tlet data = self.offset - self.held;\n' $'\t\tlet data = if cfg!(debug_assertions) { self.slabs.heap() } else { self.offset - self.held };\n'
	replace connection/send_buffer.rs $'\t/// Previously transmitted ranges deemed lost\n' $'\tslabs: slabs::Slabs,\n\t/// Previously transmitted ranges deemed lost\n'
	replace connection/send_buffer.rs $'\t\tlimit - left\n' $'\t\tif cfg!(debug_assertions) {\n\t\t\tself.slabs.write(self.offset - (limit - left) as u64, self.offset);\n\t\t}\n\t\tlimit - left\n'
	replace connection/send_buffer.rs $'\t\tself.unacked_len -= (prefix.end - prefix.start) as usize;\n' $'\t\tself.unacked_len -= (prefix.end - prefix.start) as usize;\n\t\tif cfg!(debug_assertions) {\n\t\t\tself.slabs.ack(prefix.end);\n\t\t}\n'
	replace connection/send_buffer.rs $'\t\tself.held = base_offset;\n\t\tself.unacked_len = keep;\n' $'\t\tself.held = base_offset;\n\t\tif cfg!(debug_assertions) {\n\t\t\tself.slabs.cut(end);\n\t\t}\n\t\tself.unacked_len = keep;\n'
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
	cat >>"$kuic/connection/mod.rs" <<-'RUST'

		#[path = "../../../../../../../parity/kuic_streams/kuic/edge.rs"]
		#[allow(dead_code, missing_docs, clippy::all)]
		pub mod edge;
	RUST
	cat >>"$kuic/lib.rs" <<-'RUST'

		pub use connection::edge;
		#[path = "../../../../scripts/pair.rs"]
		#[allow(unused_labels, clippy::all)]
		mod pair;
		#[path = "../../../../scripts/script.rs"]
		#[allow(missing_docs)]
		pub mod script;
		#[path = "../../../../scripts/steps.rs"]
		#[allow(dead_code, unused_labels, clippy::all)]
		mod steps;
		#[path = "../../../../scripts/wire.rs"]
		#[allow(unused_labels, clippy::all)]
		mod wire;
	RUST
	echo "$patched" >.tmp/kuic_streams/patched
fi
