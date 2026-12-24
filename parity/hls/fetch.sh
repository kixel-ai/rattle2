#!/usr/bin/env bash
# Fetches the moq that `rattle/hls_export` ports into `.tmp`, and adds our folders to its `moq-hls`: `moq-hls`, so that our
# scripts can move what is private to it, and for its own tests `lockstep`, which has the port do and say the same.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.hls-export)
moq=.tmp/hls/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq" .tmp/hls/patched
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
hls=$moq/rs/moq-hls
# Everything between the crate and ours, from its `src`, and one more for each folder below.
up=../../../../../../parity/hls
replace() {
	if ! perl -0ne 'BEGIN { $from = shift } exit !/\Q$from\E/' -- "$2" "$hls/$1"; then
		echo "$1 has no \`$2\`" >&2
		exit 1
	fi
	perl -0pi -e 'BEGIN { ($from, $to) = splice @ARGV, 0, 2 } s/\Q$from\E/$to/' -- "$2" "$3" "$hls/$1"
}
# What the scripts move. A child sees what is private to its parent, so nothing of moq's own changes.
scripts() {
	for it in rendition segments; do
		printf '\n#[path = "../%s/moq-hls/%s.rs"]\npub(crate) mod open;\n' "$up" "$it" >>"$hls/src/export/$it.rs"
	done
	printf '\n#[path = "../%s/moq-hls/api.rs"]\npub(crate) mod api;\n' "$up" >>"$hls/src/export/mod.rs"
	cat >>"$hls/src/lib.rs" <<-'RUST'

		use export::api;
		#[path = "../../../../../../rattle/hls_export/src/cases.rt"]
		#[allow(missing_docs)]
		pub mod open;
	RUST
}
# The port beside its own code, only in its own tests.
lockstep() {
	local rendition=src/export/rendition.rs
	replace Cargo.toml $'[dev-dependencies]\n' $'[dev-dependencies]\nport = { package = "hls_export", path = "../../../../../generated/hls_export" }\n'
	replace $rendition $'pub struct Rendition {\n' $'pub struct Rendition {\n\t#[cfg(test)]\n\ttwin: twin::Twin,\n'
	perl -pi -e 's/^(\t+)max_age: Mutex::default\(\),$/$&\n$1#[cfg(test)]\n$1twin: Default::default(),/' "$hls/$rendition"
	replace $rendition $'\tgrid: grid::Grid,\n' $'\t#[cfg(not(test))]\n\tgrid: grid::Grid,\n\t#[cfg(test)]\n\tgrid: twin::Numbers,\n'
	replace $rendition $'\t\t\tgrid: grid::Grid::new(rendition.segment, segments::MAX_SEGMENTS),\n' $'\t\t\t#[cfg(not(test))]\n\t\t\tgrid: grid::Grid::new(rendition.segment, segments::MAX_SEGMENTS),\n\t\t\t#[cfg(test)]\n\t\t\tgrid: twin::Numbers::new(rendition.segment, segments::MAX_SEGMENTS),\n'
	replace $rendition $'\t) -> Option<Result<()>> {\n\t\tlet done = self.place(rendition, slots, read, size, ended);' $'\t) -> Option<Result<()>> {\n\t\tlet done = self.list_alone(rendition, slots, read, size, ended);\n\t\t#[cfg(test)]\n\t\tself.beside(rendition);\n\t\tdone\n\t}\n\n\tfn list_alone(\n\t\t&mut self,\n\t\trendition: &Weak<Rendition>,\n\t\tslots: Vec<grid::Slot>,\n\t\tread: Option<Read>,\n\t\tsize: Option<(u32, u32)>,\n\t\tended: bool,\n\t) -> Option<Result<()>> {\n\t\tlet done = self.place(rendition, slots, read, size, ended);'
	replace $rendition $'\t\tself.live.end();\n' $'\t\tself.live.end();\n\t\t#[cfg(test)]\n\t\tself.port_ended();\n'
	replace $rendition $'\t\tself.live.fail(err);\n' $'\t\tself.live.fail(err);\n\t\t#[cfg(test)]\n\t\tself.port_failed();\n'
	replace $rendition $'\t\tself.live.cut();\n' $'\t\t#[cfg(test)]\n\t\tself.apart("another run goes on after it");\n\t\tself.live.cut();\n'
	replace $rendition $'\t\tself.build.lock().expect("build lock poisoned").take();\n\t\tself.live.clear();\n' $'\t\tself.build.lock().expect("build lock poisoned").take();\n\t\t#[cfg(test)]\n\t\tself.apart("another run");\n\t\tself.live.clear();\n'
	replace $rendition $'\t\tOk(Some((super::render_media(&snapshot, &init, query), sources)))' $'\t\tlet text = super::render_media(&snapshot, &init, query);\n\t\t#[cfg(test)]\n\t\tif low_latency.is_none() {\n\t\t\tself.same_playlist(query, &run, &init, &text);\n\t\t}\n\t\tOk(Some((text, sources)))'
	replace $rendition $'\t\tlet (framerate, sample_rate, channel_count) = match &self.config {\n' $'\t\t#[cfg(test)]\n\t\tself.same_timeline(&segments, depth);\n\t\tlet (framerate, sample_rate, channel_count) = match &self.config {\n'
	printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/twin.rs"]\nmod twin;\n' "$up" >>"$hls/$rendition"
	for it in 'master render_live' 'master rendition_uri' 'mpd render_manifest'; do
		read -r file name <<<"$it"
		replace "src/export/$file.rs" "pub(crate) fn $name(" "pub(crate) fn ${name}_alone("
		printf '\n#[cfg(test)]\npub(crate) use super::text::%s;\n#[cfg(not(test))]\npub(crate) use %s_alone as %s;\n' "$name" "$name" "$name" >>"$hls/src/export/$file.rs"
	done
	for it in log text; do
		printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/%s.rs"]\nmod %s;\n' "$up" "$it" "$it" >>"$hls/src/export/mod.rs"
	done
	printf '\n#[cfg(test)]\n#[path = "../%s/lockstep/streams.rs"]\nmod streams;\n' "$up" >>"$hls/src/export/fuzz.rs"
}
patched=$(sha256sum "$0")
if [ "$(cat .tmp/hls/patched 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	scripts
	lockstep
	echo "$patched" >.tmp/hls/patched
fi
