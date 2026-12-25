// The values of Rattle's that JavaScript holds, and what turns one into JavaScript's own.
//
// Each is a class of its own, so that nobody takes one for an array or a string. A `Vec` that a function gives goes into the next
// one as it is, whichever packages the two are in, and only a caller that asks for it pays for a copy.

import { fail } from "./debug.ts";
import { type Block, NOWHERE, type Slot, type Slots, num, numbersAt } from "./memory.ts";
import { length } from "./wide.ts";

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

/** Whether one is where the other is, or is an element of it or in one. */
function overlaps(one: Place, other: Place): boolean {
	if (one.header === other.header) return Math.abs(one.index - other.index) < 4;
	return one.header[one.index] === other.header || other.header[other.index] === one.header;
}

/**
 * Throws if two values that a call borrows overlap, as Rattle lets nothing else use what a `&mut` leads to. It sees a `Vec` or a
 * `String` in the block of the other, but not one that is deeper, such as in a `Vec` of that `Vec`.
 */
export function apart(one: Place | undefined, other: Place | undefined): void {
	if (one !== undefined && other !== undefined && overlaps(one, other)) fail("a call borrows a Vec or a String that it also has as a &mut");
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
