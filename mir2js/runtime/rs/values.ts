// The values of Rattle's that JavaScript holds, and what turns one into JavaScript's own.
//
// Each is a class of its own, so that nobody takes one for an array or a string. A `Vec` that a function gives goes into the next
// one as it is, whichever packages the two are in, and only a caller that asks for it pays for a copy.

import { fail } from "./debug.ts";
import { type Block, NOWHERE, type ReadonlyBytes, type Slots, blockAt, lengthAt, num, numbersAt } from "./memory.ts";
import { type Wide, length } from "./wide.ts";

/** Where a `Vec` or a `String` is in memory: the four slots of its block, the index there, its capacity and its length. */
class Place {
	readonly header: Slots;
	readonly index: number;

	constructor(header: Slots, index: number) {
		this.header = header;
		this.index = index;
	}
}

/** Rattle's `&Vec<T>`, where `T` is the element's type as Rattle has it. It is valid until whatever holds the `Vec` changes. */
export class VecRef<T extends string> extends Place {
	declare protected readonly element: T;
}

/** Rattle's `&mut Vec<T>`, which also goes for a `&Vec<T>`. */
export class VecRefMut<T extends string> extends VecRef<T> {
	declare protected readonly isMut: true;
}

/** Rattle's `Vec<T>`, which also goes for a reference. A function that takes one by value has it from then on, and any later use throws. */
export class Vec<T extends string> extends VecRefMut<T> {
	declare protected readonly isOwned: true;

	constructor(header: Slots) {
		super(header, 0);
	}
}

/** Rattle's `&String`, which is valid until whatever holds the `String` changes. */
export class RattleStringRef extends Place {
	declare protected readonly isString: true;
}

/** Rattle's `&mut String`, which also goes for a `&String`. */
export class RattleStringRefMut extends RattleStringRef {
	declare protected readonly isMut: true;
}

/** Rattle's `String`, which is UTF-8 and also goes for a reference. A function that takes one by value has it from then on, and any later use throws. */
export class RattleString extends RattleStringRefMut {
	declare protected readonly isOwned: true;

	constructor(header: Slots) {
		super(header, 0);
	}
}

/** Where the four slots are, for a function that takes a reference. */
export function header(it: Place): Slots {
	return it.index < it.header.length ? it.header : fail("a use of a Vec or a String that a call already took");
}

/** The four slots, which the function that this is for then has alone. */
export function take(it: Vec<string> | RattleString): Slots {
	const from = header(it);
	const own = from.slice();
	from.length = 0;
	return own;
}

/** What a variant has, which has to be there just when the number of the variant says so. */
function given<T>(isThere: boolean, it: T | undefined): T | undefined {
	return isThere === (it !== undefined) ? it : fail(isThere ? "a variant without its value" : "a value of another variant");
}

export function headerIf(isThere: boolean, it: Place | undefined): Slots {
	const own = given(isThere, it);
	return own === undefined ? NOWHERE : header(own);
}

export function takeIf(isThere: boolean, it: Vec<string> | RattleString | undefined): Slots {
	const own = given(isThere, it);
	return own === undefined ? [NOWHERE, 0, 0, 0] : take(own);
}

/** Where a type has a `Vec` in memory. */
export interface Layout {
	/** How many slots one value has. */
	readonly slots: number;
	/** Each `Vec` in it, if it has any, and each array that has some. */
	readonly owned?: () => readonly Owned[];
}

/** A slot, those that have to be these numbers of variants for it to be there, the layout of an element, and an array's length. */
export type Owned = readonly [slot: number, when: readonly (readonly [slot: number, variant: number])[], of: Layout, count?: number];

/** Values in memory, side by side, and as many more as there is room for. */
interface Run {
	readonly block: Block | ReadonlyBytes;
	readonly index: number;
	readonly count: number;
	readonly room: number;
	readonly of: Layout;
}

/** The `Vec` or the `String` that a reference leads to, if it is there. */
export function lent(it: Place | undefined, of: Layout): Run | undefined {
	return it && { block: it.header, index: it.index, count: 1, room: 1, of };
}

/** What a slice or a `&str` leads to. */
export function view(block: Block | ReadonlyBytes, index: number, count: Wide, of: Layout): Run {
	return { block, index, count: length(count), room: length(count), of };
}

/** Whether two have a slot in common. Two typed arrays can be views of the same memory. */
function meets(one: Run, other: Run): boolean {
	const [slots, others] = [one.room * one.of.slots, other.room * other.of.slots];
	if (slots === 0 || others === 0) return false;
	const [a, b] = [one.block, other.block];
	if (a === b) return one.index < other.index + others && other.index < one.index + slots;
	if (!ArrayBuffer.isView(a) || !ArrayBuffer.isView(b) || a.buffer !== b.buffer) return false;
	const [size, otherSize] = [a.byteLength / a.length, b.byteLength / b.length];
	const [start, otherStart] = [a.byteOffset + one.index * size, b.byteOffset + other.index * otherSize];
	return start < otherStart + others * otherSize && otherStart < start + slots * size;
}

/** Whether the other is in what a value has, however deep. It looks at each `Vec` in there, but not at the elements of one that has none. */
function has(own: Run, other: Run): boolean {
	const left = [own];
	for (let run = left.pop(); run !== undefined; run = left.pop()) {
		if (meets(run, other)) return true;
		if (run.of.owned === undefined) continue;
		const owned = run.of.owned();
		// A slot past the last element may still have what a `Vec` had there before.
		const block = run.block as Block;
		for (let i = 0; i < run.count; i++) {
			const start = run.index + i * run.of.slots;
			for (const [slot, when, of, count] of owned) {
				if (!when.every(([tag, variant]) => block[start + tag] === variant)) continue;
				const at = start + slot;
				if (count !== undefined) left.push({ block, index: at, count, room: count, of });
				else left.push({ block: blockAt(block, at), index: num(block, at + 1), count: lengthAt(block, at + 3), room: lengthAt(block, at + 2), of });
			}
		}
	}
	return false;
}

/**
 * Throws if two values that a call borrows overlap, as Rattle lets nothing else use what a `&mut` leads to. It sees one that is in the
 * other's elements, but not one that something else than a `Vec` leads to there, such as a `Box` or a map.
 */
export function apart(one: Run | undefined, other: Run | undefined): void {
	if (one === undefined || other === undefined) return;
	// The first also sees all of what a value without a `Vec` has.
	if (has(one, other) || (other.of.owned !== undefined && has(other, one))) fail("a call borrows a Vec or a String that it also has as a &mut");
}

// Conversions. A caller writes each of them, as each costs something, and no other function here converts a value.

type Array_ =
	| Uint8Array
	| Uint16Array
	| Uint32Array
	| Int8Array
	| Int16Array
	| Int32Array
	| Float32Array
	| Float64Array;

/** A kind of typed array, such as `Uint8Array`. */
interface Kind<A> {
	new (length: number): A;
	new (array: A): A;
	new (buffer: ArrayBufferLike, start: number, length: number): A;
}

/** An array as a `Vec`, without a copy. */
function vecOf<T extends string>(block: Block): Vec<T> {
	const count = length(block.length);
	return new Vec([block, 0, count, count]);
}

export const fromTyped = <T extends string, A extends Array_>(kind: Kind<A>, array: A): Vec<T> => vecOf(new kind(array));

export const fromTypedOwned = <T extends string, A extends Array_>(kind: Kind<A>, array: A): Vec<T> =>
	// This is never a subclass, such as Node's `Buffer`, whose methods do something else.
	vecOf(new kind(array.buffer, array.byteOffset, array.length));

/**
 * The same array, unless it has a NaN. A `float` of Rattle's can be one, with bits that JavaScript may change. Strict arithmetic
 * may not give one, so most code that takes a `Vec` of floats has no meaning for it.
 */
export function withoutNan<A extends Float32Array | Float64Array>(array: A): A {
	for (let i = 0; i < array.length; i++) if (array[i] !== array[i]) fail(`a NaN at ${i}`);
	return array;
}

/** Where the elements or the UTF-8 are now, without a copy. Only for a caller here that doesn't write there. */
function within<A extends Array_>(kind: Kind<A>, vec: Place): A {
	const at = header(vec);
	const count = num(at, vec.index + 3);
	const block = numbersAt(at, vec.index);
	if (count === 0) return new kind(0);
	if (!(block instanceof kind)) return fail("a Vec whose block is no typed array");
	return new kind(block.buffer, block.byteOffset + num(at, vec.index + 1) * block.BYTES_PER_ELEMENT, count);
}

/** Where the elements are now, without a copy. Not for a `String`, as a write there could leave it with what is no UTF-8. */
export function viewTyped<A extends Array_>(kind: Kind<A>, vec: VecRef<string>): A {
	// A cast gets one past the types.
	if ((vec as Place) instanceof RattleStringRef) return fail("a view of a String, whose bytes only a copy gives");
	return within(kind, vec);
}

export const toTyped = <A extends Array_>(kind: Kind<A>, vec: Place): A => new kind(within(kind, vec));

// One of each for all calls, as an engine frees the memory behind one late. A bundler drops them unused.
const ENCODER = /* @__PURE__ */ new TextEncoder();
const DECODER = /* @__PURE__ */ new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** UTF-8 of a string. One with half of a surrogate pair is no text, so there is none. */
export function fromString(text: string): RattleString {
	if (!text.isWellFormed()) fail("a string with half of a surrogate pair");
	const bytes = ENCODER.encode(text);
	return new RattleString([bytes, 0, bytes.length, bytes.length]);
}

/** The text as a string of JavaScript's. */
export function toString(text: RattleStringRef): string {
	return DECODER.decode(within(Uint8Array, text));
}
