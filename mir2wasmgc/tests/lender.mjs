// Lends bytes past 2 GiB, more than a memory can grow to, and past 4 GiB.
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
	return found;
}
