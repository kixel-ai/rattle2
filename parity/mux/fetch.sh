#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_mux_*` port into `.tmp`, and adds our `moq-mux` folder to its crate of that name, so that
# our scripts can call what is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.mux)
moq=.tmp/mux/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
mux=$moq/rs/moq-mux/src
if ! grep -q "mod streams {" "$mux/lib.rs"; then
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
	for file in heads streams; do
		printf '\n#[path = "../../../../../../../../parity/mux/moq-mux/%s.rs"]\npub(crate) mod %s;\n' "$file" "$file" >>"$mux/container/fmp4/export.rs"
	done
	printf '\n#[path = "../../../../../../../parity/mux/moq-mux/source.rs"]\npub(crate) mod open;\n' >>"$mux/container/source.rs"
	sed -i 's/^mod source;/pub(crate) mod source;/' "$mux/container/mod.rs"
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
		#[path = "../../../../../../rattle/moq_jitter/src/cases.rt"]
		#[allow(missing_docs, unused_labels)]
		pub mod open_jitter;
	RUST
fi
