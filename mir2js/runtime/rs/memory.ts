// Memory. A block is a flat array of which each slot holds one scalar, and a pointer is a block and an index into it.

import { DEBUG, Panic, fail } from "./debug.ts";
import { type Limbs, type Wide, join, length, u128FromWords, i128FromWords, word } from "./wide.ts";

export { Panic } from "./debug.ts";

/** A block of numbers, such as a typed array. */
export interface Numbers {
	readonly length: number;
	[index: number]: number;
	slice(start: number, end: number): Numbers;
	fill(value: number, start: number, end: number): unknown;
}

/** The bytes of a `&str`, which have to stay UTF-8. Only TypeScript refuses a write there, as JavaScript can't freeze a typed array. */
export interface ReadonlyBytes {
	readonly length: number;
	readonly [index: number]: number;
	slice(start: number, end: number): ReadonlyBytes;
}

/** The bytes of a `&str` for Rattle's code, which never writes there. */
export const textBlock = (block: ReadonlyBytes): Numbers => block as Numbers;

/** What one slot holds. A pointer takes two: its block, and its index. */
export type Slot = number | boolean | Limbs | Numbers | Slots;

/** A block of anything. */
export interface Slots extends Array<Slot> {}

export type Block = Numbers | Slots;

/** The block of a pointer that leads to no memory, such as null or that of an empty slice. */
export const NOWHERE: never[] = [];

/** The block of a value without slots, which has an address all the same. */
export const NOTHING: never[] = [];

/** Whether a pointer's address is 0. Only one to nowhere has a number, its index. */
export function isNull(block: Block, i: number): boolean {
	return block === NOWHERE && i === 0;
}

/** A number of slots. No block has so many that it isn't a plain number. */
export function index(a: Wide): number {
	return typeof a === "number" ? a : fail("an index past 2^53");
}

/** `i`, which a debug build checks to be a slot of the block. */
export function at(block: Block, i: number): number {
	return Number.isInteger(i) && i >= 0 && i < block.length ? i : fail(`slot ${i} of a block of ${block.length}`);
}

/** How many values of `size` bytes there are in this many bytes. */
export function units(bytes: Wide, size: number): number {
	const count = index(bytes) / size;
	if (!Number.isInteger(count)) fail(`${bytes} bytes aren't a whole number of ${size}`);
	return count;
}

function slot(block: Block, i: number): Slot {
	return block[DEBUG ? at(block, i) : i];
}

const wrong = (what: string, it: Slot): never => fail(`a slot has ${typeof it}, not ${what}`);

const isBlock = (it: Slot): it is Numbers | Slots => typeof it === "object" && "length" in it;

export function num(block: Block, i: number): number {
	const it = slot(block, i);
	if (DEBUG && typeof it !== "number") wrong("a number", it);
	return it as number;
}

export function boolean(block: Block, i: number): boolean {
	const it = slot(block, i);
	if (DEBUG && typeof it !== "boolean") wrong("a boolean", it);
	return it as boolean;
}

export function wide(block: Block, i: number): Wide {
	const it = slot(block, i);
	if (DEBUG && (typeof it === "boolean" || isBlock(it))) wrong("an integer", it);
	return it as Wide;
}

export function lengthAt(block: Block, i: number): number {
	return length(wide(block, i));
}

export function blockAt(block: Block, i: number): Block {
	const it = slot(block, i);
	if (DEBUG && !isBlock(it)) wrong("a block", it);
	return it as Block;
}

export function numbersAt(block: Block, i: number): Numbers {
	return numbers(blockAt(block, i));
}

export function slotsAt(block: Block, i: number): Slots {
	return blockAt(block, i) as Slots;
}

/** A block as one of numbers, which every slot is that its pointer gets to. A debug build looks at each. */
export function numbers(block: Block): Numbers {
	return block as Numbers;
}

/** A copy of `count` slots from `start`. The `slice` that a Node `Buffer` has copies nothing, so this calls the other. */
function part(block: Block, start: number, count: number): Block {
	if (DEBUG && count > 0) at(block, start + count - 1);
	if (block instanceof Uint8Array) return Uint8Array.prototype.slice.call(block, start, start + count);
	return block.slice(start, start + count);
}

export function slice(block: Block, start: number, count: number): Slots {
	return part(block, start, count) as Slots;
}

export function sliceNumbers(block: Block, start: number, count: number): Numbers {
	return part(block, start, count) as Numbers;
}

/** Copies `count` slots, which may overlap. */
export function copy(to: Block, i: number, from: Block, j: number, count: number): void {
	if (DEBUG && count > 0) {
		at(to, i);
		at(to, i + count - 1);
		at(from, j);
		at(from, j + count - 1);
	}
	// The engine's own copy is only faster past a few.
	if (count > 16 && to instanceof Uint8Array && from instanceof Uint8Array) {
		to.set(from.subarray(j, j + count), i);
		return;
	}
	const target = to as Slots;
	if (to === from && j < i) for (let k = count - 1; k >= 0; k--) target[i + k] = from[j + k];
	else for (let k = 0; k < count; k++) target[i + k] = from[j + k];
}

/** Stores an array. That of a variant that an enum doesn't have has no slots, and nothing reads what is there. */
export function put(block: Block, i: number, array: Block, count: number): void {
	if (array.length === 0) return;
	if (DEBUG && array.length !== count) fail(`an array has ${array.length} slots, not ${count}`);
	copy(block, i, array, 0, count);
}

export function fill(block: Numbers, start: number, value: number, count: number): void {
	if (DEBUG && count > 0) {
		at(block, start);
		at(block, start + count - 1);
	}
	block.fill(value, start, start + count);
}

/** Which of two runs of bytes comes first: -1, 0 if they are the same, or 1. */
export function compareBytes(a: Numbers, i: number, b: Numbers, j: number, count: number): number {
	if (DEBUG && count > 0) {
		at(a, i);
		at(a, i + count - 1);
		at(b, j);
		at(b, j + count - 1);
	}
	for (let k = 0; k < count; k++) if (a[i + k] !== b[j + k]) return a[i + k] < b[j + k] ? -1 : 1;
	return 0;
}

/** The top bit of each lane of up to 32, with the first lane's lowest. */
export function topBits(lanes: Numbers, bits: number): number {
	let mask = 0;
	for (let i = 0; i < lanes.length; i++) mask |= ((lanes[i] >>> (bits - 1)) & 1) << i;
	return mask >>> 0;
}

/** A block of the same slots over and over. */
export function repeat(count: number, slots: Block): Slots {
	const block: Slots = [];
	for (let i = 0; i < count; i++) for (let k = 0; k < slots.length; k++) block.push(slots[k]);
	return block;
}

export function repeatNumbers(count: number, slots: Numbers): Numbers {
	const block: number[] = [];
	for (let i = 0; i < count; i++) for (let k = 0; k < slots.length; k++) block.push(slots[k]);
	return block;
}

/** The discriminant of a variant. */
export function pick(list: readonly number[], i: number): number {
	return list[DEBUG && !(i in list) ? fail(`no variant ${i}`) : i];
}

// Integers in blocks of bytes, at any index. Rattle's memory is little-endian.

export const u8At = (block: Numbers, i: number): number => num(block, i);
export const i8At = (block: Numbers, i: number): number => (num(block, i) << 24) >> 24;
export const u16At = (block: Numbers, i: number): number => num(block, i) | (num(block, i + 1) << 8);
export const i16At = (block: Numbers, i: number): number => (u16At(block, i) << 16) >> 16;
export const i32At = (block: Numbers, i: number): number => u16At(block, i) | (u16At(block, i + 2) << 16);
export const u32At = (block: Numbers, i: number): number => i32At(block, i) >>> 0;
export const u64At = (block: Numbers, i: number): Wide => join(u32At(block, i + 4), u32At(block, i));
export const i64At = (block: Numbers, i: number): Wide => join(i32At(block, i + 4), u32At(block, i));
export const u128At = (block: Numbers, i: number): Wide => u128FromWords(u32At(block, i + 12), u32At(block, i + 8), u32At(block, i + 4), u32At(block, i));
export const i128At = (block: Numbers, i: number): Wide => i128FromWords(i32At(block, i + 12), u32At(block, i + 8), u32At(block, i + 4), u32At(block, i));

function store(block: Numbers, i: number, value: Wide, count: number): void {
	for (let k = 0; k < count; k++) block[DEBUG ? at(block, i + k) : i + k] = (word(value, k >> 2) >>> (8 * (k & 3))) & 255;
}

export const store1 = (block: Numbers, i: number, value: number): void => store(block, i, value, 1);
export const store2 = (block: Numbers, i: number, value: number): void => store(block, i, value, 2);
export const store4 = (block: Numbers, i: number, value: number): void => store(block, i, value, 4);
export const store8 = (block: Numbers, i: number, value: Wide): void => store(block, i, value, 8);
export const store16 = (block: Numbers, i: number, value: Wide): void => store(block, i, value, 16);

function bytesOf(value: Wide, count: number): Numbers {
	const block = new Uint8Array(count);
	store(block, 0, value, count);
	return block;
}

export const bytesOf1 = (value: number): Numbers => bytesOf(value, 1);
export const bytesOf2 = (value: number): Numbers => bytesOf(value, 2);
export const bytesOf4 = (value: number): Numbers => bytesOf(value, 4);
export const bytesOf8 = (value: Wide): Numbers => bytesOf(value, 8);
export const bytesOf16 = (value: Wide): Numbers => bytesOf(value, 16);

// Rattle writes the message of a panic in parts and then aborts.
let message = "";

export function report(block: Numbers, start: number, size: Wide): void {
	message += new TextDecoder().decode(Uint8Array.from({ length: index(size) }, (_, i) => num(block, start + i)));
}

/** What to throw for a panic in this function. */
export function abort(path: string): Panic {
	const text = message.trim() || `panicked in ${path}`;
	message = "";
	return new Panic(text);
}

/** What to throw where Rattle proved that nothing gets. */
export function unreachable(path: string): Panic {
	return new Panic(`mir2js: ${path} got where nothing gets`);
}
