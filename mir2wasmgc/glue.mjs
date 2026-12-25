/** Lends bytes to a hybrid module: puts them in its linear memory, where they stay until `end`. */
export class Lender {
	constructor({ memory, heap }) {
		this.memory = memory;
		// An `i32` of WebAssembly's comes as a negative number from 2 GiB on.
		this.next = this.start = heap.value >>> 0;
	}

	/** Their address. It throws a `RangeError` if they don't fit, and then lends nothing. */
	lend(bytes) {
		const at = this.next;
		const end = at + bytes.byteLength;
		// The last multiple of 16 that 32 bits hold.
		if (end > 0xffff_fff0) throw new RangeError(`${bytes.byteLength} bytes at ${at} go past 4 GiB`);
		const next = ((end + 15) & ~15) >>> 0;
		const missing = next - this.memory.buffer.byteLength;
		if (missing > 0) this.memory.grow(Math.ceil(missing / 65536));
		new Uint8Array(this.memory.buffer).set(bytes, at);
		this.next = next;
		return at;
	}

	end() {
		this.next = this.start;
	}
}
