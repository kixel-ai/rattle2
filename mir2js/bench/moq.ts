// What `rattle/varint` exports, over the handwritten varints of `moq/js`. `written` isn't here: it hashes, which `moq/js` doesn't.
// These take QUIC's form only, which is all that bench.mjs asks for.

import { decodeBigInt } from "../../.tmp/wire/moq/js/net/src/varint.ts";
import { lengthQuic, parts, split } from "../../.tmp/wire/moq/js/net/src/util/varint.ts";

/** The number that is read. */
export function value(bytes: Uint8Array): bigint {
	return decodeBigInt(bytes.subarray(1))[0];
}

/** How many bytes are left behind it, and one more. */
export function rest(bytes: Uint8Array): number {
	return decodeBigInt(bytes.subarray(1))[1].length + 1;
}

/** How many bytes a number takes, which has its lowest byte first. */
export function size(bytes: Uint8Array): number {
	const hi = bytes[5] | (bytes[6] << 8) | (bytes[7] << 16) | (bytes[8] << 24);
	const lo = bytes[1] | (bytes[2] << 8) | (bytes[3] << 16) | (bytes[4] << 24);
	return lengthQuic(hi >>> 0, lo >>> 0);
}

/** The same through a `bigint`, which is what an application has. */
export function sizeOfBigInt(value: bigint): number {
	const lo = split(value);
	return lengthQuic(parts.hi, lo);
}
