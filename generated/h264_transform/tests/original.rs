//! Compares every translation of each function, on vectors, on four blocks at once and scalar, with the Rust that they were ported from.

use h264_transform::{
    Coefficients, Levels, Qp, forward4x4, forward16x4, quant4x4, quant16x4, satd4x4, satd16x4,
    satd16x16, scalar_forward4x4, scalar_quant4x4, scalar_satd4x4,
};

#[rustfmt::skip]
mod kodecs;

/// Whether to take few inputs, as Miri does and a build without optimizations. `snek test` sets the variable.
const IS_SMOKE: bool = cfg!(miri) || option_env!("SNEK_SMOKE").is_some();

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
    for round in 0..if IS_SMOKE { 60 } else { 200_000 } {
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

#[test]
fn strips_and_macroblocks_match_kodecs() {
    let mut random = Random(2);
    for round in 0..if IS_SMOKE { 6 } else { 20_000 } {
        let strides = [
            16 + random.below(20) as usize,
            16 + random.below(20) as usize,
        ];
        let [src, pred] = strides.map(|it| random.samples(15 * it + 16));
        let at = |row: usize, across: usize| {
            let [src_from, pred_from] = strides.map(|it| 4 * row * it + 4 * across);
            (&src[src_from..], &pred[pred_from..])
        };
        let mut total = 0;
        for row in 0..4 {
            // They end right after the strip, so that a sanitizer sees a read past the end.
            let [src, pred]: [Box<[u8]>; 2] = [(&src, strides[0]), (&pred, strides[1])]
                .map(|(it, stride)| it[4 * row * stride..][..3 * stride + 16].into());
            let want: [u32; 4] = std::array::from_fn(|it| {
                let (src, pred) = at(row, it);
                kodecs::satd4x4(src, strides[0], pred, strides[1])
            });
            total += want.iter().sum::<u32>();
            let costs = satd16x4(&src, strides[0], &pred, strides[1]);
            assert_eq!(costs, Some(want));

            let strip = forward16x4(&src, strides[0], &pred, strides[1]).expect("a strip");
            let qp = (round % 52) as u8;
            let skip_dc = random.below(2) == 1;
            let levels = quant16x4(strip, Qp::try_from(qp).expect("a QP"), skip_dc);
            for (it, (coefficients, levels)) in strip.iter().zip(&levels).enumerate() {
                let (src, pred) = at(row, it);
                let want = kodecs::forward4x4(&residual(src, strides[0], pred, strides[1]));
                assert_eq!(widened(coefficients.raster()), want);
                let mut scan = [0; 16];
                let nonzero =
                    kodecs::quant4x4(&want, i32::from(qp), usize::from(skip_dc), &mut scan);
                assert_eq!(widened(levels.scan()), scan, "QP {qp} of {want:?}");
                assert_eq!(levels.nonzero(), nonzero);
            }
        }
        let cost = satd16x16(&src, strides[0], &pred, strides[1]);
        assert_eq!(cost, Some(total));
    }
}

/// The blocks with the largest coefficient at each place, which are where 16 bits have the least left.
#[test]
fn the_largest_coefficients_match_kodecs() {
    const CORE: [[i32; 4]; 4] = [[1, 1, 1, 1], [2, 1, -1, -2], [1, -1, -1, 1], [1, -2, 2, -1]];
    // Each quantizer of each block.
    let all = (0..16 * 2 * 52).map(|it| (it / 104, it / 52 % 2 == 1, (it % 52) as u8));
    // Miri has the first and the last, which reach the same code as all.
    for (place, flip, qp) in all.step_by(if cfg!(miri) { 16 * 2 * 52 - 1 } else { 1 }) {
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

        // The same block at all 16 places of a macroblock, where the sum has the least left too.
        let all = |block: &[u8; 16]| -> [u8; 256] {
            std::array::from_fn(|it| block[it / 16 % 4 * 4 + it % 4])
        };
        let (wide_src, wide_pred) = (all(&src), all(&pred));
        let cost = kodecs::satd4x4(&src, 4, &pred, 4);
        assert_eq!(satd16x4(&wide_src, 16, &wide_pred, 16), Some([cost; 4]));
        assert_eq!(satd16x16(&wide_src, 16, &wide_pred, 16), Some(16 * cost));
        for it in &forward16x4(&wide_src, 16, &wide_pred, 16).expect("a strip") {
            assert_eq!(it.raster(), ours.raster());
        }
    }
}
