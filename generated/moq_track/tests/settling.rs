//! What a source that answers for its groups says, and what readers make of that: `rattle/moq_track/src/settling.rt`.

use moq_track::{settled_cases, settled_scene};

/// Each scene gives the number of its first check that failed.
#[track_caller]
fn plays(scene: u64) {
    assert_eq!(settled_scene(scene), 0);
}

/// Older groups are here, and still it waits.
#[test]
fn a_live_reader_waits_until_the_source_says_where_it_starts() {
    plays(0);
}

#[test]
fn another_priority_or_end_keeps_the_place() {
    plays(1);
}

/// One that was only given up may come after all.
#[test]
fn a_skipped_group_stays_skipped() {
    plays(2);
}

#[test]
fn an_old_group_is_lost_for_hasty_readers_only() {
    plays(3);
}

/// What is missing before the end may still come.
#[test]
fn an_end_is_heard_by_who_waits_past_it() {
    plays(4);
}

#[test]
fn another_priority_brings_no_evicted_group_back() {
    plays(5);
}

#[test]
fn a_track_that_ended_can_go_on() {
    plays(6);
}

#[test]
fn nobody_waits_for_a_source_that_stopped_answering() {
    plays(7);
}

#[test]
fn only_whole_groups_count_as_here() {
    plays(8);
}

#[test]
fn live_readers_say_what_they_want_once() {
    plays(9);
}

#[test]
fn who_comes_after_the_answer_starts_at_the_newest_group() {
    plays(10);
}

#[test]
fn a_track_is_over_once_nothing_is_late() {
    plays(11);
}

#[test]
fn an_empty_track_starts_where_the_source_goes_on() {
    plays(12);
}

#[test]
fn a_track_is_over_if_only_groups_too_old_for_all_are_late() {
    plays(13);
}

/// Nor does giving them up as well.
#[test]
fn going_on_brings_no_skipped_group_back() {
    plays(14);
}

/// Nothing else says so if it waits as long as before.
#[test]
fn another_start_wakes_the_reader() {
    plays(15);
}

#[test]
fn going_on_makes_what_was_given_up_late() {
    plays(16);
}

#[test]
fn another_priority_or_end_brings_nothing_back_before_the_start() {
    plays(17);
}

/// The source had none for it, which says nothing of where the newest groups start.
#[test]
fn a_later_end_needs_another_start() {
    plays(18);
}

/// It may have said that it answers long before.
#[test]
fn a_source_hears_of_its_first_reader() {
    plays(19);
}

/// Another group would wake it once more.
#[test]
fn a_start_leaves_no_waker_behind() {
    plays(20);
}

#[test]
fn a_late_first_group_opens_a_gap_of_its_time() {
    plays(21);
}

#[test]
fn a_first_group_past_the_start_opens_a_gap_of_its_time() {
    plays(22);
}

#[test]
fn a_fetched_group_wakes_who_waits_for_any() {
    plays(23);
}

/// Random readers, groups and answers. Nobody gets a group twice, waits for one that is there, or is left waiting once all is
/// settled. Less than 100 says which rule of `settling.rt` was broken.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases are enough")]
fn any_answers_settle_every_reader() {
    let count = if cfg!(debug_assertions) { 1000 } else { 5000 };
    let mut state: u64 = 17;
    let mut next = || {
        // SplitMix64
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = state;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        it ^ (it >> 31)
    };
    for _ in 0..count {
        let script: Vec<u8> = (0..next() % 200).map(|_| next() as u8).collect();
        let hash = settled_cases(&script);
        assert!(hash >= 100, "{hash} from {script:?}");
    }
}
