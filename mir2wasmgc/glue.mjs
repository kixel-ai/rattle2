/** Lends bytes to a hybrid module: puts them in its linear memory, where they stay until `end`. */
export class Lender {
	constructor({ memory, heap }) {
		this.memory = memory;
		// An `i32` of WebAssembly's comes as a negative number from 2 GiB on.
		this.next = this.start = heap.value >>> 0;
	}

	/** The address of as much room. It throws a `RangeError` if that doesn't fit, and then takes none. */
	#take(count) {
		const at = this.next;
		const end = at + count;
		// The last multiple of 16 that 32 bits hold.
		if (end > 0xffff_fff0) throw new RangeError(`${count} bytes at ${at} go past 4 GiB`);
		const next = ((end + 15) & ~15) >>> 0;
		const missing = next - this.memory.buffer.byteLength;
		if (missing > 0) this.memory.grow(Math.ceil(missing / 65536));
		this.next = next;
		return at;
	}

	/** Their address. It throws a `RangeError` if they don't fit, and then lends nothing. */
	lend(bytes) {
		const at = this.#take(bytes.byteLength);
		new Uint8Array(this.memory.buffer).set(bytes, at);
		return at;
	}

	end() {
		this.next = this.start;
	}

	/** Room in linear memory that stays the caller's, also after `end` and across an `await`. Nothing may be lent just then. */
	reserve(count) {
		if (this.next !== this.start) throw new Error("bytes are still lent");
		const at = this.#take(count);
		this.start = this.next;
		return new Region(this.memory, at, count);
	}
}

/** Bytes of a module's memory that a host reads and writes in place, so that it copies none to lend them: `at` is their address. */
class Region {
	#memory;
	#bytes;

	constructor(memory, at, count) {
		this.#memory = memory;
		this.at = at;
		this.#bytes = new Uint8Array(memory.buffer, at, count);
		this.length = count;
	}

	/** Get it again after each call that lends or reserves, since a memory that grows takes its views away. */
	get bytes() {
		if (this.#bytes.buffer !== this.#memory.buffer) this.#bytes = new Uint8Array(this.#memory.buffer, this.at, this.length);
		return this.#bytes;
	}
}
