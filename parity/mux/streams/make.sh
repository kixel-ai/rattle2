#!/usr/bin/env bash
# make.sh
#
# Makes the streams here: eight small pictures of each size and codec, with a keyframe every four, in Annex B with delimiters or
# in IVF. `src/streams.rs` joins those of a codec, so that the size changes at a keyframe. Ours are of ffmpeg 9.0.2 and libaom
# 3.15.2:
#
#   nix shell nixpkgs#{ffmpeg-headless,libaom} --command parity/mux/streams/make.sh
set -euo pipefail

streams=$(cd "$(dirname "$0")" && pwd)
# encode NAME SIZE ARGUMENTS...
encode() {
	ffmpeg -y -v error -f lavfi -i "testsrc=size=$2:rate=25" -frames:v 8 -g 4 -pix_fmt yuv420p "${@:3}" -bitexact "$streams/$1"
}
# The last two aren't whole blocks, so that they are cropped.
for size in 320x240 640x360 322x182; do
	encode "$size.h264" "$size" -c:v libx264 -preset ultrafast -crf 51 -x264-params aud=1:repeat-headers=1:bframes=0
	encode "$size.h265" "$size" -c:v libx265 -preset ultrafast -crf 51 -x265-params aud=1:repeat-headers=1:log-level=error:info=0
	encode "vp8-$size.ivf" "$size" -c:v libvpx -b:v 50k -crf 60 -deadline realtime -cpu-used 8
	encode "vp9-$size.ivf" "$size" -c:v libvpx-vp9 -b:v 0 -crf 63 -deadline realtime -cpu-used 8
	encode "av1-$size.ivf" "$size" -c:v libaom-av1 -crf 63 -cpu-used 8 -usage realtime
done
# Fields, and more bits and chroma.
encode interlaced.h264 320x240 -c:v libx264 -preset ultrafast -crf 51 -flags +ildct -x264-params aud=1:repeat-headers=1:tff=1
encode high10.h265 322x182 -pix_fmt yuv444p10le -c:v libx265 -preset ultrafast -crf 51 -x265-params aud=1:repeat-headers=1:log-level=error:info=0
# Frames that are smaller than their sequence says.
ffmpeg -v error -f lavfi -i testsrc=size=640x360:rate=25 -frames:v 8 -pix_fmt yuv420p -strict -1 -f yuv4mpegpipe - |
	aomenc --rt --cpu-used=8 --kf-max-dist=4 --lag-in-frames=0 --end-usage=q --cq-level=63 --resize-mode=1 --resize-denominator=12 \
		--resize-kf-denominator=13 --quiet --ivf -o "$streams/av1-resized.ivf" -
