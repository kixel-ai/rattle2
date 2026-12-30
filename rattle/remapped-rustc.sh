#!/usr/bin/env bash
# remapped-rustc.sh FOLDER SOURCE CARGO_HOME
#
# Writes FOLDER/rustc, which gives Cargo's home, the toolchain and SOURCE fixed names in what rustc makes. So a program that is built in
# another folder has the same bytes. AnTT keeps a hash of the flags that Cargo has, and the paths of a run would change it. So only rustc
# gets these.
# Cargo names files by the folder that it is given, so both have to be the real ones, without links.
set -euo pipefail

[ $# = 3 ] || {
	echo "usage: $0 FOLDER SOURCE CARGO_HOME" >&2; exit 2
}
mkdir -p "$1"
printf '#!%s\nexec %q "$@" %q %q %q\n' "$BASH" "$(command -v rustc)" \
	"--remap-path-prefix=$3=/cargo" \
	"--remap-path-prefix=$(rustc --print sysroot)=/rust" \
	"--remap-path-prefix=$(realpath "$2")=/rattle" >"$1/rustc"
chmod +x "$1/rustc"
