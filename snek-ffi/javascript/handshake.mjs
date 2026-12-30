// That the package refuses an addon of another ABI before it binds anything, and what its wrappers do around a call. `slab`'s real
// functions are under all of it, but for what a test here puts in their place.
import { ok, refuses } from "./misuse.mjs";

// `bindNative` is the package's, `raw` its native functions, and `table` its `index.json`.
export function handshake({ bindNative, raw, table }) {
	const native = (change = {}) => ({ ...raw, ...change });
	skew(bindNative, native, raw, table);
	arity(raw);
	copies(bindNative, native, table);
	composites(bindNative, native, table);
	numbers(bindNative, native, table);
	shared(bindNative(native(), table));
}

function skew(bindNative, native, raw, table) {
	bindNative(raw, table);
	const contract = BigInt(table.contract);
	ok(raw["::contract"]() === contract, "the addon's contract isn't its table's");
	refuses(() => bindNative(raw, { ...table, contract: String(contract ^ 1n) }), TypeError, "ABI contract mismatch");
	refuses(() => bindNative(native({ "::contract": () => contract ^ 1n }), table), TypeError, "ABI contract mismatch");
	refuses(() => bindNative(native({ "::contract": undefined }), table), TypeError, "ABI contract mismatch");
	refuses(() => bindNative(native({ another: () => {} }), table), TypeError, "export table mismatch");
	for (const gone of ["::contract", "::free", "Cache::used"]) {
		const { [gone]: _, ...rest } = raw;
		refuses(() => bindNative(rest, table), TypeError, "export table mismatch");
	}
}

function arity(raw) {
	const cache = raw["Cache::new"](64, 4, 1000n);
	for (const args of [[], [cache, undefined], [cache, 1, 2, 3]]) {
		refuses(() => raw["Cache::used"](...args), TypeError, "wrong number of arguments");
	}
	refuses(() => raw["Cache::new"](64, 4), TypeError, "wrong number of arguments");
	refuses(() => raw["::contract"](1), TypeError, "wrong number of arguments");
	ok(raw["Cache::used"](cache) === 0n, "a refused call changed the cache");
	raw["::free"](cache);
}

// The table with one more function, over a type that it may add.
function more(table, name, parameters, result, types = []) {
	return {
		...table,
		types: [...table.types, ...types],
		functions: [...table.functions, { export: name, native: name, parameters, result }],
	};
}

// An opaque value that is `Copy` goes into any number of calls, and twice into one. Another one doesn't.
function copies(bindNative, native, table) {
	const at = (name) => table.names.indexOf(name);
	const [track, cache, truth] = [at("slab::cache::TrackId"), at("slab::cache::Cache"), at("bool")];
	ok(table.types[track].is_copy && !table.types[cache].is_copy, "which of them is `Copy`");
	const same = (of) => bindNative(
		native({ same: (a, b) => a === b }),
		more(table, "same", [{ of, access: "move" }, { of, access: "move" }], truth),
	);
	const api = same(track);
	const { Cache } = api.slab;
	const own = Cache.new(64, 4, 1000n);
	const id = api.split(Cache.open(own)).fields[0];
	ok(api.call("same", id, id) && api.call("same", id, id), "a copy went");
	ok(api.split(Cache.begin(own, id)).tag === "Some" && api.split(Cache.begin(own, id)).tag === "Some", "a call took a copy");
	const other = same(cache);
	const moved = other.slab.Cache.new(64, 4, 1000n);
	refuses(() => other.call("same", moved, moved), TypeError, "overlapping object borrows");
	other.call("same", moved, other.slab.Cache.new(64, 4, 1000n));
	refuses(() => other.slab.Cache.used(moved), TypeError, "moved handle");
}

// A composite of two handles, one of which the library refuses to free: no use of what is left of it goes through.
function composites(bindNative, native, table) {
	const of = table.names.indexOf("slab::cache::Cache");
	const members = [{ name: "a", of }, { name: "b", of }];
	const pair = { is: { struct: { name: "", members } }, handle: null, is_plain: false, is_copy: false, is_kept: false };
	const both = more(table, "pair", [], table.types.length, [pair]);
	for (const refused of [undefined, 0, 1]) {
		const freed = [];
		let made;
		const given = native();
		const api = bindNative(native({
			pair: () => made = [given["Cache::new"](64, 4, 1n), given["Cache::new"](64, 4, 1n)],
			"::free": (it) => {
				if (it === made[refused]) throw new TypeError("borrowed");
				freed.push(it);
				given["::free"](it);
			},
		}), both);
		const token = api.call("pair");
		const dispose = () => token[Symbol.dispose]();
		if (refused === undefined) dispose();
		else refuses(dispose, TypeError, "borrowed");
		const before = freed.length;
		dispose();
		ok(freed.length === before && new Set(freed).size === before, "a member was freed twice");
		ok(before === (refused === undefined ? 2 : 1), "a member that could be freed wasn't");
		refuses(() => api.split(token), TypeError, "moved handle");
	}
}

// Lists of each kind of number. No library here has one of other than bytes, so the functions of the lists are this test's: they keep
// what the wrapper gives native code, which has to be an array of numbers, or for bytes a typed array.
function numbers(bindNative, native, table) {
	const top = 2n ** 63n;
	const typed = {
		i8: [{ integer: [8, true] }, Int8Array.of(-128, -1, 127), [128, 1.5, 1n]],
		u8: [{ integer: [8, false] }, Uint8Array.of(0, 7, 255), [-1, 256, "1"]],
		i16: [{ integer: [16, true] }, Int16Array.of(-32768, -1, 32767), [32768]],
		u16: [{ integer: [16, false] }, Uint16Array.of(0, 256, 65535), [65536]],
		i32: [{ integer: [32, true] }, Int32Array.of(-(2 ** 31), -1, 2 ** 31 - 1), [2 ** 31]],
		u32: [{ integer: [32, false] }, Uint32Array.of(0, 65536, 2 ** 32 - 1), [2 ** 32]],
		i64: [{ integer: [64, true] }, BigInt64Array.of(-top, -1n, top - 1n), [top, 1]],
		u64: [{ integer: [64, false] }, BigUint64Array.of(0n, 2n ** 53n + 1n, 2n * top - 1n), [-1n, 2n * top, 1]],
		f32: ["single", Float32Array.of(-0, 1.5, Infinity), [NaN, 0.1, 1n]],
		f64: ["double", Float64Array.of(-0, 0.1, 5e-324), [NaN, 1n]],
		nan_f32: ["maybe_single", Float32Array.of(NaN, -0, 1.5), [0.1, 1n]],
		nan_f64: ["maybe_double", Float64Array.of(NaN, -0, 0.1), [1n]],
	};
	const others = {
		usize: [{ integer: [64, false] }, [0n, 2n ** 64n - 1n], [-1n, 1]],
		isize: [{ integer: [64, true] }, [-top, top - 1n], [top, 1]],
		bool: ["boolean", [true, false], [1]],
	};
	const same = (seen, wanted, what) => ok(
		seen.constructor === wanted.constructor && seen.length === wanted.length && wanted.every((it, i) => Object.is(it, seen[i])),
		`${what}: ${seen.constructor.name} ${seen}`,
	);

	const types = [...table.types];
	const given = {};
	const at = {};
	let last;
	const kind = (is, handle, word) => types.push({ is, handle, is_plain: !handle, is_copy: false, is_kept: false, word }) - 1;
	for (const [name, [is]] of Object.entries({ ...typed, ...others })) {
		const of = kind(is, null, name.endsWith("size"));
		at[name] = kind({ vec: of }, { make: `::make_${name}`, split: `::split_${name}`, write: null }, false);
		given[`::make_${name}`] = (items) => ({ items: last = items });
		given[`::split_${name}`] = ({ items }) => items;
	}
	const api = bindNative(native(given), { ...table, types });

	for (const [name, [, all, wrong]] of Object.entries(typed)) {
		const Kind = all.constructor;
		const turn = (items) => {
			const list = api.copyIn(at[name], items);
			ok(name === "u8" ? last.constructor === Uint8Array : Array.isArray(last), `what native code gets of ${name}`);
			return api.copyOut(list);
		};
		same(turn(all), all, name);
		same(turn(Array.from(all)), all, `${name} of an array`);
		same(turn(all.values()), all, `${name} of an iterator`);
		for (const none of [new Kind(0), []]) same(turn(none), new Kind(0), `no ${name}`);
		same(turn(new Kind([all[1], ...all]).subarray(1)), all, `a part of a buffer of ${name}`);
		const lies = new (class extends Kind {
			get length() { return 99; }
			get buffer() { throw new Error("its own buffer"); }
			[Symbol.iterator]() { throw new Error("its own iterator"); }
		})(all);
		same(turn(lies), all, `a subclass for ${name}`);
		if (typeof SharedArrayBuffer === "function") {
			const shared = new Kind(new SharedArrayBuffer(all.byteLength));
			shared.set(all);
			const seen = turn(shared);
			same(seen, all, `shared memory of ${name}`);
			ok(seen.buffer instanceof ArrayBuffer, "what another thread could change");
		}
		last = undefined;
		for (const it of wrong) refuses(() => turn([all[2], it]), Error, "");
		for (const it of [null, undefined]) refuses(() => turn(it), TypeError, "");
		const gone = all.slice();
		structuredClone(gone.buffer, { transfer: [gone.buffer] });
		refuses(() => turn(gone), TypeError, "");
		ok(last === undefined, `native code got wrong ${name}`);
	}
	for (const name of ["f32", "f64"]) refuses(() => api.copyIn(at[name], typed[`nan_${name}`][1]), TypeError, "invalid scalar");

	for (const [name, [, all, wrong]] of Object.entries(others)) {
		same(api.copyOut(api.copyIn(at[name], all)), all, name);
		for (const it of wrong) refuses(() => api.copyIn(at[name], [all[0], it]), Error, "");
	}
}

// `borrowBytes` itself refuses it, before any call.
function shared(api) {
	if (typeof SharedArrayBuffer !== "function") return;
	refuses(() => api.borrowBytes(new Uint8Array(new SharedArrayBuffer(2))), TypeError, "ArrayBuffer-backed");
}
