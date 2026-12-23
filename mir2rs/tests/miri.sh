#!/usr/bin/env bash
# miri.sh [TEST...]: runs the generated crates' tests in Miri, or only those with these names. `just miri` calls this.
set -euo pipefail

cd "$(dirname "$0")/../.."
# mbx only knows the stable toolchain.
PATH=$(tr ':' '\n' <<<"$PATH" | grep -v mbx | paste -sd:)
export PATH MIRIFLAGS=-Zmiri-strict-provenance CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-target}/miri
unset RUSTC_WRAPPER
cargo miri test -p spike -p boundary -p comb -p rangemap@0.0.0 -p slab -p rattle-slab -p worker -p rattle-worker -p wait -p rattle-wait -p hls -p kongest -p moq_wire -p moq_auth -p moq_route -p moq_model -p rattle-model -p kuic_base --no-run
cargo miri test -p mir2rs --lib --no-run
tests=("$@")
if [ $# = 0 ]; then
	tests=(sum tallies zoo levels operators count_cases crossing_cases deposit_cases digit_cases mask_cases owned_cases remaining_cases reverse_cases)
	tests+=(an_invariant borrows_cross a_callback_keeps time_stops threads_share)
	tests+=(owned_values borrows_of_owned a_shared_borrow markers_are)
	tests+=(crossing_values a_vec_crosses either_side slices_of_a_type a_fieldless)
	tests+=(comb_cases matches_kodecs_on_audio matches_kodecs_on_noise matches_kodecs_on_any_floats)
	tests+=(kongest_cases)
	tests+=(rangemap_cases before_mut_cases upstream_agrees)
	tests+=(sets_cases varint_cases codec_cases)
	tests+=(slab_cases slab_cache_cases evicts_what evicts_for a_pin_keeps a_pin_ends a_shrink_frees quiet_tracks evicts_across a_stale_tail lanes_share trim_leaves writes_keep)
	tests+=(a_piece_is bytes_outlive a_reader_keeps a_socket_fills a_foreign_piece a_frame_is)
	tests+=(worker_cases queue_is_bounded queue_keeps_order queue_between_threads)
	tests+=(a_late_reader a_full_queue a_reader_counts a_reader_starts a_reader_that a_switch_loses an_eviction a_closed_reader)
	tests+=(wait_cases a_write_wakes a_panic_in a_waker_may a_slot_is values_are_compared no_reader_on tasks_on_threads)
	tests+=(hls_cases hls_threads)
	tests+=(both_periods a_window_needs a_short_slice only_three_tapsets)
	tests+=(lite_cases ietf_cases announces_cases clock_cases ledger_cases paths_cases times_cases codes_cases)
	tests+=(objects_cases options_cases ranges_cases requests_cases adverts_cases sessions_cases real_crates_agree messages_come_back unknown_versions)
	tests+=(claims_cases text_cases grant_cases wire_cases lease_cases the_real_crate_agrees answers_are_text)
	tests+=(mesh_cases hub_cases drain_cases tree_cases moved_cases real_routes_agree routers_settle)
	tests+=(hashed_cases sorted_cases delivered_cases skips_cases record_cases expiry_cases pace_cases waking_cases flate_cases peer_cases moq_net_agrees)
	tests+=(frames_come_back a_reset_forgets another_size what_is_not_deflate keeps_the_order takes_any_bytes)
fi
# The runtime's own, where the futex is the one of targets that aren't tested.
if [ $# = 0 ]; then cargo miri test -p mir2rs --lib; fi
# Each is a program of its own, and Miri runs on one core.
# shellcheck disable=SC2016 # The inner Bash expands it.
printf '%s\n' "${tests[@]}" | xargs -P 12 -I{} bash -c '
	output=$(cargo miri test -p spike -p boundary -p comb -p rangemap@0.0.0 -p slab -p rattle-slab -p worker -p rattle-worker -p wait -p rattle-wait -p hls -p kongest -p moq_wire -p moq_auth -p moq_route -p moq_model -p rattle-model -p kuic_base --tests {} 2>&1) || { echo "$output"; exit 1; }
	grep "^test .*ok$" <<<"$output"'
