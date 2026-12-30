//! That moving 128 bits half by half is the same as bit by bit. These need the solvers, as `nix develop .#tv` has them.

#![expect(clippy::expect_used, reason = "a test fails by it")]

use crate::smt::{self, Answer};
use crate::term::{Op, T, Terms};

/// Has a solver prove each of these goals from its facts.
fn prove(terms: &Terms, goals: &[(&str, Vec<T>, T)]) {
    let questions: Vec<_> = goals
        .iter()
        .map(|(_, facts, goal)| smt::question(terms, facts, *goal))
        .collect();
    let answers = smt::solve(&questions, 60, None).expect("the solvers");
    for ((what, ..), answer) in goals.iter().zip(answers) {
        assert!(matches!(answer, Answer::Proved(_)), "{what}: {answer:?}");
    }
}

/// All of it, for as many bits as a solver can take at once.
#[test]
fn two_halves_move_as_the_whole() {
    let mut terms = Terms::new(64);
    let mut goals = Vec::new();
    for width in [8, 16] {
        for (what, deposit) in [("a deposit", true), ("an extract", false)] {
            let (source, mask) = (terms.variable(width), terms.variable(width));
            let whole = terms.move_bits(source, mask, deposit);
            let halves = terms.move_halves(source, mask, deposit);
            goals.push((what, vec![], terms.equal(whole, halves)));
        }
    }
    prove(&terms, &goals);
}

/// What takes that to 128 bits. Let `count` be how many places the lower half of the mask selects, and `rank` how many more it does up
/// to a place in the upper half. Then the whole's own rank is their sum. So the two are the same if these hold for each place, and if a
/// shift of all that is moved is a shift of each bit. With a `count` of 0 they say the same of the lower half.
#[test]
fn each_step_of_128_bits_is_one_of_64() {
    let mut terms = Terms::new(64);
    let t = &mut terms;
    let (source, count, other) = (t.variable(128), t.variable(128), t.variable(128));
    let (rank, bit) = (t.variable(64), t.variable(1));
    let (most, end) = (t.constant(64, 128), t.constant(64, 64));
    let facts = vec![t.at_most(false, count, most), t.less(false, rank, end)];
    let wide_rank = t.zero_extend(rank, 128);
    let both = t.add(count, wide_rank);

    let whole = t.binary(Op::LShr, source, both);
    let whole = t.extract(whole, 0, 1);
    let half = t.binary(Op::LShr, source, count);
    let half = t.extract(half, 0, 64);
    let half = t.binary(Op::LShr, half, rank);
    let half = t.extract(half, 0, 1);
    let deposit = t.equal(whole, half);

    let whole = t.zero_extend(bit, 128);
    let whole = t.binary(Op::Shl, whole, both);
    let half = t.zero_extend(bit, 64);
    let half = t.binary(Op::Shl, half, rank);
    let half = t.zero_extend(half, 128);
    let half = t.binary(Op::Shl, half, count);
    let extract = t.equal(whole, half);

    let all = t.or(source, other);
    let all = t.binary(Op::Shl, all, count);
    let [first, second] = [source, other].map(|it| t.binary(Op::Shl, it, count));
    let each = t.or(first, second);
    let shift = t.equal(all, each);
    prove(
        &terms,
        &[
            ("a bit to deposit", facts.clone(), deposit),
            ("an extracted bit", facts.clone(), extract),
            ("a shift of two", facts, shift),
        ],
    );
}

/// The whole at 128 bits too, on numbers.
#[test]
fn numbers_of_128_bits_move_alike() {
    let mut state = 0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c835_u128;
    let mut next = || {
        state = state.wrapping_mul(0xda94_2042_e4dd_58b5).rotate_left(41) ^ 1;
        state
    };
    let half = u128::from(u64::MAX);
    let mut masks = vec![0, 1, 1 << 63, 1 << 64, 1 << 127, half, !half, u128::MAX];
    masks.extend((0..100).map(|_| next()));
    masks.extend((0..100).map(|_| next() & next() & next()));
    for mask in masks {
        let source = next();
        let mut terms = Terms::new(64);
        let [a, b] = [source, mask].map(|it| terms.constant(it, 128));
        for deposit in [false, true] {
            let whole = terms.move_bits(a, b, deposit);
            let halves = terms.move_halves(a, b, deposit);
            assert!(terms.known(whole).is_some());
            assert_eq!(
                terms.known(whole),
                terms.known(halves),
                "{source:#x} {mask:#x} {deposit}"
            );
        }
    }
}
