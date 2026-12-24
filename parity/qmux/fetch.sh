#!/usr/bin/env bash
# Fetches the moq that `rattle/qmux` ports into `.tmp`, and adds the scripts to its crate `kuic`, with `kuic`'s own connection
# behind them.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(grep -m1 rs/kuic/src/connection/mux/mod.rs rattle/moq.tsv | cut -f1)
moq=.tmp/qmux/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq" .tmp/qmux/patched
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
# Without what Rust doesn't know, and with a note of each answer for `explain`.
scripts=.tmp/qmux/scripts
mkdir -p "$scripts"
for script in pair script steps wire; do
	sed '/^#\[derive(Drop)\]$/d; s/pub fn word(&mut self, word: u64) {/&\n        crate::edge::log(word);/' "rattle/qmux/src/$script.rt" >"$scripts/new"
	# So that Cargo doesn't build what hasn't changed.
	if ! cmp -s "$scripts/new" "$scripts/$script.rs"; then mv "$scripts/new" "$scripts/$script.rs"; fi
done
patched=$(sha256sum "$0")
if [ "$(cat .tmp/qmux/patched 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	kuic=$moq/rs/kuic/src
	replace() {
		if ! perl -0ne 'BEGIN { $from = shift } exit !/\Q$from\E/' -- "$2" "$kuic/$1"; then
			echo "$1 has no \`$2\`" >&2
			exit 1
		fi
		perl -0pi -e 'BEGIN { ($from, $to) = splice @ARGV, 0, 2 } s/\Q$from\E/$to/' -- "$2" "$3" "$kuic/$1"
	}
	# The number that a script gives the port.
	replace connection/keep_alive.rs 'use rand::RngExt;' ''
	replace connection/keep_alive.rs 'Self(crate::entropy::rng().random_range(0..=Self::MAX))' 'Self(0)'
	# The stream that eviction waits for is the first in a hash set, which has no order. The port takes the lowest ID.
	replace connection/streams/state.rs 'unlooked: FxHashSet<StreamId>' 'unlooked: std::collections::BTreeSet<StreamId>'
	replace connection/streams/state.rs 'unlooked: FxHashSet::default()' 'unlooked: Default::default()'
	replace connection/streams/state.rs 'if self.unlooked.capacity() > self.unlooked.len().saturating_mul(4) {' 'if false {'
	replace connection/streams/state.rs 'self.unlooked.shrink_to_fit();' ''
	# It charges the send window for whole segments of its caller's memory, of which the port's slabs keep no more than the bytes.
	replace connection/send_buffer.rs $'\t\tlet data = self.offset - self.held;\n' $'\t\treturn self.unacked_len as u64;\n\t\t#[allow(unreachable_code)]\n\t\tlet data = self.offset - self.held;\n'
	# Only for its own tests.
	replace connection/streams/send.rs $'#[cfg(any(test, feature = "_fuzz"))]\n\tpub(crate) fn rewind' 'pub(crate) fn rewind'
	# What a script asks without a change, and what the task that drives it would do.
	replace connection/mux/mod.rs 'fn budget(&self)' $'pub(crate) fn wake_transmit(&mut self) {\n\t\tself.streams.waits.wake_transmit();\n\t}\n\n\tpub(crate) fn progress(&self, id: crate::StreamId) -> (u64, u64, u64) {\n\t\tself.streams.progress(id)\n\t}\n\n\tpub(crate) fn max_datagram_size(&self) -> Option<usize> {\n\t\tlet peer = self.peer.as_ref()?.tp.max_datagram_frame_size?;\n\t\tself.config.max_datagram_frame_size?;\n\t\tDatagram::max_payload(peer.into_inner().min(self.budget() as u64)).map(|size| size as usize)\n\t}\n\n\tfn budget(&self)'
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
	RUST
	cat >>"$kuic/frame.rs" <<-'RUST'

		impl FrameType {
			pub(crate) fn number(self) -> u64 {
				self.0
			}
		}
	RUST
	cat >>"$kuic/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/qmux/kuic/edge.rs"]
		#[allow(dead_code, missing_docs, clippy::all)]
		pub mod edge;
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
	echo "$patched" >.tmp/qmux/patched
fi
