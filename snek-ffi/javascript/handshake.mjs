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

// `borrowBytes` itself refuses it, before any call.
function shared(api) {
	if (typeof SharedArrayBuffer !== "function") return;
	refuses(() => api.borrowBytes(new Uint8Array(new SharedArrayBuffer(2))), TypeError, "ArrayBuffer-backed");
}
