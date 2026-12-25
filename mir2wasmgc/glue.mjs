/** Lends bytes to a hybrid module: puts them in its linear memory, where they stay until `end`. */
export class Lender {
	constructor({ memory, heap }) {
		this.memory = memory;
		this.next = this.start = heap.value;
	}

	/** Their address. */
	lend(bytes) {
		const at = this.next;
		this.next = (at + bytes.byteLength + 15) & ~15;
		const missing = this.next - this.memory.buffer.byteLength;
		if (missing > 0) this.memory.grow(Math.ceil(missing / 65536));
		new Uint8Array(this.memory.buffer).set(bytes, at);
		return at;
	}

	end() {
		this.next = this.start;
	}
}
