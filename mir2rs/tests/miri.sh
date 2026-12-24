#!/usr/bin/env bash
# miri.sh [TEST...]: runs the generated crates' tests in Miri, or only those with these names. `just miri` calls this.
set -euo pipefail

cd "$(dirname "$0")/../.."
# mbx only knows the stable toolchain.
PATH=$(tr ':' '\n' <<<"$PATH" | grep -v mbx | paste -sd:)
export PATH MIRIFLAGS=-Zmiri-strict-provenance CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-target}/miri
unset RUSTC_WRAPPER
cargo miri test -p spike -p boundary -p comb -p rangemap@0.0.0 -p slab -p rattle-slab -p worker -p rattle-worker -p wait -p rattle-wait -p hls -p fanout -p kongest -p moq_wire -p moq_auth -p moq_route -p moq_model -p rattle-model -p moq_track -p rattle-track -p kuic_base -p kuic_buffer -p rattle-kuic-buffer -p kuic_wire -p kuic_ids -p qmux -p h264_transform -p wire_simd -p moq_archive -p kodecs_rtmp_wire -p kodecs_h265 -p moq_mux_core -p rattle-mux --no-run
cargo miri test -p mir2rs --lib --no-run
tests=("$@")
if [ $# = 0 ]; then
	tests=(sum tallies zoo levels operators count_cases crossing_cases deposit_cases digit_cases mask_cases owned_cases remaining_cases reverse_cases vectors)
	tests+=(an_invariant borrows_cross a_callback_keeps time_stops threads_share)
	tests+=(owned_values borrows_of_owned a_shared_borrow markers_are)
	tests+=(crossing_values a_vec_crosses either_side slices_of_a_type a_fieldless)
	tests+=(values_cases values_agree a_borrowed_value a_callback_owns a_plain_struct an_error_can a_stand_in)
	tests+=(comb_cases matches_kodecs_on_audio matches_kodecs_on_noise matches_kodecs_on_any_floats)
	tests+=(kongest_cases)
	tests+=(rangemap_cases before_mut_cases upstream_agrees)
	tests+=(sets_cases varint_cases codec_cases frames_cases writes_cases packets_cases parameters_cases)
	tests+=(queue_cases state_cases generator_cases token_cases setting_cases rate_cases siphash_cases siphash_published siphash_crate)
	tests+=(pair_cases golden_ handshake_timeout streams_carry reset_stream_at datagram_limits records_order negotiates_the waits_drain late_writer unflushed_ends a_late_probe)
	tests+=(assembler_cases send_buffer_cases assembler_is_a_map send_buffer_is_a_map gaps_cost_no_more idle_streams_free busy_streams_free)
	tests+=(slab_cases slab_cache_cases evicts_what evicts_for a_pin_keeps a_pin_ends a_shrink_frees quiet_tracks evicts_across a_stale_tail lanes_share trim_leaves writes_keep)
	tests+=(a_piece_is bytes_outlive a_reader_keeps a_socket_fills a_foreign_piece a_frame_is)
	tests+=(worker_cases queue_is_bounded queue_keeps_order queue_between_threads)
	tests+=(a_late_reader a_full_queue a_reader_counts a_reader_starts a_reader_that a_switch_loses an_eviction a_closed_reader)
	tests+=(wait_cases a_write_wakes a_panic_in a_waker_may a_slot_is values_are_compared no_reader_on tasks_on_threads)
	tests+=(hls_cases hls_threads)
	tests+=(fanout_cases a_simple_log threads_read threads_miss threads_join)
	tests+=(both_periods a_window_needs a_short_slice only_three_tapsets)
	tests+=(lite_cases ietf_cases announces_cases clock_cases ledger_cases paths_cases times_cases codes_cases)
	tests+=(objects_cases options_cases ranges_cases requests_cases adverts_cases sessions_cases real_crates_agree messages_come_back unknown_versions message_cases values_cross a_datagram_is)
	tests+=(keys_cases folded_cases tables_cases indexes_cases writes_cases loads_cases cuts_cases moq_agrees names_come_back a_loader_is a_slow_store an_object_is a_hole_is only_a_key a_cutter_waits frames_of_nothing)
	tests+=(claims_cases text_cases grant_cases wire_cases lease_cases the_real_crate_agrees answers_are_text)
	tests+=(transform_cases blocks_match the_largest_coefficients only_52 a_block_needs)
	tests+=(varint_run_cases xor_cases the_examples_of varints_of_every the_example_of the_packet_number masks_of_every)
	tests+=(mesh_cases hub_cases drain_cases tree_cases moved_cases real_routes_agree routers_settle)
	tests+=(hashed_cases sorted_cases delivered_cases skips_cases record_cases expiry_cases pace_cases waking_cases flate_cases peer_cases moq_net_agrees)
	tests+=(engine_cases cache_cases all_that whoever_parked a_dropped_engine the_last_waker an_evicted a_late_group never_costs nothing_happens gaps_never what_is_remembered a_long_group small_groups a_head_of a_closed_session)
	tests+=(frames_come_back a_reset_forgets another_size what_is_not_deflate keeps_the_order takes_any_bytes)
	tests+=(amf0_cases handshake_cases chunks_cases serializer_cases stream_cases real_rtmp_agrees real_h265_agrees)
	tests+=(h265_sets_come a_unit_over)
	tests+=(annexb_cases av1_cases fmp4_cases moq_mux_agrees mux_annexb mux_av1 mux_fmp4 mux_times)
fi
# The runtime's own, where the futex is the one of targets that aren't tested.
if [ $# = 0 ]; then cargo miri test -p mir2rs --lib; fi
# Miri runs the SSE2 of an x86-64 host. This is the loops that a target without vectors gets.
if [ $# = 0 ]; then RUSTFLAGS="--cfg mir2rs_scalar" cargo miri test -p h264_transform -p wire_simd --test interpreter; fi
# Each is a program of its own, and Miri runs on one core.
# shellcheck disable=SC2016 # The inner Bash expands it.
printf '%s\n' "${tests[@]}" | xargs -P 12 -I{} bash -c '
	output=$(cargo miri test -p spike -p boundary -p comb -p rangemap@0.0.0 -p slab -p rattle-slab -p worker -p rattle-worker -p wait -p rattle-wait -p hls -p fanout -p kongest -p moq_wire -p moq_auth -p moq_route -p moq_model -p rattle-model -p moq_track -p rattle-track -p kuic_base -p kuic_buffer -p rattle-kuic-buffer -p kuic_wire -p kuic_ids -p qmux -p h264_transform -p wire_simd -p moq_archive -p kodecs_rtmp_wire -p kodecs_h265 -p moq_mux_core -p rattle-mux --tests {} 2>&1) || { echo "$output"; exit 1; }
	grep "^test .*ok$" <<<"$output"'
