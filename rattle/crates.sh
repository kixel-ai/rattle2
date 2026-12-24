#!/usr/bin/env bash
# crates.sh [PROGRAM]
#
# Prints the folders in rattle/ of the crates that a program is proved with, in order, and then its own. Without one, prints
# the programs that we translate, whose names are their folders in generated/.
set -euo pipefail

case ${1-} in
"") printf '%s\n' spike boundary comb rangemap slab worker wait hls fanout kongest varint moq_wire moq_auth moq_route moq_model moq_track kuic_base kuic_buffer kuic_wire kuic_ids kuic_recovery h264_transform wire_simd moq_archive kodecs_rtmp_wire kodecs_h265 moq_mux_core ;;
spike | comb | h264_transform | rangemap | slab | wait | hls | kodecs_rtmp_wire | kodecs_h265) echo "$1" ;;
boundary) printf '%s\n' clock codec parcel boundary ;;
kongest) printf '%s\n' kio rand_pcg kongest kongest/facade ;;
fanout) printf '%s\n' history fanout ;;
kuic_base) printf '%s\n' rangemap kuic_base ;;
kuic_buffer) printf '%s\n' rangemap kuic_base slab kuic_buffer ;;
kuic_wire) printf '%s\n' rangemap kuic_base kuic_fields kuic_ack kuic_frame kuic_packet kuic_params kuic_wire ;;
kuic_ids) printf '%s\n' kio rangemap kuic_base kuic_fields kuic_ack kuic_frame kuic_cids kuic_tokens kuic_settings kuic_ids ;;
kuic_recovery) printf '%s\n' kio rangemap kuic_base kuic_fields kuic_ack kuic_frame kuic_packet kuic_settings rand_pcg kongest slab kuic_buffer kuic_numbers kuic_resend kuic_sent kuic_timing kuic_probe kuic_spaces kuic_paths kuic_recovery ;;
worker) printf '%s\n' slab worker ;;
wire_simd) printf '%s\n' rangemap kuic_base wire_simd ;;
varint) printf '%s\n' kio paths kixel_net moq_coding varint ;;
moq_auth) printf '%s\n' kio paths kixel_net moq_auth ;;
moq_wire) printf '%s\n' kio paths kixel_net moq_coding moq_ietf moq_lite moq_wire ;;
moq_mux_core) printf '%s\n' rangemap moq_mux_core ;;
moq_archive) printf '%s\n' kio paths kixel_net moq_coding rangemap moq_archive ;;
moq_model) printf '%s\n' kio paths kixel_net moq_coding rangemap moq_data moq_record moq_pace moq_model ;;
moq_track) printf '%s\n' slab rangemap track_parts moq_track ;;
moq_route) printf '%s\n' kio paths kixel_net kixel_route kixel_relay kixel_node moq_coding moq_net moq_route ;;
*)
	echo "crates.sh: $1 isn't a program we translate" >&2
	exit 1
	;;
esac
