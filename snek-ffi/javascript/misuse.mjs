// What no recorded call has, in each engine: wrong values, handles that are gone, threads, and collections.

export function ok(is, what) {
	if (!is) throw new Error(what);
}

export function refuses(run, type, why) {
	let gave;
	try {
		gave = run();
	} catch (error) {
		if (error instanceof type && error.message.includes(why)) return;
		throw new Error(`not refused as ${type.name} "${why}": ${error.stack}`);
	}
	throw new Error(`accepted, though ${why}: ${gave}`);
}

export const hex = (bytes) => Array.from(bytes, (it) => it.toString(16).padStart(2, "0")).join("");
const some = (api, option) => {
	const { tag, fields } = api.split(option);
	ok(tag === "Some", "None");
	return fields[0];
};

// `slab` and `moq_wire` are their packages' APIs, `raw` the native functions of `slab` under that,
// `table` what its `index.json` says of them, and `collect()` collects garbage.
export function misuse({ slab, moq_wire, raw, table, collect }) {
	numbers(slab, moq_wire);
	handles(slab, moq_wire);
	bytes(slab);
	native(raw);
	collections(slab, raw, collect);
	garbage(raw, table, (n) => raw["StreamSlab::new"](n, 1));
}

// Beyond 2^53 a `number` has no exact value, so none crosses as one.
function numbers(slab, moq_wire) {
	const { Cache } = slab.slab;
	for (const it of [2n ** 64n, -1n]) refuses(() => Cache.new(64, 4, it), RangeError, "out of range");
	refuses(() => Cache.new(64, 4, 1000), RangeError, "out of range");
	for (const it of [2 ** 32, -1, 1.5, NaN, Infinity, "1", 1n, undefined]) {
		refuses(() => Cache.new(it, 4, 1n), RangeError, "out of range");
	}
	ok(Object.is(typeof Cache.used(Cache.new(64, 4, 1n)), "bigint"), "a u64");
	const { Vec_u8 } = moq_wire.types;
	const { Token } = moq_wire.moq_ietf;
	refuses(() => Vec_u8.make({ length: -1 }), RangeError, "array too long");
	for (const kind of [0n, 1n, 2n ** 53n - 1n, 2n ** 53n, 2n ** 53n + 1n, 2n ** 63n - 1n, 2n ** 63n, 2n ** 63n + 1n, 2n ** 64n - 1n]) {
		const token = Token.make({ kind, value: Vec_u8.make([7]) });
		const { fields } = Token.split(token);
		ok(fields.kind === kind, `${kind} came back as ${fields.kind}`);
		ok(Vec_u8.split(fields.value).join() === "7", "its bytes");
	}
	for (const kind of [2n ** 64n, 2n ** 128n, -1n, 5]) {
		const value = Vec_u8.make([7]);
		refuses(() => Token.make({ kind, value }), RangeError, "out of range");
		ok(Vec_u8.split(value).join() === "7", "a refused call took a handle");
	}
}

function handles(slab, moq_wire) {
	const { Cache, StreamSlab } = slab.slab;
	const cache = Cache.new(64, 4, 1000n);
	cache[Symbol.dispose]();
	cache[Symbol.dispose]();
	refuses(() => Cache.used(cache), TypeError, "moved handle");
	refuses(() => Cache.used({}), TypeError, "moved handle");
	refuses(() => Cache.used(null), TypeError, "handle");
	const store = StreamSlab.new(16, 2);
	refuses(() => Cache.used(store), TypeError, "wrong handle type");
	refuses(() => Cache.used(Object.create(store)), TypeError, "handle");
	// Its class could make one of anything.
	ok(store.constructor === Object, "a handle leads to its class");
	// Of another library, though it looks the same.
	refuses(() => moq_wire.copyOut(store), TypeError, "handle");

	const piece = some(slab, StreamSlab.append(store, slab.borrowBytes(new Uint8Array([1, 2, 3]))));
	const lent = some(slab, StreamSlab.get(store, piece));
	refuses(() => StreamSlab.extend(piece, piece, slab.borrowBytes(new Uint8Array(1))), TypeError, "wrong handle type");
	const before = slab.types.Slice_u8.bytes(some(slab, StreamSlab.get(store, piece)));
	ok(hex(before) === "010203", "lent bytes");
	StreamSlab.trim(store);
	refuses(() => slab.types.Slice_u8.bytes(lent), TypeError, "expired borrow");
	StreamSlab.release(store, piece);
	refuses(() => StreamSlab.release(store, piece), TypeError, "moved handle");
	refuses(() => StreamSlab.get(store, piece), TypeError, "moved handle");

	const tail = some(slab, StreamSlab.tail(store, 2));
	slab.copyInto(tail, [5, 6]);
	refuses(() => slab.copyInto(tail, new Uint8Array(17)), RangeError, "");
	const written = some(slab, StreamSlab.publish(store, 2));
	refuses(() => slab.copyInto(tail, [1]), TypeError, "expired borrow");
	ok(hex(slab.copyBytes(some(slab, StreamSlab.get(store, written)))) === "0506", "what was written");
	store[Symbol.dispose]();
	refuses(() => StreamSlab.get(store, written), TypeError, "moved handle");

	const { Vec_u8, String } = moq_wire.types;
	const list = Vec_u8.make([1]);
	Vec_u8.split(list);
	refuses(() => Vec_u8.split(list), TypeError, "moved handle");
	for (const text of ["", "déjà vu", "🦀", "\ufeffx", "\u0000"]) ok(String.split(String.make(text)) === text, text);
	// Half of a pair is no text, and `TextEncoder` has another in its place, as the web has it.
	ok(String.split(String.make("\ud800")) === "\ufffd", "half of a pair");
}

function bytes(slab) {
	const { StreamSlab } = slab.slab;
	const store = StreamSlab.new(16, 4);
	const whole = new Uint8Array([0, 1, 2, 3, 4, 5]);
	if (typeof Buffer === "function") {
		const original = Buffer.from([1, 2, 3]);
		const copy = slab.borrowBytes(original).readBytes();
		copy[0] = 9;
		ok(original[0] === 1, "readBytes copied a Buffer");
	}
	const read = (piece) => hex(slab.copyBytes(some(slab, StreamSlab.get(store, piece))));
	const piece = some(slab, StreamSlab.append(store, slab.borrowBytes(whole.subarray(2, 5))));
	ok(read(piece) === "020304", "a part of a buffer");
	whole.fill(9);
	ok(read(piece) === "020304", "a published piece changed");
	ok(read(some(slab, StreamSlab.append(store, slab.borrowBytes(new Uint8Array(0))))) === "", "no bytes");
	refuses(() => slab.borrowBytes([1]), TypeError, "expected Uint8Array");
	refuses(() => slab.borrowBytes(new Uint16Array(1)), TypeError, "expected Uint8Array");
	refuses(() => StreamSlab.append(store, new Uint8Array(1)), TypeError, "region");
	const copied = slab.copy(whole);
	slab.end();
	refuses(() => StreamSlab.append(store, copied), TypeError, "region");
	if (typeof SharedArrayBuffer === "function") {
		refuses(() => StreamSlab.append(store, slab.borrowBytes(new Uint8Array(new SharedArrayBuffer(2)))), TypeError, "");
	}
	if (typeof ArrayBuffer.prototype.transfer === "function") {
		const gone = new Uint8Array([1, 2]);
		const view = slab.borrowBytes(gone);
		gone.buffer.transfer();
		refuses(() => StreamSlab.append(store, view), TypeError, "detached");
	}
	if (typeof ArrayBuffer.prototype.resize === "function") {
		const buffer = new ArrayBuffer(2, { maxByteLength: 4 });
		const tracking = new Uint8Array(buffer);
		Object.defineProperties(tracking, { length: { value: 8 }, byteOffset: { value: 4 } });
		const view = slab.borrowBytes(tracking);
		buffer.resize(4);
		ok(view.at === 0 && view.length === 2 && view.fill((bytes) => bytes.length) === 2, "borrowed range changed");
		ok(view.readBytes().length === 2, "resizing grew a borrowed region");
		buffer.resize(0);
		refuses(() => view.readBytes(), TypeError, "resized ArrayBuffer");
		refuses(() => view.fill(() => {}), TypeError, "resized ArrayBuffer");
		refuses(() => view.write(new Uint8Array()), TypeError, "resized ArrayBuffer");
	}
	store[Symbol.dispose]();
	fills(slab);
}

// Memory that grows or is used again while a callback fills it would lose what the callback writes.
function fills(slab) {
	const { StreamSlab } = slab.slab;
	const store = StreamSlab.new(16, 4);
	const region = slab.reserve(4);
	const inner = [
		() => slab.reserve(1 << 20),
		() => slab.region(1 << 20, 1),
		() => slab.copy(new Uint8Array(1 << 20)),
		() => slab.end(),
		() => region.write([1]),
		() => region.fill(() => 0),
		() => StreamSlab.append(store, region),
	];
	region.fill((into) => {
		for (const run of inner) refuses(run, TypeError, "re-entrant");
		into.set([1, 2, 3, 4]);
	});
	ok(hex(region.readBytes()) === "01020304", "a fill lost its bytes");
	refuses(() => region.fill(() => { throw new RangeError("the callback's own"); }), RangeError, "the callback's own");
	refuses(() => region.fill(async () => 0), TypeError, "can't wait");
	region.write([5]);
	ok(hex(region.readBytes()) === "05020304", "a fill that threw ended");
	store[Symbol.dispose]();
}

// Whoever finds the native functions can't break them either.
function native(raw) {
	const cache = raw["Cache::new"](64, 4, 1000n);
	refuses(() => raw["Cache::used"](), TypeError, "");
	// Not also an object with a handle as its prototype: V8 crashes as it makes one of any external. The API gives nobody an external.
	for (const it of [undefined, null, 1, 1n, "x", {}, [], () => {}, Symbol(), new Proxy({}, {})]) {
		refuses(() => raw["Cache::used"](it), TypeError, "");
		refuses(() => raw["::free"](it), TypeError, "");
	}
	raw["::free"](cache);
	raw["::free"](cache);
	refuses(() => raw["Cache::used"](cache), TypeError, "moved handle");
	const store = raw["StreamSlab::new"](16, 2);
	refuses(() => raw["Cache::used"](store), TypeError, "");
	const append = (it) => raw["StreamSlab::append"](store, it);
	const forged = [
		Object.create(Uint8Array.prototype),
		Object.defineProperty({ buffer: new ArrayBuffer(4), byteOffset: 0, byteLength: 4 }, Symbol.toStringTag, { value: "Uint8Array" }),
		new Uint16Array(2),
		new Uint8ClampedArray(2),
		new DataView(new ArrayBuffer(2)),
		new ArrayBuffer(2),
	];
	for (const it of forged) refuses(() => append(it), TypeError, "");
	// Its own properties say something else than what it is.
	const lies = new Uint8Array([1, 2]);
	for (const name of ["length", "byteLength", "byteOffset"]) Object.defineProperty(lies, name, { value: 1000 });
	Object.defineProperty(lies, "buffer", { value: new ArrayBuffer(1) });
	const lent = raw["StreamSlab::get"](store, append(lies));
	ok(hex(raw["::read_Bytes"](lent)) === "0102", "bytes that lie");
	raw["::free"](store);
	refuses(() => raw["::read_Bytes"](lent), TypeError, "");
}

// A borrow keeps what lent it, and what nothing has is dropped.
function collections(slab, raw, collect) {
	const { StreamSlab } = slab.slab;
	const lent = (() => {
		const store = StreamSlab.new(4096, 2);
		const piece = some(slab, StreamSlab.append(store, slab.borrowBytes(new Uint8Array(4096).fill(3))));
		return some(slab, StreamSlab.get(store, piece));
	})();
	for (let i = 0; i < 3; i++) {
		for (let n = 0; n < 2000; n++) raw["StreamSlab::append"](raw["StreamSlab::new"](4096, 1), new Uint8Array(4096));
		collect();
	}
	ok(slab.types.Slice_u8.bytes(lent).every((it) => it === 3), "a borrow outlived its bytes");
}

// Calls each native function with values of the right types, but for some: it may refuse those or not, but nothing else. `within` calls one
// too, in the middle of another call.
export function garbage(raw, { functions, types }, within) {
	let seed = 1;
	const below = (n) => {
		seed = (Math.imul(seed, 1103515245) + 12345) >>> 0;
		return (seed >>> 8) % n;
	};
	const one = (all) => all[below(all.length)];
	const whatever = [undefined, null, true, 0, -1, 2.5, 2 ** 40, 0n, 2n ** 64n, -(2n ** 70n), "text", {}, new Uint8Array(3), Symbol()];
	const handles = types.map(() => []);
	const keep = (of, it) => {
		const { is, handle } = types[of];
		if (it !== null && is.option) keep(is.option[0], is.option[1] ? it[0] : it);
		else if (it !== null && handle) handles[of][below(8)] = it;
	};
	const right = (of) => {
		const { is } = types[of];
		if (is.integer) return is.integer[0] > 32 ? BigInt(below(100)) : below(65);
		// No function of a crate's has to give the bytes that another takes.
		if (types[is.vec]?.is.integer?.[0] === 8 && !below(4)) keep(of, raw[types[of].handle.make](new Uint8Array(below(20))));
		// Nor the list of others that one takes.
		if (types[is.vec]?.is_copy && handles[is.vec].length && !below(4)) {
			keep(of, raw[types[of].handle.make](Array.from({ length: below(4) }, () => one(handles[is.vec]))));
		}
		return is.lent !== undefined ? new Uint8Array(below(20)) : handles[of].length ? one(handles[of]) : undefined;
	};
	const wrong = () => {
		if (below(4)) return below(2) ? one(whatever) : one(one(handles));
		const made = Array.from({ length: below(4) }, wrong);
		// Reading it runs code, which calls the library in the middle of a call.
		return Object.defineProperty(made, "0", { get: () => within(8) });
	};
	const calls = functions.filter((it) => !it.export.endsWith("_cases"));
	const others = Object.keys(raw).filter((it) => it.startsWith("::"));
	const seen = { refused: 0, went: 0 };
	for (let i = 0; i < 40000; i++) {
		const fn = one(calls);
		const isOther = below(12) === 0;
		try {
			const args = isOther ? [wrong(), wrong()] : fn.parameters.map(({ of }) => below(20) ? right(of) : wrong());
			if (fn.is_async && !isOther) args.push(below(20) ? () => {} : wrong());
			// A cache makes slabs of the size that it is told.
			if (fn.native.endsWith("::new") && args.some((it) => typeof it === "number" && it > 64)) continue;
			const it = raw[isOther ? one(others) : fn.native](...args);
			if (!isOther && !fn.is_async) keep(fn.result, it);
			seen.went++;
		} catch (error) {
			if (!(error instanceof TypeError || error instanceof RangeError)) throw error;
			seen.refused++;
		}
	}
	ok(seen.refused > 5000 && seen.went > 5000, `${seen.refused} refused and ${seen.went} went well`);
}
