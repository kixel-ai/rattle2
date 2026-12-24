#!/usr/bin/env bash
# make.sh
#
# Makes the init segments here: a second of a test picture and of a tone in each codec, as each packager writes them, up to the
# first fragment. Ours are of ffmpeg 9.0.2, Shaka Packager 3.9.3, GPAC 26.07 and Bento4 1.6.0-641, which `nix shell` has:
#
#   nix shell nixpkgs#{ffmpeg-headless,shaka-packager,gpac,bento4} --command parity/mux/inits/make.sh
set -euo pipefail

inits=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

encode() { ffmpeg -y -v error "$@"; }
picture=(-f lavfi -i testsrc=size=320x180:rate=25:duration=1)
tone=(-f lavfi -i sine=frequency=440:sample_rate=48000:duration=1)
encode "${picture[@]}" -pix_fmt yuv420p -c:v libx264 -preset ultrafast -vf setsar=4/3 h264.mp4
encode "${picture[@]}" -pix_fmt yuv420p -c:v libx265 -preset ultrafast -x265-params log-level=error -tag:v hvc1 hevc.mp4
encode "${picture[@]}" -pix_fmt yuv420p -c:v libvpx-vp9 -cpu-used 8 -deadline realtime vp9.mp4
encode "${picture[@]}" -pix_fmt yuv420p -c:v libsvtav1 -preset 12 av1.mp4
encode "${tone[@]}" -c:a aac aac.mp4
encode "${tone[@]}" -c:a libopus opus.mp4
encode "${tone[@]}" -c:a flac -strict -2 flac.mp4
encode "${tone[@]}" -c:a ac3 ac3.mp4
encode "${tone[@]}" -c:a eac3 eac3.mp4
encode "${picture[@]}" "${tone[@]}" -pix_fmt yuv420p -c:v libx264 -preset ultrafast -c:a aac both.mp4

for codec in h264 hevc vp9 av1 aac opus flac ac3 eac3; do
	kind=video
	case $codec in aac | opus | flac | ac3 | eac3) kind=audio ;; esac
	flags=cmaf+empty_moov+default_base_moof
	# Their record is in the first packet.
	case $codec in ac3 | eac3) flags+=+delay_moov ;; esac
	encode -i "$codec.mp4" -c copy -movflags "$flags" -strict -2 "ffmpeg-$codec.mp4"
	packager "in=$codec.mp4,stream=$kind,init_segment=shaka-$codec.mp4,segment_template=\$Number\$.m4s"
	mp4fragment "$codec.mp4" "bento-$codec.mp4"
	MP4Box -dash 1000 -profile live -out "$codec/x.mpd" "$codec.mp4"
	mv "$codec/${codec}_dashinit.mp4" "gpac-$codec.mp4"
done
MP4Box -dash 1000 -profile live -out both/x.mpd both.mp4
mv both/both_dashinit.mp4 gpac-both.mp4
encode -i aac.mp4 -c copy -metadata:s:a:0 language=ger -f dash dash.mpd
mv init-stream0.m4s ffmpeg-dash.mp4

python3 -I - "$inits" {ffmpeg,shaka,gpac,bento}-*.mp4 <<-'PYTHON'
	import pathlib, sys

	folder, *files = sys.argv[1:]
	for file in files:
	    data, end = pathlib.Path(file).read_bytes(), 0
	    while data[end + 4 : end + 8] in (b"ftyp", b"free", b"moov"):
	        end += int.from_bytes(data[end : end + 4])
	    pathlib.Path(folder, file).write_bytes(data[:end])
PYTHON
