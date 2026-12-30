// Lists of numbers, which JavaScript has as typed arrays if their width is fixed.
import { KINDS, same } from "./arrays.mjs";
import { assert, refuses, started } from "./binding.mjs";

// The numbers beside those of each type, and what is no number of it.
const WRONG = {
	i8: [-129, 128, 1.5, NaN, "1", 1n],
	u8: [-1, 256, 1.5, NaN, "1", 1n],
	i16: [-32769, 32768],
	u16: [-1, 65536],
	i32: [-(2 ** 31) - 1, 2 ** 31],
	u32: [-1, 2 ** 32],
	i64: [-(2n ** 63n) - 1n, 2n ** 63n, 1],
	u64: [-1n, 2n ** 64n, 1],
	f32: [0.1, NaN, 1n],
	f64: [NaN, 1n, "1"],
	nan_f32: [0.1, 1n],
	nan_f64: [1n, "1"],
};

// What stays an array.
const OTHERS = {
	usize: [0n, 2n ** 32n - 1n],
	isize: [-(2n ** 31n), 2n ** 31n - 1n],
	u128: [0n, 2n ** 128n - 1n],
	i128: [-(2n ** 127n), 2n ** 127n - 1n],
	bool: [true, false],
};

export async function lists({ folder, isLittle }, host) {
	const json = await host.text(folder + "/index.json");
	const { api, live, memory } = await started(folder, json, host);
	const { functions } = JSON.parse(json);
	const listOf = (name) => functions.find((it) => it.export === `t::vec_${name}`).parameters[0].of;
	/** Into the module, through a function, and back. */
	const turn = (name, items) => api.copyOut(api.t[`vec_${name}`](api.copyIn(listOf(name), items)));

	for (const [name, all] of Object.entries(KINDS)) {
		const Kind = all.constructor;
		const size = Kind.BYTES_PER_ELEMENT;
		const seen = turn(name, all);
		same(seen, all, name);
		assert(seen.buffer !== all.buffer && seen.buffer !== memory() && seen.buffer.byteLength === all.byteLength, `${name} is a copy`);
		same(turn(name, new Kind(0)), new Kind(0), `no ${name}`);
		same(turn(name, []), new Kind(0), `no ${name} of an array`);

		// Whatever else gives the same numbers, each of which is checked.
		same(turn(name, Array.from(all)), all, `${name} of an array`);
		same(turn(name, all.values()), all, `${name} of an iterator`);
		same(turn(name, { ...Array.from(all), length: all.length }), all, `${name} by index`);
		const small = typeof all[0] === "bigint" ? [new BigInt64Array([1n, 2n]), new BigUint64Array([1n, 2n])] : [Uint8Array.of(1, 2), Float64Array.of(1, 2)];
		for (const it of small) same(turn(name, it), Kind.from(it), `${name} of ${it.constructor.name}`);
		const before = live();
		for (const it of WRONG[name]) refuses(Error, () => turn(name, [all.at(-1), it]), "");
		refuses(typeof all[0] === "bigint" ? RangeError : Error, () => turn(name, typeof all[0] === "bigint" ? Int32Array.of(1) : BigInt64Array.of(1n)), "");
		for (const it of [null, undefined]) refuses(TypeError, () => turn(name, it), "");
		assert(live() === before, `a refused ${name} leaves nothing`);

		// What a caller can still change, and what lies about itself.
		const wide = new Kind([all[1], ...all, all[1]]);
		same(turn(name, wide.subarray(1, -1)), all, `a part of a buffer of ${name}`);
		const lies = new (class extends Kind {
			get length() { return 99; }
			get byteOffset() { return size; }
			get buffer() { throw new Error("its own buffer"); }
			[Symbol.iterator]() { throw new Error("its own iterator"); }
		})(all);
		same(turn(name, lies), all, `a subclass for ${name}`);
		if (typeof SharedArrayBuffer === "function") {
			const shared = new Kind(new SharedArrayBuffer(all.byteLength));
			shared.set(all);
			same(turn(name, shared), all, `shared memory of ${name}`);
		}
		const gone = all.slice();
		structuredClone(gone.buffer, { transfer: [gone.buffer] });
		refuses(TypeError, () => turn(name, gone), "");

		// All of the module's own memory, which has to grow for it and so goes away.
		if (name !== "f32" && name !== "f64") {
			const aliased = new Kind(memory());
			const kept = aliased.slice();
			same(turn(name, aliased), kept, `the module's memory as ${name}`);
			assert(aliased.length === 0, "the memory grew");
			refuses(TypeError, () => turn(name, aliased), "");
		}

		for (const kind of ["shared", "unique"]) {
			const region = api.reserve(all.byteLength);
			region.write(new Uint8Array(all.buffer));
			same(api.copyOut(api.t[`${kind}_${name}`](region)), all, `a ${kind} slice of ${name}`);
			same(new Kind(region.readBytes().buffer), all, "whose elements stay");
			const none = api.region(3 * size, 0);
			same(api.copyOut(api.t[`${kind}_${name}`](none)), new Kind(0), `an empty ${kind} slice of ${name}`);
			api.release(region);
		}
		if (!isLittle && name.startsWith("nan")) {
			const list = api.copyIn(listOf(name), all);
			refuses(TypeError, () => api.withView(list, () => 0), "bytes of each number reversed");
			list[Symbol.dispose]();
		}
	}
	for (const name of ["f32", "f64"]) refuses(TypeError, () => turn(name, KINDS[`nan_${name}`]), "invalid scalar");

	for (const [name, all] of Object.entries(OTHERS)) {
		const seen = turn(name, all);
		assert(Array.isArray(seen) && seen.length === all.length && seen.every((it, i) => it === all[i]), `${name}: ${seen}`);
		assert(Array.isArray(turn(name, [])), `no ${name}`);
	}
	assert(Array.isArray(turn("usize", BigUint64Array.of(1n))), "a typed array gives the numbers of a word too");
	refuses(TypeError, () => turn("bool", Uint8Array.of(1)), "invalid scalar");
	// Only the window of `region` is left.
	assert(live() === 1, "no list leaves a block");
	return true;
}
