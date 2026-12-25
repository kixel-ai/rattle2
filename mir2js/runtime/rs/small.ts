// Integers of up to 32 bits, which are numbers. JavaScript's own operators do the most of them.

import { fail } from "./debug.ts";
import { type Wide } from "./wide.ts";

/** What Rattle proved to be in the range of its type, which a debug build checks. */
export function strict(value: number, least: number, greatest: number): number {
	if (!Number.isInteger(value) || Object.is(value, -0) || value < least || value > greatest) fail(`${value} isn't in ${least}..=${greatest}`);
	return value;
}

/** A divisor, which Rattle proved isn't 0. */
export function divisor(b: number): number {
	return b === 0 ? fail("a division by 0") : b;
}

/** How far to shift, which Rattle proved is less than the width. */
export function shiftBy(b: Wide, bits: number): number {
	return typeof b === "number" && b >= 0 && b < bits ? b : fail(`a shift of ${bits} bits by more`);
}

export function clamp(value: number, least: number, greatest: number): number {
	return value < least ? least : value > greatest ? greatest : value;
}

export function isOutside(value: number, least: number, greatest: number): boolean {
	return value < least || value > greatest;
}

export function order(a: number, b: number): number {
	return a < b ? -1 : a > b ? 1 : 0;
}

export function trailingZeros(a: number, bits: number): number {
	return a === 0 ? bits : 31 - Math.clz32(a & -a);
}

/** Of a number of 32 bits. */
export function countOnes(a: number): number {
	let w = a - ((a >>> 1) & 0x55555555);
	w = (w & 0x33333333) + ((w >>> 2) & 0x33333333);
	return Math.imul((w + (w >>> 4)) & 0x0f0f0f0f, 0x01010101) >>> 24;
}

// Whoever calls these takes the low bits.

export function swapBytes(a: number, bits: number): number {
	const it = ((a & 0xff) << 24) | ((a & 0xff00) << 8) | ((a >>> 8) & 0xff00) | (a >>> 24);
	return it >>> (32 - bits);
}

export function reverseBits(a: number, bits: number): number {
	let w = swapBytes(a, 32);
	w = ((w >>> 4) & 0x0f0f0f0f) | ((w & 0x0f0f0f0f) << 4);
	w = ((w >>> 2) & 0x33333333) | ((w & 0x33333333) << 2);
	w = ((w >>> 1) & 0x55555555) | ((w & 0x55555555) << 1);
	return w >>> (32 - bits);
}

export function rotateLeft(a: number, by: number, bits: number): number {
	const n = by & (bits - 1);
	const w = bits === 32 ? a : a & ((1 << bits) - 1);
	return n === 0 ? w : (w << n) | (w >>> (bits - n));
}

export function rotateRight(a: number, by: number, bits: number): number {
	return rotateLeft(a, -by, bits);
}

/** A float without its fraction, or the nearest end of the range. A NaN gives 0. */
export function fromFloat(x: number, least: number, greatest: number): number {
	// NaN fails both comparisons, and `+ 0` makes a -0 a 0.
	return x >= least ? (x <= greatest ? Math.trunc(x) + 0 : greatest) : x < least ? least : 0;
}
