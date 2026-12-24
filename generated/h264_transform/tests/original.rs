//! Compares both translations of each function, on vectors and scalar, with the Rust that they were ported from.

use h264_transform::{
    Coefficients, Levels, Qp, forward4x4, quant4x4, satd4x4, scalar_forward4x4, scalar_quant4x4,
    scalar_satd4x4,
};

#[rustfmt::skip]
mod kodecs;

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        it ^ (it >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    /// Any samples, only the least and the most, or a few apart.
    fn samples(&mut self, len: usize) -> Box<[u8]> {
        let (kind, middle) = (self.below(3), 4 + self.below(248) as u8);
        (0..len)
            .map(|_| match kind {
                0 => self.next() as u8,
                1 => 255 * self.below(2) as u8,
                _ => middle - 4 + self.below(8) as u8,
            })
            .collect()
    }
}

fn widened(block: &[i16]) -> [i32; 16] {
    let block: [i16; 16] = block.try_into().expect("a block");
    block.map(i32::from)
}

fn residual(src: &[u8], src_stride: usize, pred: &[u8], pred_stride: usize) -> [i32; 16] {
    std::array::from_fn(|it| {
        let (row, column) = (it / 4, it % 4);
        i32::from(src[row * src_stride + column]) - i32::from(pred[row * pred_stride + column])
    })
}

#[track_caller]
fn compare_levels(coefficients: &Coefficients, qp: u8, skip_dc: bool) {
    let raster = widened(coefficients.raster());
    let mut levels = [0; 16];
    let first = usize::from(skip_dc);
    let nonzero = kodecs::quant4x4(&raster, i32::from(qp), first, &mut levels);
    let check = |ours: Levels| {
        assert_eq!(widened(ours.scan()), levels, "QP {qp} of {raster:?}");
        assert_eq!(ours.nonzero(), nonzero);
    };
    let qp = Qp::try_from(qp).expect("a QP");
    check(quant4x4(coefficients, qp, skip_dc));
    check(scalar_quant4x4(coefficients, qp, skip_dc));
}

#[test]
fn blocks_match_kodecs() {
    let mut random = Random(1);
    for round in 0..if cfg!(miri) { 60 } else { 200_000 } {
        let strides = [4 + random.below(20) as usize, 4 + random.below(20) as usize];
        // They end right after the last row, so that a sanitizer sees a read past the end.
        let [src, pred] = strides.map(|it| random.samples(3 * it + 4));
        let want = kodecs::satd4x4(&src, strides[0], &pred, strides[1]);
        assert_eq!(satd4x4(&src, strides[0], &pred, strides[1]), Some(want));
        assert_eq!(
            scalar_satd4x4(&src, strides[0], &pred, strides[1]),
            Some(want)
        );

        let want = kodecs::forward4x4(&residual(&src, strides[0], &pred, strides[1]));
        let ours = forward4x4(&src, strides[0], &pred, strides[1]).expect("a block");
        assert_eq!(widened(ours.raster()), want);
        let ours = scalar_forward4x4(&src, strides[0], &pred, strides[1]).expect("a block");
        assert_eq!(widened(ours.raster()), want);
        compare_levels(&ours, (round % 52) as u8, random.below(2) == 1);
    }
}

/// The blocks with the largest coefficient at each place, which are where 16 bits have the least left.
#[test]
fn the_largest_coefficients_match_kodecs() {
    const CORE: [[i32; 4]; 4] = [[1, 1, 1, 1], [2, 1, -1, -2], [1, -1, -1, 1], [1, -2, 2, -1]];
    // Each quantizer of each block.
    let all = (0..16 * 2 * 52).map(|it| (it / 104, it / 52 % 2 == 1, (it % 52) as u8));
    let list = include_str!("miri/the_largest_coefficients_match_kodecs.txt");
    for (place, flip, qp) in chosen::made(list, all, |it| it.2.into()) {
        let above = |it: usize| (CORE[place / 4][it / 4] * CORE[place % 4][it % 4] > 0) != flip;
        let src: [u8; 16] = std::array::from_fn(|it| if above(it) { 255 } else { 0 });
        let pred = src.map(|it| 255 - it);
        assert_eq!(
            satd4x4(&src, 4, &pred, 4),
            Some(kodecs::satd4x4(&src, 4, &pred, 4))
        );
        let ours = forward4x4(&src, 4, &pred, 4).expect("a block");
        let want = kodecs::forward4x4(&residual(&src, 4, &pred, 4));
        assert_eq!(widened(ours.raster()), want);
        compare_levels(&ours, qp, false);
    }
}
