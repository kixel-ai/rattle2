//! How one subscription's ranges come of what readers want, by hand: `rattle/wants_checks/src/scenes.rt`.

use moq_session::wants_scene;

/// Each scene gives the number of its first check that failed.
#[track_caller]
fn plays(scene: u64) {
    assert_eq!(wants_scene(scene), 0);
}

#[test]
fn a_new_range_is_trimmed_at_both_ends_and_never_split() {
    plays(0);
}

#[test]
fn what_came_already_is_not_asked_for() {
    plays(1);
}

/// Another priority, order or patience is no other range.
#[test]
fn a_range_that_stays_keeps_its_id() {
    plays(2);
}

#[test]
fn too_many_ranges_join_across_the_narrowest_gaps() {
    plays(3);
}

#[test]
fn ranges_without_a_place_join_by_kind() {
    plays(4);
}

#[test]
fn a_live_range_comes_back_where_it_began() {
    plays(5);
}

#[test]
fn an_answer_that_breaks_the_draft_is_an_error() {
    plays(6);
}

#[test]
fn each_loss_is_told_apart() {
    plays(7);
}

#[test]
fn an_open_range_owes_until_the_end() {
    plays(8);
}

#[test]
fn a_known_group_moves_where_a_time_starts() {
    plays(9);
}

/// Nor from a group that isn't there.
#[test]
fn an_answer_without_a_group_says_no_start() {
    plays(10);
}

/// A subscription of an older version has one range, so it is refused at once, and not when the ranges change.
#[test]
fn an_old_version_is_refused() {
    plays(11);
}
