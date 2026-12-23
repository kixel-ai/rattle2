#!/usr/bin/env bash
# crates.sh [PROGRAM]
#
# Prints the folders in rattle/ of the crates that a program is proved with, in order, and then its own. Without one, prints
# the programs that we translate, whose names are their folders in generated/.
set -euo pipefail

case ${1-} in
"") printf '%s\n' spike boundary comb rangemap slab wait kongest moq_wire moq_model ;;
spike | comb | rangemap | slab | wait) echo "$1" ;;
boundary) printf '%s\n' clock boundary ;;
kongest) printf '%s\n' kio rand_pcg kongest kongest/facade ;;
moq_wire) printf '%s\n' kio paths kixel_net moq_coding moq_ietf moq_lite moq_wire ;;
moq_model) printf '%s\n' kio paths kixel_net moq_coding rangemap moq_data moq_record moq_pace moq_model ;;
*)
	echo "crates.sh: $1 isn't a program we translate" >&2
	exit 1
	;;
esac
