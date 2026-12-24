#!/usr/bin/env bash
# Adds our `moq-mux` folder to the crate of that name of the moq that `rattle/moq_mux_*` and `rattle/moq_jitter` port, so that our scripts can call
# what is private to it. `snek` gets that moq into `.tmp/mux`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/mux/moq
mux=$moq/rs/moq-mux/src
if ! grep -q "mod catalogs {" "$mux/lib.rs"; then
	git -C "$moq" checkout -q .
	# Private to a file or a folder.
	sed -i 's/^fn length_prefix(/pub(crate) fn length_prefix(/; s/^\tfn \(parameter_sets\|of_parameter_set\|delimiter\|nal_type\|is_vcl\)(/\tpub(crate) fn \1(/' "$mux/codec/annexb.rs"
	sed -i 's/^mod import;/pub(crate) mod import;/' "$mux/codec/av1/mod.rs"
	sed -i 's/^\tpub(super) fn from_micros/\tpub(crate) fn from_micros/' "$mux/catalog/timebase.rs"
	sed -Ei 's/^(mod|pub\(super\) mod) timebase;/pub(crate) mod timebase;/' "$mux/catalog/mod.rs"
	sed -Ei 's/^(pub\(super\) )?fn (timestamp_ticks|trun_duration)\(/pub(crate) fn \2(/' "$mux/container/fmp4/mod.rs"
	sed -i 's/^\tfn parse(/\tpub(crate) fn parse(/' "$mux/container/fmp4/edit.rs"
	sed -Ei 's/^(mod|pub\(super\) mod|pub\(crate\) mod) (export|muxer);/pub(crate) mod \2;/; s/^pub\(super\) fn encode_at/pub(crate) fn encode_at/' "$mux/container/fmp4/mod.rs"
	sed -i 's/^\tpub(super) fn newest/\tpub(crate) fn newest/' "$mux/container/fmp4/parts.rs"
	# Its sources read a script, and the script says how much a track may read ahead of the init segment.
	sed -i 's/subscription\.source\.poll_event(waiter)/streams::poll_event(name, \&mut subscription.source)/; s/track\.held >= INIT_SHARE/track.held >= streams::share()/' "$mux/container/fmp4/export.rs"
	for file in catalogs heads streams; do
		printf '\n#[path = "../../../../../../../../parity/mux/moq-mux/%s.rs"]\npub(crate) mod %s;\n' "$file" "$file" >>"$mux/container/fmp4/export.rs"
	done
	printf '\n#[path = "../../../../../../../parity/mux/moq-mux/source.rs"]\npub(crate) mod open;\n' >>"$mux/container/source.rs"
	# Without a subscription, a source is in the group that the script says.
	sed -i '/fn group(&self) -> Option<u64>/,/^\t}/ s/_ => None,/_ => self.reading.map(|it| it.group),/' "$mux/container/source.rs"
	sed -i 's/^mod source;/pub(crate) mod source;/' "$mux/container/mod.rs"
	# The half of `poll_track` that a frame goes through becomes a function of its own, where `Pending` says that the frame isn't one.
	python3 -I parity/mux/passed.py "$mux/container/source.rs"
	printf '\n#[path = "../../../../../../../../parity/mux/moq-mux/codecs.rs"]\npub(crate) mod codecs;\n' >>"$mux/container/fmp4/muxer.rs"
	for file in export muxer; do
		printf '\n#[path = "../../../../../../../../parity/mux/moq-mux/%s.rs"]\npub(crate) mod open;\n' "$file" >>"$mux/container/fmp4/$file.rs"
	done
	cat >>"$mux/jitter.rs" <<-'RUST'

		#[path = "../../../../../../parity/mux/moq-mux/jitter.rs"]
		pub(crate) mod open;
		pub(crate) use open::{Given, Jitter, Next, Out, Pushed, Refusal};
		#[cfg(test)]
		#[path = "../../../../../../parity/mux/moq-mux/twin.rs"]
		mod twin;
	RUST
	# Its own tests of the buffer drive the port too.
	sed -i '/^mod tests {/,$ s/^\tuse super::\*;/\tuse super::twin::Buffer;\n&/' "$mux/jitter.rs"
	sed -i 's/^use super::\*;/use super::twin::Buffer;\n&/' "$mux/jitter/backlog.rs"
	sed -i 's|^\[dev-dependencies\]|&\nmoq_jitter = { path = "../../../../../generated/moq_jitter" }|' "$mux/../Cargo.toml"
	cat >>"$mux/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/mux/moq-mux/api.rs"]
		mod api;
		#[path = "../../../../../../rattle/moq_mux_core/src/cases.rt"]
		#[allow(missing_docs)]
		pub mod open;
		mod catalogs {
			pub(crate) use crate::container::fmp4::export::catalogs::*;
		}
		mod codecs {
			pub(crate) use crate::container::fmp4::muxer::codecs::*;
		}
		mod heads {
			pub(crate) use crate::container::fmp4::export::heads::*;
		}
		mod streams {
			pub(crate) use crate::container::fmp4::export::streams::*;
		}
		#[path = "../../../../../../parity/mux/moq-mux/writer.rs"]
		mod writer;
		#[path = "../../../../../../rattle/moq_mux_fmp4/src/cases.rt"]
		#[allow(missing_docs)]
		pub mod open_writer;
		#[path = "../../../../../../rattle/moq_mux_fmp4/src/codec_cases.rt"]
		#[allow(missing_docs)]
		pub mod open_codec;
		#[path = "../../../../../../rattle/moq_jitter/src/cases.rt"]
		#[allow(missing_docs, unused_labels)]
		pub mod open_jitter;
	RUST
fi
