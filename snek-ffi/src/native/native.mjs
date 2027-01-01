// The API over native functions, which take and give raw values: `native.rs` says what those are. Only a token of this module leads to
// one, so nothing from outside reaches the native code but numbers, and bytes of JavaScript's own.
import { arrayOf, bind, bufferOf, check, decode, isKind, lengthOf, numbersOf, offsetOf } from "./shared.mjs";

export function bindNative(native, { contract, functions, types, bindings }) {
	const expected = new Set(["::contract", "::free", ...functions.map((fn) => fn.native)]);
	if (functions.some((fn) => fn.is_async)) expected.add("::cancel");
	for (const { handle } of types) for (const name of [handle?.make, handle?.split, handle?.write]) if (name) expected.add(name);
	const actual = Object.keys(native).sort();
	const wanted = [...expected].sort();
	if (actual.length !== wanted.length || actual.some((name, i) => name !== wanted[i])) {
		throw new TypeError("native export table mismatch");
	}
	const expectedContract = BigInt(contract);
	if (typeof native["::contract"] !== "function" || native["::contract"]() !== expectedContract) {
		throw new TypeError("native ABI contract mismatch");
	}
	const exports = new Map(functions.map((fn) => [fn.export, fn]));
	// The parts of each type that has some, as `variants` of the web's description: an `Option` has two.
	const none = { name: "None", members: [] };
	const shapes = types.map(({ is }) => {
		if (is.struct) return [is.struct];
		if (is.option) return [none, { name: "Some", members: [{ name: null, of: is.option[0] }] }];
		return is.enum;
	});
	const byte = { integer: [8, false] };
	// `number` is the type of the elements if there is a typed array for them. Native code has bytes as one, and other numbers as an array.
	const lists = types.map(({ is }) => {
		if (is === "string" || is === "text") return { isText: true, number: byte, isBytes: true };
		const of = is.vec ?? is.lent;
		if (of === undefined) return undefined;
		const Kind = types[of].word ? undefined : arrayOf(types[of].is);
		return { of, isText: false, number: Kind && types[of].is, isBytes: Kind === Uint8Array };
	});
	const isLent = (of) => types[of].is === "text" || types[of].is.lent !== undefined;

	// Whether a value of a type has something that only native code can end, or a borrow.
	function reaches(found) {
		const known = types.map(() => false);
		for (let isDone = false; !isDone;) {
			isDone = true;
			types.forEach((_, of) => {
				if (known[of]) return;
				const parts = types[of].handle ? [] : (shapes[of] ?? []).flatMap((it) => it.members);
				if (found(of) || parts.some((it) => known[it.of])) {
					known[of] = true;
					isDone = false;
				}
			});
		}
		return known;
	}
	const owns = reaches((of) => types[of].handle !== null && !types[of].is_plain && !isLent(of));
	// A value that borrows owns its use of the lender too, which only `::free` or a move ends.
	const lends = reaches((of) => isLent(of) || types[of].is_kept);

	// What a handle has is private to it, and so are the handles of each `load`. A `WeakMap` would have the garbage collector go over all.
	class Handle {
		#item;
		constructor(item) { this.#item = item; }
		static get(it) {
			const item = typeof it === "object" && it !== null && #item in it ? it.#item : undefined;
			return item?.of === undefined ? undefined : item;
		}
		static end(it) {
			const item = it.#item;
			item.of = item.raw = item.keep = undefined;
		}
		[Symbol.dispose]() {
			const item = Handle.get(this);
			if (!item) return;
			// Reserve a composite before freeing any member. If a later member refuses,
			// the caller cannot retain a half-moved live composite. Opaque handles
			// retain the old failure-atomic native check.
			const { of, raw } = item;
			const composite = !types[of].handle;
			if (composite) Handle.end(this);
			// It throws while something borrows the value, which stays as it was then.
			free(of, raw);
			if (!composite) Handle.end(this);
		}
	}
	class View {
		#own;
		constructor(own) {
			// An out-of-bounds typed array reports zero for both offset and length.
			Uint8Array.prototype.values.call(own);
			this.at = offsetOf(own);
			this.length = lengthOf(own);
			// Pin the original extent even if the caller's view tracks growth.
			this.#own = new Uint8Array(bufferOf(own), this.at, this.length);
			Object.freeze(this);
		}
		#live() {
			if (lengthOf(this.#own) !== this.length) throw new TypeError("detached or resized ArrayBuffer");
			if (this.length === 0) Uint8Array.prototype.values.call(this.#own);
			return this.#own;
		}
		write(source, offset = 0) {
			if (!(source instanceof Uint8Array)) throw new TypeError("expected Uint8Array");
			this.#live();
			if (!Number.isSafeInteger(offset) || offset < 0 || offset > this.length) throw new RangeError("invalid byte offset");
			if (source.byteLength > this.length - offset) throw new RangeError("too many bytes");
			this.#own.set(source, offset);
		}
		readBytes() { return new Uint8Array(this.#live()); }
		fill(run) {
			if (typeof run !== "function") throw new TypeError("expected fill callback");
			const result = run(this.#live());
			if (typeof result?.then === "function") throw new TypeError("a region fill can't wait");
			return result;
		}
		static get(it) {
			if (typeof it !== "object" || it === null || !(#own in it)) return undefined;
			return it.#live();
		}
	}
	// No handle leads to its class, which could make one of anything.
	for (const { prototype } of [Handle, View]) {
		delete prototype.constructor;
		Object.freeze(prototype);
	}

	function free(of, raw) {
		if (!owns[of]) return;
		if (types[of].handle) {
			native["::free"](raw);
			return;
		}
		const { parts, members } = open(of, raw);
		// One that refuses keeps none of the others alive: the caller has no handle left to end them with.
		const refused = [];
		members.forEach((member, i) => {
			try { free(member.of, parts[i]); } catch (error) { refused.push(error); }
		});
		if (refused.length) throw refused[0];
	}

	// `keep` has what lent the borrows in it, which has to stay for as long as they do.
	function wrap(of, raw, keep) {
		const { is } = types[of];
		if (["unit", "boolean", "single", "double", "maybe_single", "maybe_double"].includes(is) || is.integer) return raw;
		return Object.freeze(new Handle({ of, raw, keep: lends[of] ? keep : null }));
	}

	function get(token) {
		const item = Handle.get(token);
		if (!item) throw new TypeError("foreign or moved handle");
		return item;
	}

	// The variant of a raw value that isn't a handle, and the raw values of its fields.
	function open(of, raw) {
		const { is } = types[of];
		if (is.struct) return { ...is.struct, parts: raw };
		if (is.option) {
			const [, some] = shapes[of];
			return raw === null ? { ...none, parts: [] } : { ...some, parts: is.option[1] ? raw : [raw] };
		}
		return Array.isArray(raw) ? { ...is.enum[raw[0]], parts: raw.slice(1) } : { ...is.enum[raw], parts: [] };
	}

	function close(of, tag, parts) {
		const { is } = types[of];
		if (is.struct) return parts;
		if (is.option) return tag === "None" ? null : is.option[1] ? parts : parts[0];
		const at = is.enum.findIndex((it) => it.name === tag);
		return parts.length ? [at, ...parts] : at;
	}

	// Checks all uses before a call, which runs no code of a caller's. What it moves is gone after the call, and only if that went well.
	function inputs() {
		const uses = new Map();
		let keep = null;
		return {
			take(of, value, access = "move") {
				if (check(types[of].is, value)) return value;
				const item = get(value);
				if (item.of !== of) throw new TypeError("wrong handle type");
				// Copy records are passed by value. Treat a move-shaped binding as a
				// shared use so `f(x, x)` does not consume the caller's copy.
				if (types[of].is_copy && access === "move") access = "shared";
				const prior = uses.get(value);
				if (prior && (access !== "shared" || prior !== "shared")) throw new TypeError("overlapping object borrows");
				uses.set(value, access);
				(keep ??= []).push(item.raw, item.keep);
				return item.raw;
			},
			commit() {
				for (const [token, access] of uses) if (access === "move") Handle.end(token);
				return keep;
			},
		};
	}

	// ---- Bytes

	const memory = {
		buffer: new ArrayBuffer(0),
		grow(more) {
			const old = new Uint8Array(this.buffer);
			// Twice as much each time, so that all copies together are no more than the bytes.
			const next = new Uint8Array(Math.max(old.length + more, 2 * old.length, 65536));
			next.set(old);
			this.buffer = next.buffer;
		},
	};
	const { range, api } = regions(memory);

	// The caller's own bytes as a region, without a copy.
	const arrayBufferSize = Object.getOwnPropertyDescriptor(ArrayBuffer.prototype, "byteLength").get;
	function borrowBytes(bytes) {
		if (!isKind(Uint8Array, bytes)) throw new TypeError("expected Uint8Array");
		// The intrinsic also rejects a SharedArrayBuffer with a forged prototype.
		try { arrayBufferSize.call(bufferOf(bytes)); }
		catch { throw new TypeError("expected an ArrayBuffer-backed Uint8Array"); }
		return new View(bytes);
	}

	function bytesOf(token) {
		const own = View.get(token);
		if (own) return own;
		const { at, length } = range(token);
		return new Uint8Array(memory.buffer, at, length);
	}

	// ---- The operations

	function call(path, ...args) {
		const fn = exports.get(path);
		if (fn?.is_async) return start(fn, args);
		if (!fn || args.length !== fn.parameters.length) throw new TypeError("unknown export or wrong arity");
		const input = inputs();
		const given = fn.parameters.map(({ of, access }, i) => access === "region" ? bytesOf(args[i]) : input.take(of, args[i], access));
		const raw = native[fn.native](...given);
		return wrap(fn.result, raw, input.commit());
	}

	// The work of an async function runs on another thread, and a signal cancels it. The promise is rejected as soon as the signal aborts:
	// whatever the native code gives later has no owner, and is dropped here if it lost the race too late to be dropped there.
	function start(fn, args) {
		return new Promise((resolve, reject) => {
			const { length } = fn.parameters;
			if (args.length !== length && args.length !== length + 1) throw new TypeError("unknown export or wrong arity");
			const signal = args[length];
			if (signal !== undefined && !(signal instanceof AbortSignal)) throw new TypeError("expected an AbortSignal");
			// Before anything moves.
			signal?.throwIfAborted();
			const input = inputs();
			const given = fn.parameters.map(({ of, access }, i) => input.take(of, args[i], access));
			let isAborted = false;
			let task;
			function abort() {
				isAborted = true;
				reject(signal.reason);
				if (task) native["::cancel"](task);
			}
			signal?.addEventListener("abort", abort, { once: true });
			function completed(answer, ...error) {
				signal?.removeEventListener("abort", abort);
				if (error.length) return reject(error[0]);
				if (!answer) return;
				const it = wrap(fn.result, answer[0], null);
				if (!isAborted) resolve(it);
				else if (Handle.get(it)) it[Symbol.dispose]();
			}
			try {
				task = native[fn.native](...given, completed);
			} catch (error) {
				signal?.removeEventListener("abort", abort);
				// Only a failed queue has already dropped the moved arguments.
				if (error?.code === "SNEK_QUEUE_FAILED") input.commit();
				throw error;
			}
			input.commit();
			if (isAborted) native["::cancel"](task);
		});
	}

	function make(of, tag, ...fields) {
		const { handle } = types[of] ?? {};
		const variant = shapes[of]?.find((it) => it.name === tag);
		if (!variant && !shapes[of]) throw new TypeError("opaque type");
		if (handle && !handle.make) throw new TypeError("only a function makes a value that borrows");
		if (!variant || variant.members.length !== fields.length) throw new TypeError("wrong variant or arity");
		const input = inputs();
		const whole = close(of, tag, variant.members.map((member, i) => input.take(member.of, fields[i])));
		const raw = handle ? native[handle.make](whole) : whole;
		return wrap(of, raw, input.commit());
	}

	// Destructuring consumes the parent, so there is never a second owner of a field.
	function split(token) {
		const { of, raw, keep } = get(token);
		if (!shapes[of]) throw new TypeError("no fields");
		const { handle } = types[of];
		const { name, members, parts } = open(of, handle ? native[handle.split](raw) : raw);
		Handle.end(token);
		return { tag: name, fields: members.map((member, i) => wrap(member.of, parts[i], keep)) };
	}

	function duplicate(token) {
		const { of, raw, keep } = get(token);
		if (!types[of].is_copy) throw new TypeError("type is not Copy, or lends its parts");
		return wrap(of, raw, keep);
	}

	function copyIn(of, source) {
		const list = lists[of];
		if (!list || isLent(of)) throw new TypeError("use a region for a direct loan");
		if (list.number) {
			const from = numbersOf(list.number, source);
			if (list.isText) decode(from);
			return wrap(of, native[types[of].handle.make](list.isBytes ? from : Array.from(from)), null);
		}
		const input = inputs();
		const items = Array.from(source, (it) => input.take(list.of, it));
		const raw = native[types[of].handle.make](items);
		return wrap(of, raw, input.commit());
	}

	function copyOut(token) {
		const { of, raw, keep } = get(token);
		const list = lists[of];
		if (!list) throw new TypeError("no list");
		const items = native[types[of].handle.split](raw);
		Handle.end(token);
		if (list.isBytes) return items;
		return list.number ? arrayOf(list.number).from(items) : Array.from(items, (it) => wrap(list.of, it, keep));
	}

	function copyBytes(token) {
		if (!lists[get(token).of]?.isBytes) throw new TypeError("no list of bytes");
		return copyOut(token);
	}

	function copyInto(token, source) {
		const { of, raw } = get(token);
		const write = types[of].handle?.write;
		if (!write) throw new TypeError("not a mutable byte slice");
		native[write](raw, numbersOf(byte, source));
	}

	const tree = bind(bindings, {
		of: (token) => get(token).of,
		call: (index, ...args) => call(functions[index].export, ...args),
		variants: (of) => shapes[of],
		make,
		split,
		copyIn,
		copyOut,
		copyBytes,
	});
	return { ...api, borrowBytes, call, make, split, duplicate, copyIn, copyOut, copyBytes, copyInto, ...tree };
}

// Byte ranges of a memory with `base` bytes that are not the host's, a `buffer`, and `grow(bytes)` for at least that many more.
function regions(memory, base = 0) {
	const ranges = new WeakMap();
	const temporary = new Set();
	let reserved = base;
	let scratch = base;
	let explicitEnd = base;
	// Growing or reusing the memory during `fill` would lose what its callback writes.
	let filling = false;
	const idle = () => { if (filling) throw new TypeError("re-entrant call during a region fill"); };

	function region(offset, length, isTemporary = false) {
		idle();
		if (!Number.isInteger(offset) || offset < 0 || !Number.isInteger(length) || length < 0 || length > 0x7fff_ffff)
			throw new RangeError("invalid byte range");
		const at = base + offset;
		if (at < scratch && !isTemporary) throw new RangeError("region overlaps allocator-managed memory");
		const end = at + length;
		if (at >= 2 ** 32 || end > 2 ** 32) throw new RangeError("byte range past 4 GiB");
		const more = end - memory.buffer.byteLength;
		if (more > 0) memory.grow(more);
		const token = {
			at,
			length,
			write(source, offset = 0) {
				idle();
				const range = ranges.get(token);
				if (!range) throw new TypeError("expired region");
				if (!Number.isSafeInteger(offset) || offset < 0 || offset > length) throw new RangeError("invalid byte offset");
				if (!(source instanceof Uint8Array)) source = Uint8Array.from(source, (it) => check({ integer: [8, false] }, it) && it);
				if (ranges.get(token) !== range) throw new TypeError("expired region");
				if (source.byteLength > length - offset) throw new RangeError("too many bytes");
				new Uint8Array(memory.buffer, at + offset, source.byteLength).set(source);
			},
			readBytes() {
				const range = ranges.get(token);
				if (!range) throw new TypeError("expired region");
				return new Uint8Array(memory.buffer, at, length).slice();
			},
			fill(run) {
				idle();
				const range = ranges.get(token);
				if (!range) throw new TypeError("expired region");
				if (typeof run !== "function") throw new TypeError("expected fill callback");
				filling = true;
				try {
					const result = run(new Uint8Array(memory.buffer, at, length));
					if (typeof result?.then === "function") throw new TypeError("a region fill can't wait");
					return result;
				} finally {
					filling = false;
				}
			},
		};
		Object.freeze(token);
		ranges.set(token, { at, end, length });
		if (isTemporary) temporary.add(token);
		else explicitEnd = Math.max(explicitEnd, end);
		return token;
	}

	function reserve(length) {
		idle();
		if (!Number.isSafeInteger(length) || length < 0) throw new RangeError("invalid reserved length");
		if (temporary.size) throw new TypeError("cannot reserve while a temporary copy is live");
		const at = Math.max(reserved, scratch, Math.ceil(explicitEnd / 16) * 16);
		const end = at + length;
		if (end > 0xffff_fff0) throw new RangeError("reserved region past 4 GiB");
		const token = region(at - base, length);
		scratch = reserved = Math.ceil(end / 16) * 16;
		return token;
	}

	function copy(bytes) {
		idle();
		if (!(bytes instanceof Uint8Array)) throw new TypeError("expected Uint8Array");
		// Growing the memory may detach what the bytes are of.
		const source = bytes.slice();
		const at = Math.max(scratch, Math.ceil(explicitEnd / 16) * 16);
		const end = at + source.byteLength;
		if (end > 0xffff_fff0) throw new RangeError("reserved region past 4 GiB");
		const target = region(at - base, source.byteLength, true);
		scratch = Math.ceil(end / 16) * 16;
		target.write(source);
		return target;
	}

	function end() {
		idle();
		for (const token of temporary) ranges.delete(token);
		temporary.clear();
		scratch = reserved;
	}

	return {
		range(token) {
			idle();
			const range = ranges.get(token);
			if (!range) throw new TypeError("expected a region from this instance");
			return range;
		},
		highWater() { return Math.max(reserved, scratch, explicitEnd); },
		api: { region: (offset, length) => region(offset, length), reserve, copy, end },
	};
}
