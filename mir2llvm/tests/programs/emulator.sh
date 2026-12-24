#!/usr/bin/env bash
# emulator.sh FOLDER: starts an Android of its own whose pages have 16 KiB, without a window, and gives it this folder to do its run.sh.
# Nothing stays of it. ANDROID_HOME is what `nix develop .#android` has.
set -euo pipefail

work=$(mktemp -d)
running=
stop() {
	[ -z "$running" ] || kill "$running" 2>/dev/null || true
	[ -z "$running" ] || wait "$running" 2>/dev/null || true
	"$adb" kill-server >/dev/null 2>&1 || true
	rm -rf "$work"
}
adb=$ANDROID_HOME/platform-tools/adb
trap stop EXIT

image=$(cd "$ANDROID_HOME" && echo system-images/*/*/*/)
arch=$(basename "$image")
cpu=arm64
[ "$arch" = x86_64 ] && cpu=x86_64
export ANDROID_USER_HOME=$work ANDROID_AVD_HOME=$work ANDROID_EMULATOR_HOME=$work
# Neither another emulator nor another adb of this host is in the way.
port=$((5600 + $$ % 40 * 2))
export ANDROID_ADB_SERVER_PORT=$((15000 + $$ % 1000))
mkdir "$work/own.avd"
printf 'path=%s\ntarget=android\n' "$work/own.avd" >"$work/own.ini"
cat >"$work/own.avd/config.ini" <<END
abi.type=$arch
hw.cpu.arch=$cpu
hw.cpu.ncore=2
hw.ramSize=2048
disk.dataPartition.size=2G
image.sysdir.1=$image
tag.id=google_apis_ps16k
END

"$ANDROID_HOME/emulator/emulator" -avd own -port "$port" -no-window -no-audio -no-snapshot -no-boot-anim -no-metrics \
	-gpu swiftshader_indirect >"$work/log" 2>&1 &
running=$!
on() { "$adb" -s "emulator-$port" "$@"; }
timeout 300 "$adb" -s "emulator-$port" wait-for-device || {
	tail -20 "$work/log"
	exit 1
}
there=/data/local/tmp/mir2llvm
on shell "until mkdir -p $there; do sleep 1; done" >/dev/null
page=$(on shell getconf PAGE_SIZE | tr -d '\r')
[ "$page" = 16384 ] || {
	echo "its pages have $page bytes, and not 16384"
	exit 1
}
on push "$1/." "$there" >/dev/null
on shell "cd $there && chmod +x ./* && sh ./run.sh"
