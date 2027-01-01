// What the binding itself does: who frees what and when, regions, arenas, and what it refuses.

export function assert(ok, message) {
	if (!ok) throw new Error(message);
}

export function refuses(Kind, run, why) {
	try {
		run();
	} catch (error) {
		assert(error instanceof Kind && error.message.includes(why), `${error?.stack} instead of ${why}`);
		return;
	}
	throw new Error(`accepted what is "${why}"`);
}

/** An instance, and how many blocks its allocator has out. `change` gives it other exports than its own. */
export async function started(folder, json, host, change = (it) => it, wasm = undefined) {
	const { instantiate } = await host.load(folder + "/index.mjs");
	wasm ??= await host.bytes(folder + "/index.wasm");
	const plain = WebAssembly.instantiate;
	let own;
	WebAssembly.instantiate = async (...given) => {
		const instance = await plain.apply(WebAssembly, given);
		own = instance.exports;
		return { exports: change(own) };
	};
	try {
		return { api: await instantiate(wasm, json), live: () => own.live(), memory: () => own.memory.buffer };
	} finally {
		WebAssembly.instantiate = plain;
	}
}

const encode = (text) => new TextEncoder().encode(text);

const showBytes = (api, value) => {
	let text;
	api.withView(value, (view) => { text = String(view); });
	return text;
};

function disposal({ api, live, memory }) {
	const { String: text, str, Vec_String: Strings, Vec_u8: Bytes, Option_str: Maybe, Option_u64: Time } = api.types;
	const { Claims, Lease, Reason, Closed } = api.moq_auth;
	const none = () => Time.make("None", {});
	const before = live();
	const make = () => Claims.make({ root: text.make("demo"), publish: Strings.make(["a", "b/c"].map(text.make)), subscribe: Strings.make([]) });

	const claims = make();
	assert(live() > before, "a value has memory");
	claims[Symbol.dispose]();
	claims[Symbol.dispose]();
	assert(live() === before, "disposing of a value frees all of it");
	refuses(TypeError, () => Claims.validate(claims), "moved handle");
	// A call that takes a value drops it.
	const taken = make();
	assert(api.split(Claims.validate(taken)).tag === "Ok" && live() === before, "a call frees what it takes");
	refuses(TypeError, () => Claims.validate(taken), "moved handle");

	// Each part of one that is taken apart has another owner.
	const { fields } = Claims.split(make());
	refuses(TypeError, () => Claims.make({ ...fields, root: fields.publish }), "wrong handle type");
	const joined = Claims.make(fields);
	assert(text.split(Claims.split(joined).fields.root) === "demo", "a part keeps its value");
	fields.publish[Symbol.dispose]();
	assert(live() > before, "the last parts still have memory");

	// A slice stays with who made it, and ends what has borrowed it.
	const start = live();
	const lease = Lease.new(none(), none(), 0n, 1n);
	const detail = str.make("quota");
	const closed = Lease.refuse(lease, Reason.make("Forbidden", {}), Maybe.make("Some", { _0: detail }));
	const { detail: shown, reason } = Closed.split(closed).fields;
	assert(text.split(api.split(shown).fields[0]) === "quota", "the text of a slice");
	reason[Symbol.dispose]();
	const borrower = Maybe.make("Some", { _0: detail });
	detail[Symbol.dispose]();
	refuses(TypeError, () => Maybe.split(borrower), "expired borrow");
	borrower[Symbol.dispose]();
	lease[Symbol.dispose]();
	assert(live() === start, "a slice's elements are freed once");

	// Callers have the path of the crate that re-exports a type, for its functions as for the type.
	const store = api.slab.StreamSlab.new(8, 2);
	assert(api.types.Option_slab_store_SliceRef !== undefined && api.slab_store === undefined, "one path for a type");
	store[Symbol.dispose]();
	api.call("slab::store::impl-StreamSlab::new", 8, 2)[Symbol.dispose]();
	assert(live() === start, "a slab is freed");

	// A view has the bytes themselves.
	const bytes = Bytes.make(Uint8Array.of(1, 2, 3));
	let viewBuffer;
	assert(showBytes(api, bytes) === "1,2,3", "a view is the module's memory");
	api.withView(bytes, (view) => { viewBuffer = view.buffer; });
	assert(viewBuffer !== memory() && viewBuffer.byteLength === 0, "a view is detached after its scope");
	refuses(TypeError, () => api.withView(bytes, () => api.arena(() => 0)), "re-entrant Wasm call");
	refuses(TypeError, () => api.withView(bytes, async () => 0), "can't wait");
	assert(String(Bytes.split(bytes)) === "1,2,3" && live() === start, "a copy is JavaScript's own");
	const strings = Strings.make([]);
	refuses(TypeError, () => api.withView(strings, () => 0), "no numeric list view");
	strings[Symbol.dispose]();
	refuses(TypeError, () => text.make(1), "expected a string");
}

function regions({ api, live, memory }, RegionPool) {
	const { check_detail } = api.moq_auth;
	api.region(0, 0);
	const before = live();
	const first = api.region(16, 4);
	first.write(Uint8Array.of(1, 2, 3, 4));
	assert(api.region(18, 2).readBytes()[0] === 3 && first.at % 16 === 0, "regions of one window share its bytes");
	refuses(RangeError, () => api.region(1 << 20, 1), "reserve()");
	for (const [offset, length] of [[-1, 1], [0, -1], [0.5, 1], [0, NaN]]) refuses(RangeError, () => api.region(offset, length), "invalid byte range");
	refuses(RangeError, () => api.reserve(2 ** 32), "invalid byte range");

	const own = api.reserve(3);
	own.write(Uint8Array.of(7, 8, 9));
	const view = own.readBytes();
	const large = api.reserve(memory().byteLength);
	assert(view.byteLength === 3 && String(own.readBytes()) === "7,8,9", "a region outlives its view");
	api.release(large);
	api.release(own);
	refuses(TypeError, () => own.readBytes(), "region from this instance");
	refuses(TypeError, () => api.release(own), "region from this instance");
	refuses(TypeError, () => api.release(first), "not a region of reserve()");

	// `copy` takes what is the module's own memory too, and `end` frees what it made.
	const copied = api.copy(first.readBytes());
	assert(String(copied.readBytes()) === "1,2,3,4" && copied.at !== first.at, "a copy");
	api.end();
	refuses(TypeError, () => copied.readBytes(), "region from this instance");
	assert(live() === before, "regions are back");

	const wrong = api.copy(Uint8Array.of(0xc0, 0x80));
	refuses(TypeError, () => check_detail(wrong), "");
	refuses(TypeError, () => check_detail({ at: 0, length: 4 }), "region from this instance");
	api.end();

	const pool = new RegionPool(api, 1200, 2);
	const slots = [pool.acquire(), pool.acquire()];
	refuses(RangeError, () => pool.acquire(), "exhausted");
	pool.release(slots[0]);
	refuses(TypeError, () => pool.release(slots[0]), "not checked out");
	const replacement = pool.acquire();
	refuses(TypeError, () => api.release(replacement), "pooled regions");
	refuses(TypeError, () => replacement.fill(() => pool[Symbol.dispose]()), "re-entrant Wasm call");
	pool.release(slots[1]);
	pool[Symbol.dispose]();
	refuses(TypeError, () => replacement.readBytes(), "region from this instance");
	assert(live() === before, "a pool's regions are back");
	const outer = new RegionPool(api, 1200, 2);
	api.arena(() => {
		const slot = outer.acquire();
		slot.write(Uint8Array.of(1));
		outer.release(slot);
		const again = outer.acquire();
		outer.release(again);
		refuses(TypeError, () => outer[Symbol.dispose](), "outside of the arena");
	});
	outer[Symbol.dispose]();
	assert(live() === before, "an outer pool is freed outside its arena");
}

function arenas({ api, live, memory }) {
	const { String: text, Vec_String: Strings } = api.types;
	const { Claims } = api.moq_auth;
	api.region(0, 0);
	const input = api.reserve(16);
	const outside = text.make("outside");
	const before = live();
	const request = (path) => {
		input.write(encode(path));
		const copied = api.copy(encode("demo"));
		assert(copied.length === 4, "a copy in an arena");
		const claims = Claims.make({ root: text.make("demo"), publish: Strings.make([text.make("a")]), subscribe: Strings.make([]) });
		const { tag } = api.split(Claims.validate(claims));
		return { tag, left: text.make("left"), copied };
	};
	const seen = api.arena(() => request("a"));
	assert(seen.tag === "Ok", "an arena gives what is JavaScript's");
	refuses(TypeError, () => text.split(seen.left), "expired arena");
	refuses(TypeError, () => seen.copied.readBytes(), "expired region");
	seen.left[Symbol.dispose]();
	assert(live() === before, "an arena frees what it left");
	const size = memory().byteLength;
	for (let i = 0; i < 5000; i++) api.arena(() => request("b"));
	assert(memory().byteLength === size && live() === before, "requests in arenas take no more memory");

	// What is from outside of it can't get in, as it could keep something of the arena's.
	refuses(TypeError, () => api.arena(() => text.split(outside)), "outside of the arena");
	refuses(TypeError, () => api.arena(() => outside[Symbol.dispose]()), "outside of the arena");
	refuses(TypeError, () => api.arena(() => api.release(input)), "outside of the arena");
	refuses(TypeError, () => api.arena(() => api.arena(() => 0)), "an arena within an arena");
	refuses(TypeError, () => api.arena(async () => 0), "can't wait");
	refuses(RangeError, () => api.arena(() => api.reserve(-1)), "invalid byte range");
	assert(live() === before && String(input.readBytes().slice(0, 1)) === "98", "an arena ends when what it runs throws");
	const kept = api.copy(encode("kept"));
	api.arena(() => api.end());
	assert(kept.readBytes()[0] === 107, "an arena leaves the copies from before");
	api.end();
	assert(text.split(outside) === "outside", "a handle from before is whole");
	api.release(input);
}

export async function binding({ folder }, host) {
	const json = await host.text(folder + "/index.json");
	const description = JSON.parse(json);
	const { bindings } = description;
	const { RegionPool, load } = await host.load(folder + "/index.mjs");
	const start = () => started(folder, json, host);
	disposal(await start());
	regions(await start(), RegionPool);
	arenas(await start());

	// `load` finds the files that are beside it.
	const api = await load();
	const names = [];
	for (const [name, written] of [["Option_u64", "Option<u64>"], ["Vec_String", "Vec<String>"]]) names[bindings.types[name].make[1]] = written;
	const { exercise } = await host.load(folder + "/consumer.mjs");
	exercise(api, names);
	const { request } = await host.load(folder + "/own.mjs");
	assert(request(api, encode("demo")) === "demo", "a request in an arena");
	return true;
}

/** What borrows from memory that is freed can't be read after, nor what was taken out of it. */
export async function borrows({ folder }, host) {
	const json = await host.text(folder + "/index.json");
	const { api, live } = await started(folder, json, host);
	const description = JSON.parse(json);
	const numbered = (name) => description.types.findIndex(name);
	const bytes = numbered((it) => it.vec);
	const set = numbered((it) => it.struct);
	const sets = numbered((it) => it.slice && description.memories[it.slice.memory].of === set);
	assert(bytes >= 0 && set >= 0 && sets >= 0, "a description with each type");

	const nothings = numbered((it) => it.slice && description.memories[it.slice.memory].linear === null);
	assert(nothings >= 0, "a list whose elements have no bytes");
	const sparse = [];
	sparse.length = 0x8000_0000;
	refuses(RangeError, () => api.copyIn(nothings, sparse), "array too long");
	for (const of of [nothings, bytes]) {
		for (const length of [-1, 1.5, 0x8000_0000]) refuses(RangeError, () => api.copyIn(of, { length }), "array too long");
	}
	const iterable = (function* () { yield 7; yield 8; })();
	assert(String(api.copyOut(api.copyIn(bytes, iterable))) === "7,8", "numbers from an iterable");

	const copied = api.t.same(api.copy(Uint8Array.of(1, 2, 3)));
	refuses(TypeError, () => api.withView(copied, () => 0), "shared slice");
	assert(String(api.copyOut(api.t.same(api.copy(Uint8Array.of(1, 2, 3))))) === "1,2,3", "a borrow of a region");
	api.end();
	refuses(TypeError, () => api.withView(copied, () => 0), "expired borrow");
	refuses(TypeError, () => api.copyOut(copied), "expired borrow");
	copied[Symbol.dispose]();
	const region = api.reserve(3);
	const lent = api.t.same(region);
	const other = api.reserve(3);
	api.release(other);
	assert(api.copyOut(lent).length === 3, "another region's end is none of its own");
	const last = api.t.same(region);
	api.release(region);
	refuses(TypeError, () => api.withView(last, () => 0), "expired borrow");
	last[Symbol.dispose]();
	assert(live() === 0, "nothing of a region is left");

	const made = () => api.copyIn(sets, [api.make(set, "", api.copyIn(bytes, [7, 8, 9]))]);
	const owner = made();
	const [first] = api.copyOut(api.t.all(owner));
	const [field] = api.split(first).fields;
	assert(String(api.copyOut(field)) === "7,8,9", "what a borrowed value has");
	const [second] = api.copyOut(api.t.all(owner));
	owner[Symbol.dispose]();
	refuses(TypeError, () => api.split(second), "expired borrow");
	for (const it of [field, second]) it[Symbol.dispose]();
	assert(live() === 0, "nothing of a slice is left");
	return true;
}

/** A call that may write to a region ends whatever borrows from it, and gets none of that itself. */
export async function lends({ folder }, host) {
	const { api, live } = await started(folder, await host.text(folder + "/index.json"), host);
	const { same, text, open, count, spoil, both, View } = api.t;
	// A shared slice has no view, so this copies another borrow of it, and leaves it as it was.
	const show = (it) => String(api.copyOut(api.split(View.make({ bytes: it })).fields[0]));
	const ended = (it, what) => {
		refuses(TypeError, () => api.withView(it, () => 0), "expired borrow");
		assert(it[Symbol.dispose]() === undefined, what);
	};
	const abcd = [97, 98, 99, 100];

	const own = api.reserve(4);
	const other = api.reserve(4);
	own.write(Uint8Array.from(abcd));
	other.write(Uint8Array.from(abcd));
	const word = text(own);
	refuses(TypeError, () => api.withView(word, () => 0), "no numeric list view");
	spoil(own);
	ended(word, "a text whose bytes are no text any more");
	own.write(Uint8Array.from(abcd));

	// The same bytes to write to and to read, in one call.
	const slice = same(own);
	refuses(TypeError, () => own.write(Uint8Array.of(1)), "active loans");
	refuses(TypeError, () => own.fill(() => 0), "active loans");
	const view = View.make({ bytes: slice });
	refuses(TypeError, () => both(own, view), "object is also borrowed");
	assert(String(own.readBytes()) === "97,98,99,100" && show(slice) === "97,98,99,100", "a refused call changes nothing");
	assert(both(other, view) === 4n && other.readBytes()[0] === 255 && show(slice) === "97,98,99,100", "another region is none of its own");
	slice[Symbol.dispose]();
	own.write(Uint8Array.from(abcd));

	// Those who only read share.
	const readers = [same(own), same(own)];
	assert(count(own) === 4n && readers.every((it) => show(it) === "97,98,99,100"), "readers share a region");
	const retained = [same(other), same(other)];
	retained[0][Symbol.dispose]();
	refuses(TypeError, () => other.write(Uint8Array.of(1)), "active loans");
	retained[1][Symbol.dispose]();
	other.write(Uint8Array.from(abcd));
	const left = api.reserve(4);
	const right = api.reserve(4);
	const leftBorrow = same(left);
	right.write(Uint8Array.of(9, 8, 7, 6));
	refuses(TypeError, () => left.write(Uint8Array.of(1)), "active loans");
	leftBorrow[Symbol.dispose]();
	left.write(Uint8Array.of(1));
	api.release(left);
	api.release(right);
	spoil(own);
	readers.forEach((it) => ended(it, "a reader after a change"));

	// Who may write is alone, until somebody else has the region.
	for (const use of [count, spoil, (it) => same(it)[Symbol.dispose](), (it) => open(it)[Symbol.dispose]()]) {
		const writer = open(own);
		api.copyInto(writer, Uint8Array.from(abcd));
		assert(String(own.readBytes()) === "97,98,99,100" && showBytes(api, writer) === "97,98,99,100", "it writes to the region");
		use(own);
		ended(writer, "a writer after another use");
	}
	for (const it of [own, other]) api.release(it);
	assert(live() === 0, "nothing of a region is left");

	// Each region of the window is a token of its own, also for bytes that another one has.
	const [whole, end, far, empty] = [api.region(16, 4), api.region(18, 2), api.region(20, 4), api.region(17, 0)];
	whole.write(Uint8Array.from(abcd));
	const first = same(whole);
	assert(count(end) === 2n && both(far, View.make({ bytes: first })) === 4n, "neighbours don't overlap");
	const none = same(empty);
	spoil(far);
	assert(show(first) === "97,98,99,100", "a change beside it");
	refuses(TypeError, () => both(end, View.make({ bytes: first })), "object is also borrowed");
	refuses(TypeError, () => both(api.region(16, 4), View.make({ bytes: first })), "object is also borrowed");
	spoil(end);
	ended(first, "a borrow of what another region changed");
	assert(show(none) === "", "no bytes are nobody's");
	const last = open(api.region(16, 4));
	count(end);
	ended(last, "a writer of what another region has");
	const again = same(api.region(16, 4));
	count(api.region(16, 4));
	assert(show(again) === "97,98,255,100", "a new borrow");
	return true;
}

/** Each allocation of each operation fails once, and leaves all handles and all memory as they were. */
export async function exhausted({ folder }, host) {
	const json = await host.text(folder + "/index.json");
	let left = Infinity;
	const { api, live } = await started(folder, json, host, (own) => ({
		...own,
		allocate: (size, align) => (left-- === 0 ? 0 : own.allocate(size, align)),
	}));
	const { types, memories } = JSON.parse(json);
	const bytes = types.findIndex((it) => it.vec);
	const pair = types.findIndex((it) => it.struct);
	const pairs = types.findIndex((it) => it.slice && memories[it.slice.memory].of === pair);
	const list = () => api.copyIn(bytes, [7, 8, 9]);
	const one = () => api.make(pair, "", list(), list());
	const disposed = (all) => all.forEach((it) => it?.[Symbol.dispose]?.());
	const operations = {
		"call by value": [() => [one()], (it) => [api.t.taken(it, 5n)], 2],
		"call by reference": [() => [api.copyIn(pairs, [one()])], (it) => [api.t.all(it)], 1],
		make: [() => [list(), list()], (a, b) => [api.make(pair, "", a, b)], 1],
		split: [() => [one()], (it) => api.split(it).fields, 2],
		"copyIn of bytes": [() => [], () => [list()], 2],
		"copyIn of handles": [() => [one(), one()], (a, b) => [api.copyIn(pairs, [a, b])], 2],
		"copyOut of handles": [() => [api.copyIn(pairs, [one(), one()])], (it) => api.copyOut(it), 2],
	};
	for (const [name, [make, run, count]] of Object.entries(operations)) {
		for (let at = 0; at <= count; at++) {
			const given = make();
			const before = live();
			left = at;
			let made = [];
			if (at < count) {
				refuses(RangeError, () => run(...given), "out of memory");
				assert(live() === before, `${name} leaves a block without the allocation ${at}`);
			} else made = run(...given);
			left = Infinity;
			disposed([...made, ...given]);
			assert(live() === 0, `${name} loses a handle without the allocation ${at}`);
		}
	}

	// What `copy` takes runs no code of the caller's between, and is all of its bytes, whatever it says of itself.
	class Odd extends Uint8Array {
		get byteLength() {
			return 2;
		}
		slice() {
			throw new Error("its own code");
		}
	}
	const shared = new Uint8Array(new WebAssembly.Memory({ initial: 1, maximum: 1, shared: true }).buffer, 0, 3);
	shared.set([1, 2, 3]);
	for (const [source, wanted] of [[Odd.of(1, 2, 3), "1,2,3"], [shared, "1,2,3"], [Uint8Array.of(1, 2, 3).subarray(1), "2,3"]]) {
		assert(String(api.copy(source).readBytes()) === wanted, `a copy of ${wanted}`);
	}
	api.end();
	assert(live() === 0, "nothing of a copy is left");
	return true;
}

/** What one call leaves in a thread local, the next one finds. */
export async function kept({ folder }, host) {
	const { api } = await started(folder, await host.text(folder + "/index.json"), host);
	assert([5, 7, 9].map((it) => api.t.swapped(it)).join() === "0,5,7", "a thread local keeps its value");
	refuses(TypeError, () => api.arena(() => 0), "may keep what an arena frees");
	return true;
}

/** After a trap nothing says what is in the memory, so the instance does nothing any more. */
export async function trapped({ folder }, host) {
	const json = await host.text(folder + "/index.json");
	const { api, live } = await started(folder, json, host);
	const { ops } = api;
	assert(ops.add_i128(-5n, 3n) === -2n && ops.sub_u128((1n << 128n) - 1n, 1n) === (1n << 128n) - 2n, "numbers of 128 bits");
	assert(ops.neg_isize(5n) === -5n && ops.cast_u32_usize(0xffff_ffff) === 0xffff_ffffn, "a usize is a bigint");
	refuses(RangeError, () => ops.add_usize(1n << 32n, 0n), "past 32 bits");
	refuses(RangeError, () => ops.add_isize(-(1n << 31n) - 1n, 0n), "past 32 bits");
	refuses(RangeError, () => ops.add_u8(256, 0), "out of range");
	assert(live() === 0, "numbers leave nothing");
	refuses(WebAssembly.RuntimeError, () => ops.add_u8(255, 1), "");
	refuses(Error, () => ops.add_u8(1, 1), "instance trapped");
	return true;
}

/** A zero wrapped as an optional non-zero value traps instead of becoming None. */
export async function reprValid({ folder }, host) {
	const { api } = await started(folder, await host.text(folder + "/index.json"), host);
	const some = api.t.wrapped(1);
	assert(some !== undefined && some !== null, "a valid niche value stays Some");
	refuses(WebAssembly.RuntimeError, () => api.t.wrapped(0), "");
	return true;
}

/** `Math.round` gives the higher of two at a tie, which for a number above zero is the one away from it. */
export async function rounds({ folder }, host) {
	const { api } = await started(folder, await host.text(folder + "/index.json"), host);
	const sizes = { f32: [Math.fround, 2 ** 23, 0.49999997], f64: [(it) => it, 2 ** 52, 0.49999999999999994] };
	for (const [name, [fit, whole, below]] of Object.entries(sizes)) {
		const all = [0, 0.25, below, 0.5, 0.75, 1, 1.5, 2.5, 3.4999, 1e6 + 0.5, whole / 2 - 0.5, whole / 2 + 0.5, whole - 1, whole + 1, 1e30, Infinity];
		for (const it of all.map(fit)) {
			for (const [given, wanted] of [[it, Math.round(it)], [-it, -Math.round(it)]]) {
				const got = api.t[name](given);
				assert(Object.is(got, wanted), `${name} rounds ${given} to ${got}`);
			}
		}
	}
	assert(Number.isNaN(api.t.maybe(NaN)), "a NaN stays one");
	refuses(TypeError, () => api.t.f64(NaN), "invalid scalar");
	refuses(RangeError, () => api.t.f32(0.1), "f32 is not exact");
	return true;
}

/** A callback can write anything to its view, so there is one only where that breaks nothing. */
export async function views({ folder }, host) {
	const json = await host.text(folder + "/index.json");
	const { api, live } = await started(folder, json, host);
	const { functions } = JSON.parse(json);
	const make = (name, items) => api.copyIn(functions.find((it) => it.export === `t::vec_${name}`).parameters[0].of, items);
	const lists = {
		u8: [Uint8Array, [1, 2], 255],
		i64: [BigInt64Array, [1n, -2n], -(2n ** 63n)],
		nan_f32: [Float32Array, [1.5, -2], NaN],
		nan_f64: [Float64Array, [1.5, -2], NaN],
	};
	const refused = { f32: [Float32Array, [1.5, -2], "NaN to f32 or f64"], f64: [Float64Array, [1.5, -2], "NaN to f32 or f64"], usize: [Uint32Array, [1n, 2n], "no fixed-width"] };
	const lend = (kind, name, Array) => {
		const region = api.reserve(2 * Array.BYTES_PER_ELEMENT);
		return { region, slice: api.t[`${kind}_${name}`](region) };
	};
	const written = (Array, last) => (view) => {
		assert(view instanceof Array && view.length === 2, `a view is ${Array.name}`);
		view[1] = last;
	};
	for (const [name, [Array, items, last]] of Object.entries(lists)) {
		const list = make(name, items);
		api.withView(list, written(Array, last));
		assert(String(api.copyOut(api.t[`vec_${name}`](list))) === String([items[0], last]), `Vec of ${name} has what the view wrote`);
		const { region, slice } = lend("unique", name, Array);
		api.withView(slice, written(Array, last));
		assert(Object.is(new Array(region.readBytes().buffer)[1], last), `&mut [${name}] has what the view wrote`);
		slice[Symbol.dispose]();
		api.release(region);
	}
	const never = () => { throw new Error("a refused view ran its callback"); };
	for (const [name, [Array, items, why]] of Object.entries(refused)) {
		const list = make(name, items);
		refuses(TypeError, () => api.withView(list, never), why);
		assert(String(api.copyOut(list)) === String(items), `a refusal leaves Vec of ${name} as it was`);
		const { region, slice } = lend("unique", name, Array);
		refuses(TypeError, () => api.withView(slice, never), why);
		slice[Symbol.dispose]();
		api.release(region);
	}
	for (const [name, [Array]] of Object.entries({ ...lists, ...refused })) {
		const { region, slice } = lend("shared", name, Array);
		refuses(TypeError, () => api.withView(slice, never), "shared slice");
		assert(api.copyOut(slice).length === 2, `&[${name}] has a copy`);
		api.release(region);
	}

	// Only a borrower that is still there is in the way, and not each call that had the list before.
	const list = make("u8", [1, 2]);
	assert(api.t.count(list) === 2n, "a call that borrows for its own time");
	api.withView(list, (view) => view.set([3, 4]));
	const borrowers = [api.t.lent(list), api.t.lent(list)];
	refuses(TypeError, () => api.withView(list, never), "also borrowed");
	assert(String(api.copyOut(borrowers[0])) === "3,4", "a refusal leaves the borrower");
	refuses(TypeError, () => api.withView(list, never), "also borrowed");
	borrowers[1][Symbol.dispose]();
	api.withView(list, (view) => view.set([5, 6]));
	const after = api.t.lent(list);
	assert(String(api.copyOut(after)) === "5,6", "a borrower after the view");
	const last = api.t.lent(list);
	list[Symbol.dispose]();
	refuses(TypeError, () => api.copyOut(last), "expired borrow");
	last[Symbol.dispose]();
	assert(live() === 0, "views leave nothing");
	return true;
}

/** Slices of `usize` and `isize` have elements of 32 bits. */
export async function words({ folder }, host) {
	const { api } = await started(folder, await host.text(folder + "/index.json"), host);
	const lent = (Words, all) => {
		const region = api.reserve(4 * all.length);
		region.fill((bytes) => new Words(bytes.buffer, bytes.byteOffset, all.length).set(all));
		return { region };
	};
	const whole = lent(Uint32Array, [5, 0xffff_fff7, 9]);
	assert(api.t.count(whole.region) === 3n, "how many there are");
	assert(api.t.second(whole.region) === 0xffff_fff7n, "the second");
	const signed = lent(Int32Array, [5, -7, 9]);
	api.t.negate(signed.region);
	const signedAfter = new Int32Array(signed.region.readBytes().buffer);
	assert(signedAfter.join() === "5,7,9", `it wrote ${signedAfter}`);
	refuses(RangeError, () => api.t.count(api.region(0, 6)), "not a multiple of element size");
	refuses(RangeError, () => api.t.count(api.region(2, 4)), "not aligned to element size");
	return true;
}
