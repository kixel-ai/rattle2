#!/usr/bin/env bash
# crates.sh [PROGRAM]
#
# Prints the folders of the crates that a program is proved with, in order, or without one, the programs we translate.
set -euo pipefail

case ${1-} in
"") printf '%s\n' spike boundary comb moq_wire ;;
spike | comb) echo "rattle/$1" ;;
boundary) printf 'rattle/%s\n' clock boundary ;;
moq_wire) printf 'rattle/%s\n' kio paths kixel_net moq_coding moq_ietf moq_lite moq_wire ;;
*)
	echo "crates.sh: $1 isn't a program we translate" >&2
	exit 1
	;;
esac
