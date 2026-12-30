//! That a term means what the solvers think it does. `Terms` folds and rewrites as it builds, so a goal can be trivial before a solver
//! sees it, and a wrong rewrite would hide a mistake.

use mir2llvm_tv::smt::{self, Answer};
use mir2llvm_tv::term::{Arithmetic, Count, Float, Node, Op, T, Terms, mask};

const OPS: [Op; 11] = [
    Op::Mul,
    Op::UDiv,
    Op::SDiv,
    Op::URem,
    Op::SRem,
    Op::And,
    Op::Or,
    Op::Xor,
    Op::Shl,
    Op::LShr,
    Op::AShr,
];
const COUNTS: [Count; 3] = [Count::Leading, Count::Trailing, Count::Ones];
const ARITHMETIC: [Arithmetic; 3] = [Arithmetic::Add, Arithmetic::Sub, Arithmetic::Mul];

/// SplitMix64, whose numbers are the same each time.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((it ^ (it >> 31)) % end as u64) as usize
    }

    /// Mostly one where something changes.
    fn number(&mut self, width: u32) -> u128 {
        let most = mask(width);
        let it = match self.below(5) {
            0 => 1 << self.below(width as usize),
            1 => most,
            2 => most >> 1,
            3 => self.below(4) as u128,
            _ => self.below(usize::MAX) as u128,
        };
        it & most
    }
}

/// Builds one random expression in two ways: of unknowns, and of the numbers that they stand for.
struct Pair {
    terms: Terms,
    random: Random,
    facts: Vec<T>,
}

impl Pair {
    fn leaf(&mut self, width: u32) -> (T, T) {
        let number = self.random.number(width);
        let number = self.terms.constant(number, width);
        if self.random.below(3) == 0 {
            return (number, number);
        }
        let any = self.terms.variable(width);
        let fact = self.terms.equal(any, number);
        self.facts.push(fact);
        (any, number)
    }

    fn any(&mut self, width: u32, depth: usize) -> (T, T) {
        if depth == 0 {
            return self.leaf(width);
        }
        let own = depth - 1;
        let is_signed = self.random.below(2) == 0;
        let how = ARITHMETIC[self.random.below(3)];
        if width == 1 {
            let other = [1, 8, 16][self.random.below(3)];
            let (a, b) = (self.any(other, own), self.any(other, own));
            let which = self.random.below(8);
            let both = |terms: &mut Terms, a: T, b: T| match which {
                0 => terms.equal(a, b),
                1 => terms.less(is_signed, a, b),
                2 => terms.at_most(is_signed, a, b),
                3 => terms.overflows(how, is_signed, a, b),
                4 => terms.quotient_fits(a, b),
                5 if other > 1 => terms.fits(a, is_signed, other / 2),
                // Whether a cast loses nothing.
                6 if other > 1 => {
                    let low = terms.extract(a, 0, other / 2);
                    let wide = match is_signed {
                        true => terms.sign_extend(low, other),
                        false => terms.zero_extend(low, other),
                    };
                    terms.equal(wide, a)
                }
                _ => {
                    let it = terms.less(is_signed, a, b);
                    terms.not(it)
                }
            };
            return (
                both(&mut self.terms, a.0, b.0),
                both(&mut self.terms, a.1, b.1),
            );
        }
        let (a, b) = (self.any(width, own), self.any(width, own));
        let condition = self.any(1, own);
        let op = OPS[self.random.below(OPS.len())];
        let count = COUNTS[self.random.below(3)];
        let low = self.random.below(width as usize) as u32;
        let factor = self.random.number(width);
        let which = self.random.below(20);
        let both = |terms: &mut Terms, a: T, b: T, condition: T| match which {
            0 => terms.add(a, b),
            1 => terms.sub(a, b),
            2 => terms.times(a, factor),
            3 => terms.count(count, a),
            4 => terms.pick(condition, a, b),
            5 => terms.better(true, is_signed, a, b),
            6 => terms.better(false, is_signed, a, b),
            7 => terms.saturating(how, is_signed, a, b),
            8 => terms.funnel(is_signed, a, b, b),
            9 => {
                let it = terms.extract(a, low, width - low);
                terms.zero_extend(it, width)
            }
            10 => {
                let it = terms.extract(a, 0, width - low);
                terms.sign_extend(it, width)
            }
            11 => {
                let high = terms.extract(a, low, width - low);
                match low {
                    0 => high,
                    _ => {
                        let low = terms.extract(b, 0, low);
                        terms.concat(&[low, high])
                    }
                }
            }
            12 => terms.swap_bytes(a),
            13 => terms.reverse_bits(a),
            14 => terms.absolute(a),
            15 => terms.copy_sign(a, b),
            16 => {
                let (a, b) = (
                    terms.extract(a, 0, width / 2),
                    terms.extract(b, 0, width / 2),
                );
                let wide = [a, b].map(|it| terms.zero_extend(it, width));
                terms.binary(op, wide[0], wide[1])
            }
            _ => terms.binary(op, a, b),
        };
        (
            both(&mut self.terms, a.0, b.0, condition.0),
            both(&mut self.terms, a.1, b.1, condition.1),
        )
    }
}

/// What a term of unknowns has to be, once each of these is a number, is the same term of those numbers.
#[test]
fn rewrites_agree_with_the_solvers() {
    let mut questions = Vec::new();
    for seed in 0..4000 {
        let mut pair = Pair {
            terms: Terms::new(64),
            random: Random(seed),
            facts: Vec::new(),
        };
        let width = [1, 8, 16, 32][pair.random.below(4)];
        let (any, number) = pair.any(width, 1 + seed as usize % 3);
        let goal = pair.terms.equal(any, number);
        assert!(
            !pair.terms.is_false(goal) || !pair.facts.is_empty(),
            "{seed}"
        );
        questions.push(smt::question(&pair.terms, &pair.facts, goal));
    }
    let answers = smt::solve(&questions, 20, None).expect("the solvers answer");
    for (seed, (question, answer)) in questions.iter().zip(answers).enumerate() {
        assert!(
            matches!(answer, Answer::Proved(_)),
            "{seed}: {answer:?}\n{}",
            question.text
        );
    }
}

/// The rules for whole operators, on numbers of 8 bits, beside what the processor gives.
#[test]
fn operators_give_the_right_numbers() {
    let mut numbers: Vec<u8> = (0..=255).step_by(5).collect();
    numbers.extend([1, 2, 3, 4, 7, 8, 9, 126, 127, 128, 129, 252, 253, 254]);
    let mut t = Terms::new(64);
    for &x in &numbers {
        for &y in &numbers {
            let (p, q) = (x as i8, y as i8);
            let (a, b) = (t.constant(x.into(), 8), t.constant(y.into(), 8));
            let is = |t: &Terms, it: T, wanted: u8, what: &str| {
                assert_eq!(t.known(it), Some(wanted.into()), "{what} of {x} and {y}");
            };
            for (how, unsigned, wrapped, saturated, held) in [
                (
                    Arithmetic::Add,
                    x.overflowing_add(y),
                    p.overflowing_add(q),
                    x.saturating_add(y),
                    p.saturating_add(q),
                ),
                (
                    Arithmetic::Sub,
                    x.overflowing_sub(y),
                    p.overflowing_sub(q),
                    x.saturating_sub(y),
                    p.saturating_sub(q),
                ),
                (
                    Arithmetic::Mul,
                    x.overflowing_mul(y),
                    p.overflowing_mul(q),
                    x.saturating_mul(y),
                    p.saturating_mul(q),
                ),
            ] {
                let it = t.overflows(how, false, a, b);
                is(&t, it, unsigned.1.into(), "an unsigned overflow");
                let it = t.overflows(how, true, a, b);
                is(&t, it, wrapped.1.into(), "a signed overflow");
                let it = t.saturating(how, false, a, b);
                is(&t, it, saturated, "an unsigned saturation");
                let it = t.saturating(how, true, a, b);
                is(&t, it, held as u8, "a signed saturation");
            }
            let it = t.add(a, b);
            is(&t, it, x.wrapping_add(y), "add");
            let it = t.sub(a, b);
            is(&t, it, x.wrapping_sub(y), "sub");
            let shift = u32::from(y % 8);
            let by = t.constant(shift.into(), 8);
            for (op, wanted) in [
                (Op::Mul, Some(x.wrapping_mul(y))),
                (Op::UDiv, x.checked_div(y)),
                (Op::URem, x.checked_rem(y)),
                (Op::SDiv, p.checked_div(q).map(|it| it as u8)),
                (Op::SRem, p.checked_rem(q).map(|it| it as u8)),
                (Op::And, Some(x & y)),
                (Op::Or, Some(x | y)),
                (Op::Xor, Some(x ^ y)),
            ] {
                if let Some(wanted) = wanted {
                    let it = t.binary(op, a, b);
                    is(&t, it, wanted, "an operator");
                }
            }
            for (op, wanted) in [
                (Op::Shl, x << shift),
                (Op::LShr, x >> shift),
                (Op::AShr, (p >> shift) as u8),
            ] {
                let it = t.binary(op, a, by);
                is(&t, it, wanted, "a shift");
            }
            let it = t.funnel(true, a, a, b);
            is(&t, it, x.rotate_left(y.into()), "a rotation to the left");
            let it = t.funnel(false, a, a, b);
            is(&t, it, x.rotate_right(y.into()), "a rotation to the right");
            let both = u16::from_be_bytes([x, y]);
            let it = t.funnel(true, a, b, by);
            is(&t, it, ((both << shift) >> 8) as u8, "a funnel to the left");
            let it = t.funnel(false, a, b, by);
            is(&t, it, (both >> shift) as u8, "a funnel to the right");
            let it = t.three_way(false, a, b);
            is(&t, it, x.cmp(&y) as u8, "an unsigned order");
            let it = t.three_way(true, a, b);
            is(&t, it, p.cmp(&q) as u8, "a signed order");
            for (is_signed, least, most) in [
                (false, x.min(y), x.max(y)),
                (true, p.min(q) as u8, p.max(q) as u8),
            ] {
                let it = t.better(true, is_signed, a, b);
                is(&t, it, least, "the least");
                let it = t.better(false, is_signed, a, b);
                is(&t, it, most, "the most");
            }
            let it = t.quotient_fits(a, b);
            is(&t, it, (!(p == i8::MIN && q == -1)).into(), "a quotient");
            let it = t.copy_sign(a, b);
            is(&t, it, x & 127 | y & 128, "a sign");
            let lanes: Vec<T> = (0..9).map(|it| t.constant(it * 3, 8)).collect();
            let index = t.constant((y % 9).into(), 8);
            let it = t.look_up(&lanes, index).expect("it has lanes");
            is(&t, it, y % 9 * 3, "a lane");
        }
        let p = x as i8;
        let a = t.constant(x.into(), 8);
        let is = |t: &Terms, it: T, wanted: u8, what: &str| {
            assert_eq!(t.known(it), Some(wanted.into()), "{what} of {x}");
        };
        let it = t.absolute(a);
        is(&t, it, p.wrapping_abs() as u8, "the size");
        let it = t.reverse_bits(a);
        is(&t, it, x.reverse_bits(), "the reverse");
        for (what, wanted) in
            COUNTS
                .into_iter()
                .zip([x.leading_zeros(), x.trailing_zeros(), x.count_ones()])
        {
            let it = t.count(what, a);
            is(&t, it, wanted as u8, "a count");
        }
        let it = t.fits(a, false, 4);
        is(&t, it, (x < 16).into(), "whether 4 bits hold");
        let it = t.fits(a, true, 4);
        is(
            &t,
            it,
            (-8..8).contains(&p).into(),
            "whether 4 signed bits hold",
        );
        let it = t.is_aligned(a, 8);
        is(&t, it, (x % 8 == 0).into(), "whether 8 divides");
        let both = u16::from_be_bytes([x, 7]);
        let wide = t.constant(both.into(), 16);
        let it = t.swap_bytes(wide);
        assert_eq!(t.known(it), Some(both.swap_bytes().into()));
        let it = t.sign_extend(a, 16);
        assert_eq!(t.known(it), Some((i16::from(p) as u16).into()));
    }
}

/// Give just the operators in `fits_float` their IEEE meanings here. They stay uninterpreted in the solver.
#[test]
fn float_to_integer_bounds() {
    fn value(t: &Terms, it: T) -> f64 {
        match (t.node(it), t.width(it)) {
            (Node::Constant(bits), 32) => f64::from(f32::from_bits(*bits as u32)),
            (Node::Constant(bits), 64) => f64::from_bits(*bits as u64),
            (Node::Unknown("to zero", args), _) => value(t, args[0]).trunc(),
            other => panic!("unexpected float {other:?}"),
        }
    }

    fn holds(t: &Terms, it: T) -> bool {
        match t.node(it) {
            Node::Binary(Op::And, a, b) => holds(t, *a) && holds(t, *b),
            Node::Float(Float::Less, args) => value(t, args[0]) < value(t, args[1]),
            Node::Float(Float::LessOrEqual, args) => value(t, args[0]) <= value(t, args[1]),
            other => panic!("unexpected condition {other:?}"),
        }
    }

    let mut t = Terms::new(64);
    for format in [32, 64] {
        // The predecessor of 2^128 in f32 is its largest finite value, as the bound rounds to infinity.
        let below = |x: f64| match format {
            32 => f64::from((x as f32).next_down()),
            _ => x.next_down(),
        };
        for width in [8, 16, 32, 64, 128] {
            let min = (i128::MIN >> (128 - width)) as f64;
            let end = -min;
            for (x, signed, unsigned) in [
                ((min - 1.0).min(below(min)), false, false),
                (min - 0.5, true, false),
                (min, true, false),
                (-1.0, true, false),
                (-0.5, true, true),
                (-0.0, true, true),
                (0.0, true, true),
                (below(end), true, true),
                (end, false, true),
                (below(2.0 * end), false, true),
                (2.0 * end, false, false),
                (f64::NEG_INFINITY, false, false),
                (f64::INFINITY, false, false),
                (f64::NAN, false, false),
            ] {
                let bits = match format {
                    32 => u128::from((x as f32).to_bits()),
                    _ => u128::from(x.to_bits()),
                };
                let a = t.constant(bits, format);
                for (is_signed, expected) in [(true, signed), (false, unsigned)] {
                    let fits = t.fits_float(a, is_signed, width);
                    assert_eq!(
                        holds(&t, fits),
                        expected,
                        "f{format} {x} to {width} bits, signed={is_signed}"
                    );
                }
            }
        }
    }
}

/// An address and what it ends with are of the module's own width, and a number that this lacks is refused.
#[test]
fn words_of_each_width() {
    for (word, most) in [(32, u64::from(u32::MAX)), (64, u64::MAX)] {
        let mut t = Terms::new(word);
        let base = t.any_word();
        assert_eq!(t.width(base), word);
        for offset in [0, 4, -4, i64::from(i32::MIN), i64::from(i32::MAX)] {
            let address = t.plus(base, offset);
            assert_eq!(t.split_address(address), (base, offset), "{word} bits");
        }
        let last = t.number(most).expect("it fits");
        assert_eq!((t.known(last), t.width(last)), (Some(most.into()), word));
    }
    let why = Terms::new(32).number(1 << 32).expect_err("it is one more");
    assert!(why.contains("32 bits"), "{why}");
}
