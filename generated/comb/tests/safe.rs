//! That safe Rust can't make a value which Rattle's proof doesn't cover.

use comb::{Comb, Filter, Tapset, Window, comb, fade, filter, filter_in_place, filter_into};

fn plain(period: usize) -> Filter {
    filter(period, 0.5, Tapset::try_from(0).expect("a tapset"))
}

fn at(old: usize, new: usize, at: usize, n: usize) -> Option<Comb<'static>> {
    comb(fade(plain(old), plain(new), None), at, n)
}

#[test]
fn both_periods_need_their_past() {
    for at_ in 0..60 {
        for (old, new) in [(0, 0), (15, 15), (16, 40), (40, 16)] {
            assert_eq!(
                at(old, new, at_, 9).is_some(),
                at_ >= old.max(new).max(15) + 2
            );
        }
    }
    assert!(at(usize::MAX, 0, usize::MAX, 0).is_none());
    assert!(at(0, usize::MAX - 1, usize::MAX, 0).is_none());
    assert!(at(0, usize::MAX - 2, usize::MAX, usize::MAX).is_some());
}

#[test]
fn a_window_needs_its_overlap() {
    let weights = [0.5; 121];
    for len in 0..=121 {
        assert_eq!(Window::try_from(&weights[..len]).is_ok(), len == 120);
    }
    let window = Window::try_from(&weights[..120]).expect("120 weights");
    for n in [0, 119, 120, 121] {
        let comb = comb(fade(plain(20), plain(30), Some(window)), 32, n);
        assert_eq!(comb.is_some(), n >= 120);
    }
}

#[test]
fn a_short_slice_is_refused_and_kept() {
    let comb = at(15, 15, 17, 10).expect("enough samples");
    let huge = at(15, 15, usize::MAX, usize::MAX).expect("no slice is this long");
    for len in 0..30 {
        let mut buf = vec![1.0; len].into_boxed_slice();
        let mut out = vec![7.0; 10].into_boxed_slice();
        assert_eq!(filter_into(&buf, comb, &mut out).is_ok(), len >= 27);
        assert_eq!(out[..] == [7.0; 10], len < 27);
        assert!(filter_in_place(&mut buf, huge).is_err());
        assert_eq!(filter_in_place(&mut buf, comb).is_ok(), len >= 27);
        assert_eq!(buf.iter().all(|it| *it == 1.0), len < 27);
    }
    let mut out = [7.0; 9];
    assert!(filter_into(&[1.0; 27], comb, &mut out).is_err());
    assert_eq!(out, [7.0; 9]);
}

#[test]
fn only_three_tapsets() {
    for number in 0..=u8::MAX {
        let tapset = Tapset::try_from(number).map(u8::from);
        assert_eq!(tapset, if number < 3 { Ok(number) } else { Err(()) });
    }
}
