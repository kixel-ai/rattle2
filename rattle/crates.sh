#!/usr/bin/env bash
# crates.sh [PROGRAM]
#
# Prints the folders in rattle/ of the crates that a program is proved with, in order, and then its own. Without one, prints
# the programs that we translate, whose names are their folders in generated/.
set -euo pipefail

case ${1-} in
"") printf '%s\n' spike boundary comb rangemap slab wait hls kongest moq_wire kuic_base moq_archive ;;
spike | comb | rangemap | slab | wait | hls) echo "$1" ;;
boundary) printf '%s\n' clock boundary ;;
kongest) printf '%s\n' kio rand_pcg kongest kongest/facade ;;
kuic_base) printf '%s\n' rangemap kuic_base ;;
moq_wire) printf '%s\n' kio paths kixel_net moq_coding moq_ietf moq_lite moq_wire ;;
moq_archive) printf '%s\n' kio paths kixel_net moq_coding rangemap moq_archive ;;
moq_archive) printf '%s\n' kio paths kixel_net moq_coding rangemap moq_archive ;;
*)
	echo "crates.sh: $1 isn't a program we translate" >&2
	exit 1
	;;
esac
