// The headers of frames.mir, for web.mjs, over the handwritten varints of `moq/js` in the leading-ones form.

import { toNumber } from "../../.tmp/wire/moq/js/net/src/util/u64.ts";
import { lengthLeadingOnes, parts, peekLeadingOnes, readLeadingOnes, split, writeLeadingOnes } from "../../.tmp/wire/moq/js/net/src/util/varint.ts";

type Found = { first: number; second: number; offset: number };

/** Two varints from `at` on. `offset` is how many bytes there are up to the end of both, or 0 if one is cut short. */
function pair(found: Found, bytes: Uint8Array, at: number, from: number, end: number) {
	found.offset = 0;
	if (from >= end) return;
	const middle = from + peekLeadingOnes(bytes[from]);
	if (middle >= end) return;
	const last = middle + peekLeadingOnes(bytes[middle]);
	if (last > end) return;
	const first = readLeadingOnes(bytes, from, middle - from);
	found.first = toNumber(parts.hi, first);
	const second = readLeadingOnes(bytes, middle, last - middle);
	found.second = toNumber(parts.hi, second);
	found.offset = last - at;
}

export function frame(found: Found, bytes: Uint8Array, at: number, end: number) {
	pair(found, bytes, at, at, end);
}

export function datagram(found: Found, bytes: Uint8Array, at: number, end: number) {
	if (at < end && bytes[at] !== 0) throw new Error(`a datagram of type ${bytes[at]}`);
	pair(found, bytes, at, at + 1, end);
}

function put(out: Uint8Array, at: number, value: number): number {
	const lo = split(value);
	const size = lengthLeadingOnes(parts.hi, lo);
	writeLeadingOnes(out.subarray(at), parts.hi, lo, size);
	return at + size;
}

export function putFrame(out: Uint8Array, first: number, size: number): number {
	return put(out, put(out, 0, first), size);
}

export function putDatagram(out: Uint8Array, first: number, second: number): number {
	out[0] = 0;
	return put(out, put(out, 1, first), second);
}
