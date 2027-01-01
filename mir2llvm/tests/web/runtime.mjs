// The linked Wasm runtime by itself.

function assert(ok, message) {
	if (!ok) throw new Error(message);
}

/** The same numbers below a limit each time. */
function random(seed) {
	let state = seed;
	return (limit) => {
		state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
		return Math.floor((state / 2 ** 32) * limit);
	};
}

/** Tries the allocator against a list of the blocks that it has out, each of which is full of its own number. */
function allocator(own, below) {
	const bytes = () => new Uint8Array(own.memory.buffer);
	const blocks = [];
	let next = 1;
	const check = (it) => {
		const { at, size, align, fill } = it;
		assert(at !== 0 && at % align === 0 && at + size <= own.memory.buffer.byteLength, `a block of ${size} at ${at}, aligned to ${align}`);
		return bytes().subarray(at, at + size).every((byte) => byte === fill);
	};
	const fill = (it) => bytes().fill(it.fill, it.at, it.at + it.size);
	const size = () => 1 + (below(8) === 0 ? below(100_000) : below(2) ? below(300) : below(40));
	const add = (it) => {
		for (const { at, size } of blocks) assert(it.at + it.size <= at || at + size <= it.at, "two blocks share memory");
		fill(it);
		blocks.push(it);
	};
	const make = () => {
		const it = { size: size(), align: 1 << below(9), fill: (next++ % 255) + 1 };
		const isZeroed = below(3) === 0;
		it.at = own[isZeroed ? "mir2llvm_allocate_zeroed" : "allocate"](it.size, it.align) >>> 0;
		if (isZeroed) assert(bytes().subarray(it.at, it.at + it.size).every((byte) => byte === 0), "a zeroed block has something in it");
		add(it);
	};
	const start = own.live();
	for (let step = 0; step < 6000; step++) {
		if (blocks.length < 20 || (blocks.length < 200 && below(2))) make();
		else {
			const [it] = blocks.splice(below(blocks.length), 1);
			assert(check(it), "a block changed");
			if (below(3)) own.deallocate(it.at, it.size, it.align);
			else {
				const old = it.size;
				it.size = size();
				it.at = own.mir2llvm_reallocate(it.at, old, it.size, it.align) >>> 0;
				const kept = bytes().subarray(it.at, it.at + Math.min(old, it.size));
				assert(kept.every((byte) => byte === it.fill), "a block that moved lost something");
				add(it);
			}
		}
		assert(own.live() === start + blocks.length, "it counts its blocks");
	}
	assert(blocks.every(check), "a block changed");

	// What an arena makes is past all that there is, and gone with it. Then the next one has the same memory.
	const outer = blocks.length;
	const ends = [];
	for (let round = 0; round < 3; round++) {
		assert(own.arena_start() === 1, "an arena starts");
		assert(own.arena_start() === 0, "an arena in an arena");
		for (let i = 0; i < 200; i++) make();
		for (let i = 0; i < 50; i++) {
			const [it] = blocks.splice(outer + below(blocks.length - outer), 1);
			own.deallocate(it.at, it.size, it.align);
		}
		assert(blocks.slice(outer).every(check), "a block in an arena changed");
		own.arena_end();
		blocks.length = outer;
		assert(own.live() === start + outer, "an arena frees all of its own");
		assert(blocks.every(check), "an arena changed a block from before");
		ends.push(own.memory.buffer.byteLength);
	}
	for (const it of blocks.splice(0)) own.deallocate(it.at, it.size, it.align);
	assert(own.live() === start, "all blocks are back");

	// One size over and over takes no more memory.
	const before = own.memory.buffer.byteLength;
	for (let i = 0; i < 100_000; i++) own.deallocate(own.allocate(1000, 8), 1000, 8);
	assert(own.memory.buffer.byteLength === before, "memory grew for blocks that were free");
	for (const size of [0x7fff_fff1, 0xffff_ffff, 0x7fff_ffff]) {
		assert(own.allocate(size, 1) === 0 && own.allocate(size, 256) === 0, `a block of ${size} bytes`);
	}
	// The largest power of two alone is more than a block has room for, so the sum of both must not wrap.
	for (const size of [1, 0x7fff_fff0, 0x8000_0010, 0xffff_ffff]) {
		for (const name of ["allocate", "mir2llvm_allocate_zeroed"]) assert(own[name](size, 0x8000_0000) === 0, `${name}(${size}) aligned to 2 GiB`);
	}
	const zero = own.live();
	for (const align of [1, 8, 32]) {
		assert(own.mir2llvm_allocate_zeroed(0, align) === align, `zero-sized allocation at ${align}`);
		assert(own.live() === zero, `zero-sized allocation at ${align} changed live blocks`);
		own.deallocate(align, 0, align);
	}
	assert(own.live() === start, "no block is no block");
}

function invalidDeallocations(own) {
	const traps = (action, message) => {
		try {
			action();
		} catch (error) {
			if (error instanceof WebAssembly.RuntimeError) return;
			throw error;
		}
		throw new Error(message);
	};

	// A zero-sized deallocation is the allocator's no-op, including a null pointer.
	own.deallocate(0, 0, 16);
	traps(() => own.deallocate(0, 1, 8), "a nonzero null deallocation did not trap");

	const block = own.allocate(32, 8) >>> 0;
	traps(() => own.deallocate(block, 32, 3), "a non-power-of-two alignment did not trap");
	traps(() => own.deallocate(block, 32, 48), "a non-power-of-two over-alignment did not trap");
	traps(() => own.deallocate(block, 32, 24), "a non-power-of-two alignment did not trap");
	traps(() => own.deallocate(block, 0x8000_0000, 8), "an oversized deallocation did not trap");
	own.deallocate(block, 32, 8);
	traps(() => own.deallocate(block, 32, 8), "a double free did not trap");
}

function bytesInOrder(own, below) {
	for (const name of ["mir2llvm_compare_bytes", "memcmp", "bcmp"]) {
		assert(own[name](0, 0, 0) === 0, name);
	}
	const [a, b] = [own.allocate(64, 1) >>> 0, own.allocate(64, 1) >>> 0];
	const bytes = new Uint8Array(own.memory.buffer);
	for (let i = 0; i < 20_000; i++) {
		const size = below(33);
		for (let at = 0; at < size; at++) bytes[a + at] = bytes[b + at] = below(256);
		if (size && below(4)) bytes[b + below(size)] = below(256);
		let want = 0;
		for (let at = 0; at < size && want === 0; at++) want = Math.sign(bytes[a + at] - bytes[b + at]);
		for (const name of ["mir2llvm_compare_bytes", "memcmp"]) assert(Math.sign(own[name](a, b, size)) === want, name);
		assert((own.bcmp(a, b, size) === 0) === (want === 0), "bcmp");
	}
}

function wide(own, below) {
	const at = own.allocate(32, 16) >>> 0;
	const view = new BigUint64Array(own.memory.buffer, at, 2);
	const low = (it) => BigInt.asIntN(64, it);
	const high = (it) => BigInt.asIntN(64, it >> 64n);
	const number = () => {
		const word = () => [0n, 1n, 0xffff_ffffn, 0x8000_0000n, 0xffff_ffff_ffff_ffffn, 1n << 63n][below(12)] ??
			(BigInt(below(2 ** 32)) << 32n) | BigInt(below(2 ** 32));
		// Some are so small that a product of two fits just or not quite.
		return BigInt.asIntN(128, (word() << 64n) | word()) >> BigInt(below(2) ? 0 : below(128));
	};
	const call = (name, ...all) => {
		own[name](at, ...all);
		return BigInt.asIntN(128, (view[1] << 64n) | view[0]);
	};
	const check = (a, b, by) => {
		assert(call("__multi3", low(a), high(a), low(b), high(b)) === BigInt.asIntN(128, a * b), `${a} * ${b}`);
		const [product, flag] = [call("__muloti4", low(a), high(a), low(b), high(b), at + 16), new Int32Array(own.memory.buffer, at + 16, 1)[0]];
		assert(product === BigInt.asIntN(128, a * b), `${a} * ${b} without what overflows`);
		assert(flag === Number(product !== a * b), `whether ${a} * ${b} overflows`);

		const shift = BigInt(by);
		assert(call("__ashlti3", low(a), high(a), by) === BigInt.asIntN(128, a << shift), `${a} << ${by}`);
		assert(call("__ashrti3", low(a), high(a), by) === a >> shift, `${a} >> ${by}`);
		assert(call("__lshrti3", low(a), high(a), by) === BigInt.asIntN(128, BigInt.asUintN(128, a) >> shift), `${a} >>> ${by}`);
	};
	const min = -(1n << 127n);
	for (const a of [min, min + 1n, -1n, 0n, 1n, -min - 1n]) {
		for (const b of [-1n, 0n, 1n, 2n, 1n << 64n]) {
			for (const by of [0, 1, 63, 64, 65, 127]) check(a, b, by);
		}
	}
	for (let i = 0; i < 20_000; i++) check(number(), number(), below(128));
}

function limitedGrowth(own) {
	const size = 1 << 20;
	assert(own.arena_start() && !own.arena_start(), "arena before the first allocation");
	own.arena_end();
	const ptr = own.allocate(size, 16);
	assert(ptr && own.memory.buffer.byteLength === 33 * 65536, "grew by the exact request");
	new Uint8Array(own.memory.buffer)[ptr] = 77;
	assert(!own.mir2llvm_reallocate(ptr, size, size * 2, 16), "resize beyond maximum");
	assert(own.live() === 1 && new Uint8Array(own.memory.buffer)[ptr] === 77, "failed growth preserved owner");
	assert(own.mir2llvm_reallocate(ptr, size, 0, 16) === 16 && !own.live(), "zero-sized reallocation");
	assert(own.mir2llvm_reallocate(16, 0, size, 16) === ptr, "reused after failed growth");
	own.deallocate(ptr, size, 16);
}

export async function runtime({ module, limited }, host) {
	limitedGrowth((await WebAssembly.instantiate(await host.bytes(limited))).instance.exports);
	const { instance } = await WebAssembly.instantiate(await host.bytes(module));
	const below = random(20261227);
	for (const part of [invalidDeallocations, allocator, bytesInOrder, wide]) {
		part(instance.exports, below);
		host.goes();
	}
	return true;
}
