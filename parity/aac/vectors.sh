#!/usr/bin/env bash
# Gets some conformance streams of ISO/IEC 14496-26 from FFmpeg's test suite into `.tmp/aac/vectors`, decodes them with FFmpeg, and
# then with oxideav-aac, once as it is and once with our kernels in it.
set -euo pipefail

cd "$(dirname "$0")/../.."
out=.tmp/aac/vectors
mkdir -p "$out"
ffmpeg=$(nix build --no-link --print-out-paths --inputs-from . 'nixpkgs#ffmpeg.bin')/bin/ffmpeg
for name in al04_44 al05_44 al06_44 al07_96 al17_44 al18_44 al_sbr_cm_48_2 al_sbr_sr_48_2_fsaac48 al_sbr_ps_06_new; do
	[ -f "$out/$name.f32" ] && continue
	curl -sSf --max-time 120 -o "$out/$name.mp4" "https://fate-suite.ffmpeg.org/aac/$name.mp4"
	"$ffmpeg" -v error -y -i "$out/$name.mp4" -c copy -f adts "$out/$name.aac"
	"$ffmpeg" -v error -y -i "$out/$name.aac" -c:a pcm_f32le -f f32le "$out/$name.f32.part"
	mv "$out/$name.f32.part" "$out/$name.f32"
done
cargo run --release -q --manifest-path parity/aac/Cargo.toml -- vectors "$out"
