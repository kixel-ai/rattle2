//! `forward4x4`, `quant4x4` and `satd4x4` of `kodecs-h264/src/encode/transform.rs`, with what they use of
//! `decode/transform.rs` and `decode/tables.rs`, as they are at
//! https://github.com/moq-dev/kodecs/tree/df83e17e3e0e6193c0e7d907cd8e5b763989aae9, whose license is
//! `rattle/h264_transform/LICENSE`.

/// The 4x4 zig-zag scan (Table 8-13, frame): scan position to raster index.
pub const ZIGZAG: [u8; 16] = [0, 1, 4, 8, 5, 2, 3, 6, 9, 12, 13, 10, 7, 11, 14, 15];

/// Which column of [`NORM_ADJUST`] each raster position of a 4x4 block takes.
pub const NORM_CLASS: [u8; 16] = [0, 2, 0, 2, 2, 1, 2, 1, 0, 2, 0, 2, 2, 1, 2, 1];

/// The quantization multipliers by `qP % 6` and coefficient class, as `NORM_CLASS` numbers
/// them: `2^15 / (LevelScale4x4 / 16)` scaled by the core transform's norms, so that a level
/// times the decoder's scale gives back the coefficient.
pub const QUANT: [[i32; 3]; 6] = [
	[13107, 5243, 8066],
	[11916, 4660, 7490],
	[10082, 4194, 6554],
	[9362, 3647, 5825],
	[8192, 3355, 5243],
	[7282, 2893, 4559],
];

/// `A c A` with the 4x4 Hadamard matrix (8-320).
pub fn hadamard4(c: &[i32; 16]) -> [i32; 16] {
	let mut t = [0i32; 16];
	for i in 0..4 {
		let r = &c[4 * i..4 * i + 4];
		t[4 * i] = r[0] + r[1] + r[2] + r[3];
		t[4 * i + 1] = r[0] + r[1] - r[2] - r[3];
		t[4 * i + 2] = r[0] - r[1] - r[2] + r[3];
		t[4 * i + 3] = r[0] - r[1] + r[2] - r[3];
	}
	let mut f = [0i32; 16];
	for j in 0..4 {
		let c = [t[j], t[4 + j], t[8 + j], t[12 + j]];
		f[j] = c[0] + c[1] + c[2] + c[3];
		f[4 + j] = c[0] + c[1] - c[2] - c[3];
		f[8 + j] = c[0] - c[1] - c[2] + c[3];
		f[12 + j] = c[0] - c[1] + c[2] - c[3];
	}
	f
}

/// The 4x4 forward core transform `Cf X Cf^T` of a residual in raster order, the inverse of
/// [`add4x4`](crate::decode::transform::add4x4) up to the scaling quantization folds in.
pub fn forward4x4(r: &[i32; 16]) -> [i32; 16] {
	let mut t = [0i32; 16];
	for i in 0..4 {
		let x = &r[4 * i..4 * i + 4];
		let (a, b, c, d) = (x[0] + x[3], x[1] + x[2], x[1] - x[2], x[0] - x[3]);
		t[4 * i] = a + b;
		t[4 * i + 1] = 2 * d + c;
		t[4 * i + 2] = a - b;
		t[4 * i + 3] = d - 2 * c;
	}
	let mut w = [0i32; 16];
	for j in 0..4 {
		let (x0, x1, x2, x3) = (t[j], t[4 + j], t[8 + j], t[12 + j]);
		let (a, b, c, d) = (x0 + x3, x1 + x2, x1 - x2, x0 - x3);
		w[j] = a + b;
		w[4 + j] = 2 * d + c;
		w[8 + j] = a - b;
		w[12 + j] = d - 2 * c;
	}
	w
}

/// Quantizes `value` with multiplier `quant` and `bits` of shift, rounding a third of a step
/// up, as intra blocks favour.
fn quantize(value: i32, quant: i32, bits: u32) -> i32 {
	let magnitude = ((i64::from(value.unsigned_abs()) * i64::from(quant) + (1i64 << bits) / 3) >> bits) as i32;
	if value < 0 { -magnitude } else { magnitude }
}

/// Quantizes a 4x4 block's coefficients `w` (raster order) at `qp` into `levels` in scan order
/// from scan position `first`, which the decoder's
/// [`scale`](crate::decode::transform::scale) takes back, returning the non-zero count.
pub fn quant4x4(w: &[i32; 16], qp: i32, first: usize, levels: &mut [i32; 16]) -> u8 {
	*levels = [0; 16];
	let bits = 15 + (qp / 6) as u32;
	let row = &QUANT[(qp % 6) as usize];
	let mut count = 0;
	for i in first..16 {
		let at = ZIGZAG[i] as usize;
		let level = quantize(w[at], row[NORM_CLASS[at] as usize], bits);
		levels[i - first] = level;
		count += u8::from(level != 0);
	}
	count
}

/// The sum of absolute Hadamard-transformed differences of a 4x4 block, halved: a closer
/// estimate of the bits a residual costs than its plain sum of absolute differences.
pub fn satd4x4(src: &[u8], src_stride: usize, pred: &[u8], pred_stride: usize) -> u32 {
	let mut d = [0i32; 16];
	for y in 0..4 {
		for x in 0..4 {
			d[4 * y + x] = i32::from(src[y * src_stride + x]) - i32::from(pred[y * pred_stride + x]);
		}
	}
	let sum: u32 = hadamard4(&d).iter().map(|v| v.unsigned_abs()).sum();
	sum.div_ceil(2)
}
