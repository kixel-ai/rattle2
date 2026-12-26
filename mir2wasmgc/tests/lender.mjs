// Lends bytes past 2 GiB, more than a memory can grow to, and past 4 GiB, and keeps some for the host.
//
//     run.mjs lender.mjs

import { Lender } from "../glue.mjs";

const PAGE = 65536;
const failure = (run) => {
	try {
		run();
		return "nothing";
	} catch (error) {
		return error.name;
	}
};

export async function main() {
	const found = {};
	{
		// No engine keeps the pages that nothing touches.
		const memory = new WebAssembly.Memory({ initial: 2 ** 31 / PAGE });
		const lender = new Lender({ memory, heap: { value: 2 ** 31 - 16 } });
		// The first crosses 2 GiB, for which the memory has to grow.
		const at = [lender.lend(new Uint8Array(17).map((_, i) => i + 1)), lender.lend(Uint8Array.of(5))];
		const { next } = lender;
		const bytes = new Uint8Array(memory.buffer);
		const read = [bytes[at[0]], bytes[at[0] + 16], bytes[at[1]]];
		lender.end();
		found.high = { at, next, read, again: lender.lend(new Uint8Array(1)) };
		// What a global of this address has for JavaScript.
		const heap = new WebAssembly.Global({ value: "i32" }, 2 ** 31 + 16);
		found.negative = new Lender({ memory, heap }).lend(new Uint8Array(1));
	}
	{
		const memory = new WebAssembly.Memory({ initial: 1, maximum: 1 });
		const lender = new Lender({ memory, heap: { value: PAGE - 16 } });
		const [failed, next] = [[], []];
		for (const count of [17, PAGE]) {
			failed.push(failure(() => lender.lend(new Uint8Array(count))));
			next.push(lender.next);
		}
		found.full = { failed, next, pages: memory.buffer.byteLength / PAGE, then: lender.lend(new Uint8Array(16)) };
	}
	{
		const memory = new WebAssembly.Memory({ initial: 1 });
		const lender = new Lender({ memory, heap: { value: 2 ** 32 - 32 } });
		// One byte past the last multiple of 16, and one whose end is past 32 bits.
		const failed = [17, 64].map((count) => failure(() => lender.lend(new Uint8Array(count))));
		found.past = { failed, next: lender.next, pages: memory.buffer.byteLength / PAGE };
	}
	{
		const memory = new WebAssembly.Memory({ initial: 1 });
		const lender = new Lender({ memory, heap: { value: 1024 } });
		const region = lender.reserve(100);
		region.bytes.set([1, 2, 3], 97);
		const late = failure(() => (lender.lend(Uint8Array.of(9)), lender.reserve(1)));
		lender.end();
		// This grows the memory, which takes the region's first view away, and nothing lent is in the region.
		const before = region.bytes;
		const at = [region.at, lender.lend(new Uint8Array(PAGE).fill(7))];
		found.reserved = { at, late, gone: before.length, length: region.bytes.length, read: Array.from(region.bytes.subarray(96)) };
		lender.end();
		const other = lender.reserve(PAGE);
		other.bytes.fill(8);
		found.reserved.other = [other.at, ...region.bytes.subarray(99), lender.lend(Uint8Array.of(5))];
	}
	return found;
}
