// Floats, ported from rust2. A double is a number, whose operators are JavaScript's. A single is a number that it holds
// exactly, each result rounded to one by `Math.fround`. A double holds the exact sum, product or quotient of two singles
// closely enough that rounding it again gives the single nearest the exact value.
//
// JavaScript doesn't say which bits a NaN has, so the output only has NaNs whose bits nothing reads.

import { type Wide, join, word } from "./wide.ts";

/** Eight bytes that hold a double while its bits are read or written, made on first use so a bundler drops them unused. */
let scratch: DataView | undefined;
const bytes = (): DataView => (scratch ??= new DataView(new ArrayBuffer(8)));
const TWO52 = 4503599627370496;

/** To the nearest integer, half away from 0. */
export function round(x: number): number {
	const t = Math.trunc(x);
	// `x - t` is exact, and NaN for an infinity, which `t` already is.
	return Math.abs(x - t) >= 0.5 ? t + Math.sign(x) : t;
}

/** To the nearest integer, half to even. */
export function roundTiesEven(x: number): number {
	const a = Math.abs(x);
	// Every double from 2^52 up is an integer. Below it, adding 2^52 rounds to one, ties to even.
	if (!(a < TWO52)) return x;
	const r = a + TWO52 - TWO52;
	return x < 0 ? -r : x === 0 ? x : r;
}

/** The lesser, or the one that isn't a NaN. */
export function minNumber(x: number, y: number): number {
	return x !== x || y < x ? y : x;
}

/** The greater, or the one that isn't a NaN. */
export function maxNumber(x: number, y: number): number {
	return x !== x || x < y ? y : x;
}

export function f64ToBits(x: number): Wide {
	if (x !== x) return join(0x7ff80000, 0);
	const view = bytes();
	view.setFloat64(0, x);
	return join(view.getUint32(0), view.getUint32(4));
}

/** The output has this only where nothing reads a NaN's bits. */
export function f64FromBits(a: Wide): number {
	const view = bytes();
	view.setInt32(0, word(a, 1));
	view.setInt32(4, word(a, 0));
	return view.getFloat64(0);
}

export function f32ToBits(x: number): number {
	if (x !== x) return 0x7fc00000;
	const view = bytes();
	view.setFloat32(0, x);
	return view.getUint32(0);
}

/** The output has this only where nothing reads a NaN's bits. */
export function f32FromBits(a: number): number {
	const view = bytes();
	view.setUint32(0, a);
	return view.getFloat32(0);
}

/** 2^27 + 1, which splits a double into two halves whose products are exact: Veltkamp's split. */
const SPLIT = 134217729;

/**
 * `f64::mul_add`: `a * b + c` rounded once, as compiler-builtins' `fma` is. Dekker's
 * product and Knuth's TwoSum make it exact as three doubles, which Boldo and Melquiond's
 * emulation adds with one rounding. Where a step could overflow or lose bits to
 * subnormals, the significands' exact sum rounds instead.
 */
export function f64MulAdd(a: number, b: number, c: number): number {
	const p = a * b;
	const m = Math.abs(p);
	// The split doesn't overflow, the product's exponents sum to at least -970 so its error
	// is a double, and `p + c` doesn't overflow. NaN fails each.
	if (Math.abs(a) < 2 ** 996 && Math.abs(b) < 2 ** 996 && m >= 2 ** -968 && m < 2 ** 1021 && Math.abs(c) < 2 ** 1021) {
		let t = a * SPLIT;
		const ah = t - (t - a);
		const al = a - ah;
		t = b * SPLIT;
		const bh = t - (t - b);
		const bl = b - bh;
		// `p + pl` is `a * b`, and `s + sl` is `p + c`.
		const pl = ah * bh - p + ah * bl + al * bh + al * bl;
		const s = p + c;
		const sl = error(p, c, s);
		const l = sl + pl;
		// Where `s` is inexact, `c` didn't cancel half of `p`, so `s`'s last place is far
		// above the subnormals' and `l`'s odd bit sticks below it.
		return s + odd(l, error(sl, pl, l));
	}
	return mulAddExact(a, b, c);
}

/** The rounding error of `s`, the double nearest `a + b`, exactly: Knuth's TwoSum. */
function error(a: number, b: number, s: number): number {
	const bb = s - a;
	return a - (s - bb) + (b - bb);
}

/**
 * `s + e` rounded to odd, from `s`, its nearest double, and `e`, the exact error: `s`'s odd
 * neighbor toward `e` if `s` is even and `e` isn't 0. The odd last bit records that bits
 * were lost, so a rounding to at least two fewer bits gives what rounding `s + e` would.
 */
function odd(s: number, e: number): number {
	if (e === 0) return s;
	const view = bytes();
	view.setFloat64(0, s);
	return view.getUint32(4) & 1 ? s : step(s, e > 0);
}

/** `x`'s bits moved by one toward +infinity if `up`, from a finite or infinite non-NaN. */
function step(x: number, up: boolean): number {
	if (x === 0) return up ? 5e-324 : -5e-324;
	const view = bytes();
	view.setFloat64(0, x);
	let hi = view.getUint32(0);
	let lo = view.getUint32(4);
	// The magnitude grows if it moves away from zero.
	if (up === x > 0) {
		lo = (lo + 1) >>> 0;
		if (lo === 0) hi++;
	} else {
		if (lo === 0) hi--;
		lo = (lo - 1) >>> 0;
	}
	view.setUint32(0, hi);
	view.setUint32(4, lo);
	return view.getFloat64(0);
}

/** `a * b + c` rounded once from the operands' exact significands. */
function mulAddExact(a: number, b: number, c: number): number {
	// A product that is infinite, NaN, or exactly zero adds as JS's does, and an infinite
	// `c` wins over a product that would only overflow.
	if (!Number.isFinite(a) || !Number.isFinite(b) || a === 0 || b === 0) return a * b + c;
	if (!Number.isFinite(c)) return c;
	const [ma, ea] = significand(a);
	const [mb, eb] = significand(b);
	const [mc, ec] = significand(c);
	const sign = (x: number) => (x < 0 ? -1n : 1n);
	// The sum in units of the lesser term's last place.
	const e = Math.min(ea + eb, ec);
	const n = sign(a) * sign(b) * ((ma * mb) << BigInt(ea + eb - e)) + sign(c) * (mc << BigInt(ec - e));
	// Terms that cancel exactly make +0.0, as rounding to nearest does.
	if (n === 0n) return 0;
	const magnitude = n < 0n ? -n : n;
	const x = e >= 0 ? quotient(magnitude << BigInt(e), 1n) : quotient(magnitude, 1n << BigInt(-e));
	return n < 0n ? -x : x;
}

/** A finite double's magnitude as its integer significand and the power of two that scales it. */
function significand(x: number): [bigint, number] {
	const view = bytes();
	view.setFloat64(0, x);
	const bits = view.getBigUint64(0) & 0x7fff_ffff_ffff_ffffn;
	const biased = Number(bits >> 52n);
	return [biased === 0 ? bits : (bits & 0xf_ffff_ffff_ffffn) | 0x10_0000_0000_0000n, Math.max(biased, 1) - 1075];
}

/**
 * `f32::mul_add`, rounded once as compiler-builtins' `fmaf` is: a double holds `a * b`
 * exactly, and the sum rounded to odd has 29 more bits than a single, so `Math.fround`
 * rounds it as it would the exact sum.
 */
export function f32MulAdd(a: number, b: number, c: number): number {
	const p = a * b;
	const s = p + c;
	return Math.fround(Number.isFinite(s) ? odd(s, error(p, c, s)) : s);
}

/** The `binary` float nearest `num / den`, half to even, built from its bits so nothing rounds twice. */
function quotient(num: bigint, den: bigint): number {
	const bits = 53;
	const bias = 1023;
	const implicit = 1n << BigInt(bits - 1);
	// The power of two that leaves a full significand, or the subnormals' one.
	let e = Math.max(num.toString(2).length - den.toString(2).length - bits, 2 - bias - bits);
	const divide = (): [bigint, bigint, bigint] => {
		const [n, d] = e < 0 ? [num << BigInt(-e), den] : [num, den << BigInt(e)];
		return [n / d, n % d, d];
	};
	let [q, r, d] = divide();
	if (q >= implicit << 1n) {
		e++;
		[q, r, d] = divide();
	}
	if (2n * r > d || (2n * r === d && (q & 1n) === 1n)) q++;
	if (q === implicit << 1n) {
		q = implicit;
		e++;
	}
	const biased = e + bias + bits - 1;
	if (biased >= 2 * bias + 1) return Infinity;
	const field = q < implicit ? q : (BigInt(biased) << BigInt(bits - 1)) | (q - implicit);
	const view = bytes();
	view.setBigUint64(0, field);
	return view.getFloat64(0);
}
