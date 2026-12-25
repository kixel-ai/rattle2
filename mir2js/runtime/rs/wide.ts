// Integers of 64 and 128 bits, ported from rust2. Each is a plain number while JavaScript holds it exactly, which is up to
// 2^53 - 1 in magnitude, and an immutable object of 32-bit limbs past that. So each value has one form only.
//
// Arithmetic stays in numbers while its result does. Past that it computes on limbs, several times faster than through a
// `bigint`: sums, differences, comparisons, casts, products of 64-bit values or of two numbers, and division by a divisor
// below 2^32. The rest goes through `bigint`s.
//
// Each function takes the type's sign, and its width where both widths share the function. A type's own takes the path of
// plain numbers itself where it is hot, small enough for an engine to inline.

import { DEBUG, fail } from "./debug.ts";
import { countOnes, reverseBits, swapBytes } from "./small.ts";

/** A 64-bit integer past 2^53 - 1 in magnitude. `lo` is a uint32, and `hi` an int32 if the type is signed, else a uint32. */
export type Limbs64 = { readonly hi: number; readonly lo: number };
/** A 128-bit integer past 2^53 - 1 in magnitude. */
export type Limbs128 = { readonly hi: number; readonly w2: number; readonly w1: number; readonly lo: number };
export type Limbs = Limbs64 | Limbs128;

/** An integer of 64 or 128 bits. */
export type Wide = number | Limbs;

/** A wide integer's value as a number: exact up to 2^53 in magnitude, rounded past it. */
function approx(v: Limbs): number {
	return "w1" in v ? ((v.hi * 4294967296 + v.w2) * 4294967296 + v.w1) * 4294967296 + v.lo : v.hi * 4294967296 + v.lo;
}

// Limbs and bigints trade through this buffer, as little-endian bytes: a store of each limb
// and one load is several times faster than a shift and an add per limb, and a store of a
// bigint wraps it into 64 bits as `BigInt.asUintN` does.
const bridge = /* @__PURE__ */ new DataView(/* @__PURE__ */ new ArrayBuffer(16));

/** A `bigint` as an integer of this type. One that the type doesn't have throws. */
export function fromBigInt(value: bigint, bits: number, signed: boolean): Wide {
	return fitsBig(value, bits, signed) ? one(box(value, bits, signed)) : fail(`${value} isn't an integer of ${bits} bits`);
}

export function toBigInt(value: Wide): bigint {
	return typeof value === "number" ? BigInt(value) : exact(value);
}

/** A wide integer's exact value. */
function exact(v: Limbs): bigint {
	// A top limb below 2^31 reads the same in either sign; above it, only a uint32 holds it.
	if ("w1" in v) {
		bridge.setUint32(0, v.lo, true);
		bridge.setUint32(4, v.w1, true);
		bridge.setUint32(8, v.w2, true);
		bridge.setUint32(12, v.hi, true);
		return ((v.hi < 0x80000000 ? bridge.getBigInt64(8, true) : bridge.getBigUint64(8, true)) << 64n) + bridge.getBigUint64(0, true);
	}
	bridge.setUint32(0, v.lo, true);
	bridge.setUint32(4, v.hi, true);
	return v.hi < 0x80000000 ? bridge.getBigInt64(0, true) : bridge.getBigUint64(0, true);
}

function safe(n: number): boolean {
	return n <= 9007199254740991 && n >= -9007199254740991;
}

/**
 * `a < b` of two integers of one type: numbers, or a wide type's limbs. Each value has one
 * form, so limbs lie past every number, below them if negative and above them if not.
 */
export function lt(a: Wide, b: Wide): boolean {
	if (typeof a === "number") return typeof b === "number" ? a < b : b.hi >= 0;
	return typeof b === "number" ? a.hi < 0 : compareLimbs(a, b) < 0;
}

/** `PartialOrd::le` of integers, by `lt`. */
export function le(a: Wide, b: Wide): boolean {
	return !lt(b, a);
}

/** Whether a number is a safe integer of the sign's range. */
function fits(n: number, signed: boolean): boolean {
	return n <= 9007199254740991 && n >= (signed ? -9007199254740991 : 0);
}

/** Whether `v` is in range of the type. */
function fitsBig(v: bigint, bits: number, signed: boolean): boolean {
	return (signed ? BigInt.asIntN(bits, v) : BigInt.asUintN(bits, v)) === v;
}

/** `v`'s limbs, wrapped into the type's range. */
function box(v: bigint, bits: number, signed: boolean): Limbs {
	bridge.setBigUint64(0, v, true);
	if (bits === 64) return { hi: signed ? bridge.getInt32(4, true) : bridge.getUint32(4, true), lo: bridge.getUint32(0, true) };
	bridge.setBigUint64(8, v >> 64n, true);
	const hi = signed ? bridge.getInt32(12, true) : bridge.getUint32(12, true);
	return { hi, w2: bridge.getUint32(8, true), w1: bridge.getUint32(4, true), lo: bridge.getUint32(0, true) };
}

/** The one form of a value: a number if it is a safe integer. */
function one(v: Limbs): Wide {
	const n = approx(v);
	return safe(n) ? n : v;
}

/** The high half's value from any 32 bits. */
function high(h: number, signed: boolean): number {
	return signed ? h | 0 : h >>> 0;
}

/** The one form of a 64-bit value from its halves: `hi` in the type's sign, `lo` a uint32. */
export function join(hi: number, lo: number): Wide {
	// Rounding keeps the order, so a value past the safe integers still tests past them.
	const n = hi * 4294967296 + lo;
	return safe(n) ? n : { hi, lo };
}

/** A 64-bit value's high half, in the type's sign, read without boxing a number. */
function hiOf(v: Wide): number {
	return typeof v === "number" ? Math.floor(v / 4294967296) : v.hi;
}

/** A 64-bit value's low half, a uint32. */
function loOf(v: Wide): number {
	return typeof v === "number" ? v >>> 0 : v.lo;
}

/** A value's limbs, from a safe integer wrapped into range. */
function limbs64(v: Wide, signed: boolean): Limbs {
	return typeof v !== "number" ? v : { hi: high(Math.floor(v / 4294967296), signed), lo: v >>> 0 };
}

function limbs128(v: Wide, signed: boolean): Limbs128 {
	if (typeof v !== "number") return "w1" in v ? v : fail("64 bits where there should be 128");
	const sign = v < 0 ? -1 : 0;
	return { hi: high(sign, signed), w2: sign >>> 0, w1: Math.floor(v / 4294967296) >>> 0, lo: v >>> 0 };
}

function compareLimbs(a: Limbs, b: Limbs): number {
	if (a.hi !== b.hi) return a.hi < b.hi ? -1 : 1;
	if ("w1" in a && "w1" in b) {
		if (a.w2 !== b.w2) return a.w2 < b.w2 ? -1 : 1;
		if (a.w1 !== b.w1) return a.w1 < b.w1 ? -1 : 1;
	}
	return a.lo === b.lo ? 0 : a.lo < b.lo ? -1 : 1;
}

/** The high half of the full product of two uint32s; its low half is `Math.imul(a, b) >>> 0`. */
function mulHigh(a: number, b: number): number {
	const a0 = a & 0xffff;
	const a1 = a >>> 16;
	const b0 = b & 0xffff;
	const b1 = b >>> 16;
	const p01 = a0 * b1;
	const p10 = a1 * b0;
	const mid = ((a0 * b0) >>> 16) + (p01 & 0xffff) + (p10 & 0xffff);
	return a1 * b1 + (p01 >>> 16) + (p10 >>> 16) + (mid >>> 16);
}

// Which way the last sum left the type's range: 1 past its maximum, -1 below its
// minimum, and 0 not at all.
let overflow = 0;

// A sum of each width is its own function, so a bundle of 64-bit sums leaves out the
// 128-bit limbs. Each limb's carry or borrow is the floor of its sum over 2^32.

/** A 64-bit `a + b`, or `a - b` if `sign` is -1, wrapped into the type's range, setting `overflow`. */
function sum64(a: Wide, b: Wide, sign: number, signed: boolean): Wide {
	const lo = loOf(a) + sign * loOf(b);
	const hi = hiOf(a) + sign * hiOf(b) + Math.floor(lo / 4294967296);
	overflow = outside(hi, signed);
	return join(high(hi, signed), lo >>> 0);
}

/** A 128-bit `a + b`, or `a - b` if `sign` is -1, wrapped into the type's range, setting `overflow`. */
function sum128(a: Wide, b: Wide, sign: number, signed: boolean): Wide {
	const x = limbs128(a, signed);
	const y = limbs128(b, signed);
	const lo = x.lo + sign * y.lo;
	const w1 = x.w1 + sign * y.w1 + Math.floor(lo / 4294967296);
	const w2 = x.w2 + sign * y.w2 + Math.floor(w1 / 4294967296);
	const hi = x.hi + sign * y.hi + Math.floor(w2 / 4294967296);
	overflow = outside(hi, signed);
	return one({ hi: high(hi, signed), w2: w2 >>> 0, w1: w1 >>> 0, lo: lo >>> 0 });
}

/** Which way a top limb, before it wraps, leaves the sign's range: 1 past it, -1 below it, or 0. */
function outside(hi: number, signed: boolean): number {
	return hi > (signed ? 0x7fffffff : 0xffffffff) ? 1 : hi < (signed ? -0x80000000 : 0) ? -1 : 0;
}

/** The type's maximum if `top`, else its minimum. */
function extreme(top: boolean, bits: number, signed: boolean): Wide {
	if (!top && !signed) return 0;
	const hi = signed ? (top ? 0x7fffffff : -0x80000000) : 0xffffffff;
	const rest = top ? 0xffffffff : 0;
	return (bits === 64 ? { hi, lo: rest } : { hi, w2: rest, w1: rest, lo: rest });
}

/** The last sum, `v`, which Rattle proved to have room. A debug build calls this. */
function strict(v: Wide, op: string): Wide {
	if (overflow !== 0) fail(`a ${op} without room`);
	return v;
}

/** A product that Rattle proved to have room. */
function mul(a: Wide, b: Wide, bits: number, signed: boolean): Wide {
	return product(a, b, bits, signed) ?? fail("a product without room");
}

/** The last sum, `v`, clamped to the type's range. */
function saturated(v: Wide, bits: number, signed: boolean): Wide {
	return overflow === 0 ? v : extreme(overflow > 0, bits, signed);
}

/** Whether a wide value is negative: only a signed type's can be. */
function negative(v: Wide): boolean {
	return typeof v === "number" ? v < 0 : v.hi < 0;
}

/** `a * b`, clamped to the type's range: past it, toward the sign the product has. */
function saturatingProduct(a: Wide, b: Wide, bits: number, signed: boolean): Wide {
	return product(a, b, bits, signed) ?? extreme(negative(a) === negative(b), bits, signed);
}

/** A 128-bit `a * b`, wrapped into the type's range. */
function wrappingProduct(a: Wide, b: Wide, signed: boolean): Wide {
	return product(a, b, 128, signed) ?? one(box(exact(limbs128(a, signed)) * exact(limbs128(b, signed)), 128, signed));
}

/**
 * A 64-bit `a * b`, wrapped into the type's range: the low 64 bits of the product are the
 * same in either sign, and come from the halves alone.
 */
function wrappingProduct64(a: Wide, b: Wide, signed: boolean): Wide {
	const xl = loOf(a);
	const yl = loOf(b);
	return join(high(mulHigh(xl, yl) + Math.imul(hiOf(a), yl) + Math.imul(xl, hiOf(b)), signed), Math.imul(xl, yl) >>> 0);
}

/**
 * `a * b`, or `undefined` past the type's range. Neither factor is boxed: 64-bit ones
 * multiply by their halves, as do two safe integers at 128 bits.
 */
function product(a: Wide, b: Wide, bits: number, signed: boolean): Wide | undefined {
	// `+ 0` turns -0 into 0.
	if (typeof a === "number" && typeof b === "number" && safe(a * b)) return a * b + 0;
	if (bits === 64) return product64(a, b, signed);
	if (typeof a === "number" && typeof b === "number") return product128(a, b);
	const v = exact(limbs128(a, signed)) * exact(limbs128(b, signed));
	return fitsBig(v, bits, signed) ? one(box(v, bits, signed)) : undefined;
}

/** A 64-bit product on halves: of the magnitudes, then signed. */
function product64(a: Wide, b: Wide, signed: boolean): Wide | undefined {
	let xh = hiOf(a);
	let xl = loOf(a);
	let yh = hiOf(b);
	let yl = loOf(b);
	const negative = signed && xh < 0 !== yh < 0;
	if (signed && xh < 0) {
		xl = -xl >>> 0;
		xh = (~xh + (xl === 0 ? 1 : 0)) >>> 0;
	}
	if (signed && yh < 0) {
		yl = -yl >>> 0;
		yh = (~yh + (yl === 0 ? 1 : 0)) >>> 0;
	}
	// Two high halves pass 2^64. Otherwise one factor is below 2^32, and its product with
	// the other's high half must be too: past 2^53 that sum rounds, but stays past it.
	if (xh !== 0 && yh !== 0) return undefined;
	const lo = Math.imul(xl, yl) >>> 0;
	const hi = mulHigh(xl, yl) + xh * yl + xl * yh;
	if (!signed) return hi > 0xffffffff ? undefined : join(hi, lo);
	if (!negative) return hi > 0x7fffffff ? undefined : join(hi, lo);
	if (hi > 0x80000000 || (hi === 0x80000000 && lo !== 0)) return undefined;
	const nlo = -lo >>> 0;
	return join((~hi + (nlo === 0 ? 1 : 0)) | 0, nlo);
}

/**
 * The product of two safe integers past 2^53, as 128-bit limbs: of their magnitudes'
 * halves, each partial product below 2^53 and so exact, then signed: negative only in an
 * `i128`. Under 2^106, it fits either 128-bit type.
 */
function product128(a: number, b: number): Limbs {
	const x = Math.abs(a);
	const y = Math.abs(b);
	const xh = Math.floor(x / 4294967296);
	const xl = x >>> 0;
	const yh = Math.floor(y / 4294967296);
	const yl = y >>> 0;
	const w0 = Math.imul(xl, yl) >>> 0;
	const m1 = xh * yl;
	const m2 = xl * yh;
	const s1 = mulHigh(xl, yl) + (m1 >>> 0) + (m2 >>> 0);
	const s2 = xh * yh + Math.floor(m1 / 4294967296) + Math.floor(m2 / 4294967296) + Math.floor(s1 / 4294967296);
	const w1 = s1 >>> 0;
	const w2 = s2 >>> 0;
	const w3 = Math.floor(s2 / 4294967296);
	if (a < 0 === b < 0) return { hi: w3, w2, w1, lo: w0 };
	// Two's complement: each limb inverted, plus the carry out of those below it.
	const lo = -w0 >>> 0;
	const n1 = (~w1 + (lo === 0 ? 1 : 0)) >>> 0;
	const n2 = (~w2 + (lo === 0 && n1 === 0 ? 1 : 0)) >>> 0;
	const n3 = ~w3 + (lo === 0 && n1 === 0 && n2 === 0 ? 1 : 0);
	return { hi: n3 | 0, w2: n2, w1: n1, lo };
}

function div(a: Wide, b: Wide, bits: number, signed: boolean): Wide {
	if (b === 0) fail("a division by 0");
	return quotient(a, b, bits, signed, false);
}

function rem(a: Wide, b: Wide, bits: number, signed: boolean): Wide {
	if (b === 0) fail("a division by 0");
	return quotient(a, b, bits, signed, true);
}

/** `a / b`, truncated, or `a % b` if `remainder`, by a divisor other than 0. */
function quotient(a: Wide, b: Wide, bits: number, signed: boolean, remainder: boolean): Wide {
	// Below 2^53, a quotient of doubles truncates to the exact one.
	if (typeof a === "number" && typeof b === "number") return (remainder ? a % b : Math.trunc(a / b)) + 0;
	// Limbs pass every number in magnitude.
	if (typeof a === "number") return remainder ? a : 0;
	if (typeof b === "number" && b < 4294967296 && b > -4294967296) return divideWords(a, b, bits, signed, remainder);
	const n = exact(a);
	const d = typeof b === "number" ? BigInt(b) : exact(b);
	if (remainder) return one(box(n % d, bits, signed));
	return one(box(n / d, bits, signed));
}

// A magnitude's 32-bit words, most significant first, which `divideWords` divides in place
// where the dividend or the divisor is negative.
const words = /* @__PURE__ */ new Uint32Array(4);

/** Negates the 128 bits in `words`. */
function negateWords() {
	let carry = 1;
	for (let i = 3; i >= 0; i--) {
		const w = (~words[i] >>> 0) + carry;
		words[i] = w;
		carry = w > 0xffffffff ? 1 : 0;
	}
}

/**
 * `a / b` or `a % b` of limbs by a number below 2^32 in magnitude: a long division of
 * their magnitudes, each step exact, then signed as Rust's truncation is.
 *
 * A non-negative dividend and a positive divisor divide in locals. A divisor of at most 2^21
 * takes a whole 32-bit word a step, since the remainder times 2^32 plus a word stays below
 * 2^53; a larger one takes 16-bit digits. A negative operand takes the `words` path in 16-bit
 * digits.
 */
function divideWords(a: Limbs, b: number, bits: number, signed: boolean, remainder: boolean): Wide {
	const negative = a.hi < 0;
	if (!negative && b > 0) {
		// The common case divides in locals, two words a stage: `words`, a typed array read and
		// written as doubles, cost more than the divisions in every engine, Firefox most.
		const wide = "w1" in a;
		// A 128-bit dividend under 2^64 divides in its low stage alone.
		const top = wide && (a.hi !== 0 || a.w2 !== 0);
		let x = top ? a.hi : wide ? a.w1 : a.hi;
		let y = top ? a.w2 : a.lo;
		let r = 0;
		let q0 = 0;
		let q1 = 0;
		let q2 = 0;
		let q3 = 0;
		// Under 2^21, the remainder and a whole word make an exact double: a division a word,
		// not one for each 16 bits.
		const small = b <= 2097152;
		for (let stage = top ? 0 : 1; stage < 2; stage++) {
			q0 = q2;
			q1 = q3;
			if (small) {
				let t = r * 4294967296 + x;
				const xq = Math.floor(t / b);
				t = (t - xq * b) * 4294967296 + y;
				const yq = Math.floor(t / b);
				r = t - yq * b;
				q2 = xq;
				q3 = yq;
			} else {
				let t = r * 65536 + (x >>> 16);
				const xh = Math.floor(t / b);
				t = (t - xh * b) * 65536 + (x & 0xffff);
				const xl = Math.floor(t / b);
				t = (t - xl * b) * 65536 + (y >>> 16);
				const yh = Math.floor(t / b);
				t = (t - yh * b) * 65536 + (y & 0xffff);
				const yl = Math.floor(t / b);
				r = t - yl * b;
				q2 = xh * 65536 + xl;
				q3 = yh * 65536 + yl;
			}
			if (top) {
				x = a.w1;
				y = a.lo;
			}
		}
		if (remainder) return r;
		if (wide) {
			const n = ((q0 * 4294967296 + q1) * 4294967296 + q2) * 4294967296 + q3;
			return safe(n) ? n : ({ hi: high(q0, signed), w2: q1, w1: q2, lo: q3 });
		}
		return join(high(q2, signed), q3);
	}
	if ("w1" in a) {
		words[0] = a.hi;
		words[1] = a.w2;
		words[2] = a.w1;
	} else {
		words[0] = words[1] = negative ? -1 : 0;
		words[2] = a.hi;
	}
	words[3] = a.lo;
	if (negative) negateWords();
	const d = Math.abs(b);
	let r = 0;
	for (let i = bits === 64 ? 2 : 0; i < 4; i++) {
		const w = words[i];
		const t1 = r * 65536 + (w >>> 16);
		const q1 = Math.floor(t1 / d);
		const t0 = (t1 - q1 * d) * 65536 + (w & 0xffff);
		const q0 = Math.floor(t0 / d);
		r = t0 - q0 * d;
		words[i] = q1 * 65536 + q0;
	}
	if (remainder) return negative ? -r + 0 : r;
	if (negative !== b < 0) negateWords();
	if (bits === 64) return join(high(words[2], signed), words[3]);
	return one({ hi: high(words[0], signed), w2: words[1], w1: words[2], lo: words[3] });
}

function shl64(a: Wide, b: number, signed: boolean): Wide {
	const n = b & 63;
	if (typeof a === "number" && safe(a * 2 ** n)) return a * 2 ** n;
	const x = limbs64(a, signed);
	if (n === 0) return one(x);
	if (n < 32) return join(high((x.hi << n) | (x.lo >>> (32 - n)), signed), (x.lo << n) >>> 0);
	return join(high(x.lo << (n - 32), signed), 0);
}

function shl128(a: Wide, b: number, signed: boolean): Wide {
	const n = b & 127;
	if (typeof a === "number" && safe(a * 2 ** n)) return a * 2 ** n;
	return one(box(exact(limbs128(a, signed)) << BigInt(n), 128, signed));
}

function shr64(a: Wide, b: number, signed: boolean): Wide {
	const n = b & 63;
	if (typeof a === "number") return Math.floor(a / 2 ** n) + 0;
	if (n === 0) return one(a);
	if (signed) {
		if (n < 32) return join(a.hi >> n, ((a.lo >>> n) | (a.hi << (32 - n))) >>> 0);
		return join(a.hi >> 31, (a.hi >> (n - 32)) >>> 0);
	}
	if (n < 32) return join(a.hi >>> n, ((a.lo >>> n) | (a.hi << (32 - n))) >>> 0);
	return join(0, a.hi >>> (n - 32));
}

function shr128(a: Wide, b: number, signed: boolean): Wide {
	const n = b & 127;
	if (typeof a === "number") return Math.floor(a / 2 ** n) + 0;
	return one(box((signed ? exact(a) : BigInt.asUintN(128, exact(a))) >> BigInt(n), 128, signed));
}

// On two safe integers, a type's own computes the bitwise operators a 32-bit half at a
// time, which can make -2^53 in a signed type, the one result past the safe integers;
// past that, these compute them.

function wordAnd(a: number, b: number): number {
	return (Math.floor(a / 4294967296) & Math.floor(b / 4294967296)) * 4294967296 + ((a & b) >>> 0);
}

function wordOr(a: number, b: number): number {
	return (Math.floor(a / 4294967296) | Math.floor(b / 4294967296)) * 4294967296 + ((a | b) >>> 0);
}

function wordXor(a: number, b: number): number {
	return (Math.floor(a / 4294967296) ^ Math.floor(b / 4294967296)) * 4294967296 + ((a ^ b) >>> 0);
}

function and64(a: Wide, b: Wide, signed: boolean): Wide {
	const x = limbs64(a, signed);
	const y = limbs64(b, signed);
	return join(high(x.hi & y.hi, signed), (x.lo & y.lo) >>> 0);
}

function and128(a: Wide, b: Wide, signed: boolean): Wide {
	return one(box(exact(limbs128(a, signed)) & exact(limbs128(b, signed)), 128, signed));
}

function or64(a: Wide, b: Wide, signed: boolean): Wide {
	const x = limbs64(a, signed);
	const y = limbs64(b, signed);
	return join(high(x.hi | y.hi, signed), (x.lo | y.lo) >>> 0);
}

function or128(a: Wide, b: Wide, signed: boolean): Wide {
	return one(box(exact(limbs128(a, signed)) | exact(limbs128(b, signed)), 128, signed));
}

function xor64(a: Wide, b: Wide, signed: boolean): Wide {
	const x = limbs64(a, signed);
	const y = limbs64(b, signed);
	return join(high(x.hi ^ y.hi, signed), (x.lo ^ y.lo) >>> 0);
}

function xor128(a: Wide, b: Wide, signed: boolean): Wide {
	return one(box(exact(limbs128(a, signed)) ^ exact(limbs128(b, signed)), 128, signed));
}

function not64(a: Wide, signed: boolean): Wide {
	if (signed && typeof a === "number" && a !== 9007199254740991) return -a - 1;
	const x = limbs64(a, signed);
	return join(high(~x.hi, signed), ~x.lo >>> 0);
}

function not128(a: Wide, signed: boolean): Wide {
	if (signed && typeof a === "number" && a !== 9007199254740991) return -a - 1;
	return one(box(~exact(limbs128(a, signed)), 128, signed));
}

/** `value as T`, from any integer: its low bits, read in the type's sign. */
function cast(value: Wide, bits: number, signed: boolean): Wide {
	if (typeof value === "number") return fits(value, signed) ? value : one(bits === 64 ? limbs64(value, signed) : limbs128(value, signed));
	if (bits === 64) return join(high("w1" in value ? value.w1 : value.hi, signed), value.lo);
	if ("w1" in value) return one({ hi: high(value.hi, signed), w2: value.w2, w1: value.w1, lo: value.lo });
	// 64-bit limbs extend in their own sign, which their `hi` holds.
	const sign = value.hi < 0 ? -1 : 0;
	return one({ hi: high(sign, signed), w2: sign >>> 0, w1: value.hi >>> 0, lo: value.lo });
}

export function low(a: Wide): number {
	return typeof a === "number" ? a >>> 0 : a.lo;
}

export function eq(a: Wide, b: Wide): boolean {
	return a === b || (typeof a !== "number" && typeof b !== "number" && compareLimbs(a, b) === 0);
}

// What the output calls for either width.

export function compare(a: Wide, b: Wide): number {
	return lt(a, b) ? -1 : eq(a, b) ? 0 : 1;
}

export function min(a: Wide, b: Wide): Wide {
	return lt(b, a) ? b : a;
}

export function max(a: Wide, b: Wide): Wide {
	return lt(b, a) ? a : b;
}

/** One that mir2js found to always be plain, which a debug build checks. */
export function plain(a: Wide): number {
	if (DEBUG && !(typeof a === "number" && safe(a))) fail("an integer past 2^53 where none is");
	return a as number;
}

/** The length of a block, or of a part of one. No block has more than 2^48 slots, and no limbs are less than a number. */
export function length(a: Wide): number {
	return (a as number) <= 281474976710656 ? (a as number) : fail("a length past 2^48");
}

/** One that Rattle proved to fit in 32 bits, which has no limbs. */
export function number(a: Wide): number {
	return typeof a === "number" ? a : fail("a wide integer where a small one fits");
}

/** The 32 bits from bit `32 * i`, as an int32. */
export function word(a: Wide, i: number): number {
	if (typeof a === "number") return i < 2 ? (i === 0 ? a : Math.floor(a / 4294967296)) | 0 : a < 0 ? -1 : 0;
	if (i === 0) return a.lo | 0;
	return ("w1" in a ? (i === 1 ? a.w1 : i === 2 ? a.w2 : a.hi) : a.hi) | 0;
}

export function u128FromWords(hi: number, w2: number, w1: number, lo: number): Wide {
	return one({ hi, w2, w1, lo });
}

/** `hi` is an int32. */
export const i128FromWords: typeof u128FromWords = u128FromWords;

/** The nearest double. One sum of 64 bits is exact before it rounds, and so is a `bigint`. */
export function approximate(a: Wide): number {
	return typeof a === "number" ? a : "w1" in a ? Number(exact(a)) : approx(a);
}

/**
 * The nearest single: the top 53 bits, the last set if any bit below them is, which `Math.fround` then rounds once as if
 * from the exact value, where the nearest double would round twice.
 */
export function toSingle(a: Wide): number {
	if (typeof a === "number") return Math.fround(a);
	const v = exact(a);
	const m = v < 0n ? -v : v;
	const drop = BigInt(Math.max(0, m.toString(2).length - 53));
	const odd = (m >> drop) | (m & ((1n << drop) - 1n) ? 1n : 0n);
	const x = Math.fround(Number(odd << drop));
	return v < 0n ? -x : x;
}

/** A float without its fraction, or the nearest end of the range. A NaN gives 0. */
export function wideFromFloat(x: number, bits: number, signed: boolean): Wide {
	const t = Math.trunc(x) + 0;
	if (fits(t, signed)) return t;
	if (t !== t) return 0;
	// Every integer past 2^53 is exact in a double, and so is each type's bound.
	const bound = 2 ** (signed ? bits - 1 : bits);
	if (t >= bound) return extreme(true, bits, signed);
	if (t < (signed ? -bound : 0)) return extreme(false, bits, signed);
	return one(box(BigInt(t), bits, signed));
}

/** Any integer, or the nearest end of the range. */
export function saturate(a: Wide, bits: number, signed: boolean): Wide {
	if (typeof a === "number") return fits(a, signed) ? a : 0;
	const v = exact(a);
	return fitsBig(v, bits, signed) ? one(box(v, bits, signed)) : extreme(v > 0n, bits, signed);
}

/** `b`, which a debug build checks to be the same integer in another type. */
export function sameValue(a: Wide, b: Wide): Wide {
	const [x, y] = [a, b].map((it) => (typeof it === "number" ? BigInt(it) : exact(it)));
	return x === y ? b : fail("a cast that changes the integer");
}

export function leadingZeros64(a: Wide): number {
	const hi = word(a, 1);
	return hi !== 0 ? Math.clz32(hi) : 32 + Math.clz32(word(a, 0));
}

export function leadingZeros128(a: Wide): number {
	let n = 0;
	for (let i = 3; i >= 0; i--, n += 32) if (word(a, i) !== 0) return n + Math.clz32(word(a, i));
	return n;
}

function trailingZeros(a: Wide, words: number): number {
	for (let i = 0; i < words; i++) {
		const w = word(a, i);
		if (w !== 0) return 32 * i + 31 - Math.clz32(w & -w);
	}
	return 32 * words;
}

export const trailingZeros64 = (a: Wide): number => trailingZeros(a, 2);
export const trailingZeros128 = (a: Wide): number => trailingZeros(a, 4);

export const countOnes64 = (a: Wide): number => countOnes(word(a, 0)) + countOnes(word(a, 1));
export const countOnes128 = (a: Wide): number => countOnes64(a) + countOnes(word(a, 2)) + countOnes(word(a, 3));

export const swapBytes64 = (a: Wide, signed: boolean): Wide => join(high(swapBytes(word(a, 0), 32), signed), swapBytes(word(a, 1), 32) >>> 0);
export const swapBytes128 = (a: Wide, signed: boolean): Wide =>
	one({ hi: high(swapBytes(word(a, 0), 32), signed), w2: swapBytes(word(a, 1), 32) >>> 0, w1: swapBytes(word(a, 2), 32) >>> 0, lo: swapBytes(word(a, 3), 32) >>> 0 });

export const reverseBits64 = (a: Wide, signed: boolean): Wide => join(high(reverseBits(word(a, 0), 32), signed), reverseBits(word(a, 1), 32) >>> 0);
export const reverseBits128 = (a: Wide, signed: boolean): Wide =>
	one({ hi: high(reverseBits(word(a, 0), 32), signed), w2: reverseBits(word(a, 1), 32) >>> 0, w1: reverseBits(word(a, 2), 32) >>> 0, lo: reverseBits(word(a, 3), 32) >>> 0 });

export function rotateLeft64(a: Wide, by: number, signed: boolean): Wide {
	const n = by & 31;
	const [x, y] = by & 32 ? [word(a, 0), word(a, 1)] : [word(a, 1), word(a, 0)];
	if (n === 0) return join(high(x, signed), y >>> 0);
	return join(high((x << n) | (y >>> (32 - n)), signed), ((y << n) | (x >>> (32 - n))) >>> 0);
}

export const rotateRight64 = (a: Wide, by: number, signed: boolean): Wide => rotateLeft64(a, -by, signed);

export function rotateLeft128(a: Wide, by: number, signed: boolean): Wide {
	const n = BigInt(by & 127);
	const v = BigInt.asUintN(128, exact(limbs128(a, signed)));
	return one(box((v << n) | (v >> (128n - n)), 128, signed));
}

export const rotateRight128 = (a: Wide, by: number, signed: boolean): Wide => rotateLeft128(a, -by, signed);

// Each type's own.

export const u64Add = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, false) ? a + b : strict(sum64(a, b, 1, false), "sum"));
export const u64WrappingAdd = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, false) ? a + b : sum64(a, b, 1, false));
export const u64SaturatingAdd = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, false) ? a + b : saturated(sum64(a, b, 1, false), 64, false));
export function u64AddOverflows(a: Wide, b: Wide): boolean {
	sum64(a, b, 1, false);
	return overflow !== 0;
}
export const u64Sub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, false) ? a - b : strict(sum64(a, b, -1, false), "difference"));
export const u64WrappingSub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, false) ? a - b : sum64(a, b, -1, false));
export const u64SaturatingSub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, false) ? a - b : saturated(sum64(a, b, -1, false), 64, false));
export function u64SubOverflows(a: Wide, b: Wide): boolean {
	sum64(a, b, -1, false);
	return overflow !== 0;
}
export const u64Mul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : mul(a, b, 64, false));
export const u64WrappingMul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : wrappingProduct64(a, b, false));
export const u64SaturatingMul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : saturatingProduct(a, b, 64, false));
export const u64MulOverflows = (a: Wide, b: Wide): boolean => product(a, b, 64, false) === undefined;
export const u64Div = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && b !== 0 ? Math.floor(a / b) : div(a, b, 64, false));
export const u64Rem = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && b !== 0 ? a % b : rem(a, b, 64, false));
export const u64Shl = (a: Wide, by: number): Wide => shl64(a, by, false);
export const u64Shr = (a: Wide, by: number): Wide => shr64(a, by, false);
export function u64And(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordAnd(a, b) : NaN;
	return fits(n, false) ? n : and64(a, b, false);
}
export function u64Or(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordOr(a, b) : NaN;
	return fits(n, false) ? n : or64(a, b, false);
}
export function u64Xor(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordXor(a, b) : NaN;
	return fits(n, false) ? n : xor64(a, b, false);
}
export const u64Not = (a: Wide): Wide => not64(a, false);
export const u64Cast = (a: Wide): Wide => (typeof a === "number" && fits(a, false) ? a : cast(a, 64, false));

export const i64Add = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, true) ? a + b : strict(sum64(a, b, 1, true), "sum"));
export const i64WrappingAdd = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, true) ? a + b : sum64(a, b, 1, true));
export const i64SaturatingAdd = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, true) ? a + b : saturated(sum64(a, b, 1, true), 64, true));
export function i64AddOverflows(a: Wide, b: Wide): boolean {
	sum64(a, b, 1, true);
	return overflow !== 0;
}
export const i64Sub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, true) ? a - b : strict(sum64(a, b, -1, true), "difference"));
export const i64WrappingSub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, true) ? a - b : sum64(a, b, -1, true));
export const i64SaturatingSub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, true) ? a - b : saturated(sum64(a, b, -1, true), 64, true));
export function i64SubOverflows(a: Wide, b: Wide): boolean {
	sum64(a, b, -1, true);
	return overflow !== 0;
}
export const i64Mul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : mul(a, b, 64, true));
export const i64WrappingMul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : wrappingProduct64(a, b, true));
export const i64SaturatingMul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : saturatingProduct(a, b, 64, true));
export const i64MulOverflows = (a: Wide, b: Wide): boolean => product(a, b, 64, true) === undefined;
export const i64Div = (a: Wide, b: Wide): Wide => (b === -1 ? i64Sub(0, a) : typeof a === "number" && typeof b === "number" && b !== 0 ? Math.trunc(a / b) + 0 : div(a, b, 64, true));
export const i64WrappingDiv = (a: Wide, b: Wide): Wide => (b === -1 ? i64WrappingSub(0, a) : i64Div(a, b));
export const i64SaturatingDiv = (a: Wide, b: Wide): Wide => (b === -1 ? i64SaturatingSub(0, a) : i64Div(a, b));
export const i64Rem = (a: Wide, b: Wide): Wide => (b === -1 ? 0 : typeof a === "number" && typeof b === "number" && b !== 0 ? (a % b) + 0 : rem(a, b, 64, true));
export const i64Shl = (a: Wide, by: number): Wide => shl64(a, by, true);
export const i64Shr = (a: Wide, by: number): Wide => shr64(a, by, true);
export function i64And(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordAnd(a, b) : NaN;
	return fits(n, true) ? n : and64(a, b, true);
}
export function i64Or(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordOr(a, b) : NaN;
	return fits(n, true) ? n : or64(a, b, true);
}
export function i64Xor(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordXor(a, b) : NaN;
	return fits(n, true) ? n : xor64(a, b, true);
}
export const i64Not = (a: Wide): Wide => not64(a, true);
export const i64Cast = (a: Wide): Wide => (typeof a === "number" && fits(a, true) ? a : cast(a, 64, true));

export const u128Add = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, false) ? a + b : strict(sum128(a, b, 1, false), "sum"));
export const u128WrappingAdd = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, false) ? a + b : sum128(a, b, 1, false));
export const u128SaturatingAdd = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, false) ? a + b : saturated(sum128(a, b, 1, false), 128, false));
export function u128AddOverflows(a: Wide, b: Wide): boolean {
	sum128(a, b, 1, false);
	return overflow !== 0;
}
export const u128Sub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, false) ? a - b : strict(sum128(a, b, -1, false), "difference"));
export const u128WrappingSub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, false) ? a - b : sum128(a, b, -1, false));
export const u128SaturatingSub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, false) ? a - b : saturated(sum128(a, b, -1, false), 128, false));
export function u128SubOverflows(a: Wide, b: Wide): boolean {
	sum128(a, b, -1, false);
	return overflow !== 0;
}
export const u128Mul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : mul(a, b, 128, false));
export const u128WrappingMul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : wrappingProduct(a, b, false));
export const u128SaturatingMul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : saturatingProduct(a, b, 128, false));
export const u128MulOverflows = (a: Wide, b: Wide): boolean => product(a, b, 128, false) === undefined;
export const u128Div = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && b !== 0 ? Math.floor(a / b) : div(a, b, 128, false));
export const u128Rem = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && b !== 0 ? a % b : rem(a, b, 128, false));
export const u128Shl = (a: Wide, by: number): Wide => shl128(a, by, false);
export const u128Shr = (a: Wide, by: number): Wide => shr128(a, by, false);
export function u128And(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordAnd(a, b) : NaN;
	return fits(n, false) ? n : and128(a, b, false);
}
export function u128Or(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordOr(a, b) : NaN;
	return fits(n, false) ? n : or128(a, b, false);
}
export function u128Xor(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordXor(a, b) : NaN;
	return fits(n, false) ? n : xor128(a, b, false);
}
export const u128Not = (a: Wide): Wide => not128(a, false);
export const u128Cast = (a: Wide): Wide => (typeof a === "number" && fits(a, false) ? a : cast(a, 128, false));

export const i128Add = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, true) ? a + b : strict(sum128(a, b, 1, true), "sum"));
export const i128WrappingAdd = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, true) ? a + b : sum128(a, b, 1, true));
export const i128SaturatingAdd = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a + b, true) ? a + b : saturated(sum128(a, b, 1, true), 128, true));
export function i128AddOverflows(a: Wide, b: Wide): boolean {
	sum128(a, b, 1, true);
	return overflow !== 0;
}
export const i128Sub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, true) ? a - b : strict(sum128(a, b, -1, true), "difference"));
export const i128WrappingSub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, true) ? a - b : sum128(a, b, -1, true));
export const i128SaturatingSub = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && fits(a - b, true) ? a - b : saturated(sum128(a, b, -1, true), 128, true));
export function i128SubOverflows(a: Wide, b: Wide): boolean {
	sum128(a, b, -1, true);
	return overflow !== 0;
}
export const i128Mul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : mul(a, b, 128, true));
export const i128WrappingMul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : wrappingProduct(a, b, true));
export const i128SaturatingMul = (a: Wide, b: Wide): Wide => (typeof a === "number" && typeof b === "number" && safe(a * b) ? a * b + 0 : saturatingProduct(a, b, 128, true));
export const i128MulOverflows = (a: Wide, b: Wide): boolean => product(a, b, 128, true) === undefined;
export const i128Div = (a: Wide, b: Wide): Wide => (b === -1 ? i128Sub(0, a) : typeof a === "number" && typeof b === "number" && b !== 0 ? Math.trunc(a / b) + 0 : div(a, b, 128, true));
export const i128WrappingDiv = (a: Wide, b: Wide): Wide => (b === -1 ? i128WrappingSub(0, a) : i128Div(a, b));
export const i128SaturatingDiv = (a: Wide, b: Wide): Wide => (b === -1 ? i128SaturatingSub(0, a) : i128Div(a, b));
export const i128Rem = (a: Wide, b: Wide): Wide => (b === -1 ? 0 : typeof a === "number" && typeof b === "number" && b !== 0 ? (a % b) + 0 : rem(a, b, 128, true));
export const i128Shl = (a: Wide, by: number): Wide => shl128(a, by, true);
export const i128Shr = (a: Wide, by: number): Wide => shr128(a, by, true);
export function i128And(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordAnd(a, b) : NaN;
	return fits(n, true) ? n : and128(a, b, true);
}
export function i128Or(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordOr(a, b) : NaN;
	return fits(n, true) ? n : or128(a, b, true);
}
export function i128Xor(a: Wide, b: Wide): Wide {
	const n = typeof a === "number" && typeof b === "number" ? wordXor(a, b) : NaN;
	return fits(n, true) ? n : xor128(a, b, true);
}
export const i128Not = (a: Wide): Wide => not128(a, true);
export const i128Cast = (a: Wide): Wide => (typeof a === "number" && fits(a, true) ? a : cast(a, 128, true));
