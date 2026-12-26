// Low-level binding. Load the Wasm and JSON from the same trusted build as this file.
// No raw exports, Wasm values or mutable descriptions escape the instance.
export async function instantiate(wasm, json) {
	if (typeof json !== "string") throw new TypeError("expected index.json as text");
	const { functions, types, memories, names, opaque, copy: copyTypes, borrowed, writable } = JSON.parse(json);
	const { instance } = await WebAssembly.instantiate(wasm);
	const own = instance.exports;
	const exports = new Map();
	for (const fn of functions) {
		fn.scalars = fn.parameters.every(({ of }) => types[of].integer || ["unit", "boolean", "single", "double"].includes(types[of]));
		fn.overlap = fn.parameters.length > 1 && fn.parameters.some((p) => p.lent !== null && p.is_changed);
		exports.set(fn.export, fn);
	}
	const handles = new WeakMap();
	const handlePrototype = Object.freeze({
		[Symbol.dispose]() {
			const item = handles.get(this);
			if (item) {
				if (item.loan) item.loan.ended = true;
				handles.delete(this);
			}
		},
	});
	const regions = new WeakMap();
	const utf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
	const base = own.heap.value >>> 0;
	let reserved = base;
	let scratch = base;
	let explicitEnd = base;
	const temporary = new Set();
	let trapped = false;

	// Offsets are relative to the host heap. Reacquire .bytes after growing the memory.
	function region(offset, length, isTemporary = false, internal = false) {
		if (!Number.isInteger(offset) || offset < 0 || !Number.isInteger(length) || length < 0 || length > 0x7fff_ffff)
			throw new RangeError("invalid byte range");
		const at = base + offset;
		if (at < scratch && !isTemporary && !internal) throw new RangeError("region overlaps allocator-managed memory");
		const end = at + length;
		if (at >= 2 ** 32 || end > 2 ** 32) throw new RangeError("byte range past 4 GiB");
		const more = end - own.memory.buffer.byteLength;
		if (more > 0) own.memory.grow(Math.ceil(more / 65536));
		const token = Object.freeze({
			at,
			length,
			get bytes() { return new Uint8Array(own.memory.buffer, at, length); },
		});
		regions.set(token, { at, end, length });
		if (!isTemporary && !internal) explicitEnd = Math.max(explicitEnd, end);
		if (isTemporary) temporary.add(token);
		return token;
	}

	function reserve(length) {
		if (!Number.isSafeInteger(length) || length < 0) throw new RangeError("invalid reserved length");
		if (temporary.size) throw new TypeError("cannot reserve while a temporary copy is live");
		const at = Math.max(reserved, scratch, explicitEnd);
		const end = at + length;
		if (end > 0xffff_fff0) throw new RangeError("reserved region past 4 GiB");
		const missing = end - own.memory.buffer.byteLength;
		if (missing > 0) own.memory.grow(Math.ceil(missing / 65536));
		reserved = Math.ceil(end / 16) * 16;
		scratch = Math.max(scratch, reserved);
		return region(at - base, length, false, true);
	}

	function copy(bytes) {
		if (!(bytes instanceof Uint8Array)) throw new TypeError("expected Uint8Array");
		const source = bytes.slice();
		const at = Math.max(scratch, explicitEnd);
		const end = at + source.byteLength;
		if (end > 0xffff_fff0) throw new RangeError("reserved region past 4 GiB");
		const missing = end - own.memory.buffer.byteLength;
		if (missing > 0) own.memory.grow(Math.ceil(missing / 65536));
		scratch = Math.ceil(end / 16) * 16;
		const target = region(at - base, source.byteLength, true);
		target.bytes.set(source);
		return target;
	}

	function end() { for (const token of temporary) regions.delete(token); temporary.clear(); scratch = reserved; }

	function invoke(name, ...args) {
		if (trapped) throw new Error("instance trapped");
		try {
			const result = own[name](...args);
			return result === undefined ? [] : Array.isArray(result) ? result : [result];
		} catch (error) {
			// A trap could leave a mutable argument halfway through a change.
			trapped = true;
			throw error;
		}
	}

	function wrap(of, values, loans, readOnly = false) {
		const t = types[of];
		if (t === "unit") return null;
		if (t === "boolean") return values[0] !== 0;
		if (t === "single" || t === "double") return values[0];
		if (t.integer) {
			const [bits, signed] = t.integer;
			if (bits <= 32) return signed ? values[0] : values[0] >>> 0;
			const n = bits === 64 ? values[0] : BigInt.asUintN(64, values[0]) | (values[1] << 64n);
			return signed ? BigInt.asIntN(bits, n) : BigInt.asUintN(bits, n);
		}
		const token = Object.create(handlePrototype);
		Object.freeze(token);
		handles.set(token, { of, values, loans: borrowed.includes(of) ? loans : [], readOnly });
		return token;
	}

	function get(token) {
		const item = handles.get(token);
		if (!item) throw new TypeError("foreign or moved handle");
		if (item.loans.some((loan) => loan.ended)) throw new TypeError("expired borrow");
		return item;
	}

	function duplicate(token) {
		const item = get(token);
		if (!copyTypes.includes(item.of)) throw new TypeError("type is not Copy");
		return wrap(item.of, item.values, item.loans, item.readOnly);
	}

	function scalar(t, value) {
		if (t === "unit" && value === null) return [];
		if (t === "boolean" && typeof value === "boolean") return [Number(value)];
		if ((t === "single" || t === "double") && typeof value === "number" && !Number.isNaN(value)) return [value];
		if (t.integer) {
			const [bits, signed] = t.integer;
			if (bits <= 32) {
				const top = 2 ** (signed ? bits - 1 : bits);
				if (!Number.isInteger(value) || value < (signed ? -top : 0) || value >= top) throw new RangeError("integer out of range");
				return [value];
			}
			const wrap = signed ? BigInt.asIntN : BigInt.asUintN;
			if (typeof value !== "bigint" || value !== wrap(bits, value)) throw new RangeError("bigint out of range");
			return bits === 64 ? [value] : [BigInt.asIntN(64, value), value >> 64n];
		}
		if (typeof t === "string" && t !== "hidden") throw new TypeError("invalid scalar");
	}

	// Validate all uses before committing a move. No argument coercions or callbacks
	// between validation and the call, including for numbers and byte ranges.
	function inputs(overlap = false) {
		const uses = new Map();
		const loans = new Set();
		const ranges = overlap ? [] : null;
		const pointers = new Map();
		function take(of, value, access = "move") {
			const t = types[of];
			const plain = scalar(t, value);
			if (plain) return plain;
			const item = get(value);
			if (item.readOnly || item.of !== of) throw new TypeError("wrong handle type");
			const prior = uses.get(value);
			if (prior && (access !== "shared" || prior !== "shared")) throw new TypeError("overlapping object borrows");
			uses.set(value, access);
			for (const loan of item.loans) loans.add(loan);
			return item.values;
		}

		function argument({ of, lent, is_changed }, value) {
			const t = types[of];
			if (lent !== null) {
				const range = regions.get(value);
				if (!range) throw new TypeError("expected a region from this instance");
				const { at, end, length } = range;
				if (ranges && length) {
					for (const prior of ranges) {
						if ((is_changed || prior.changed) && at < prior.end && prior.at < end) throw new TypeError("overlapping slice borrows");
					}
					ranges.push({ at, end, changed: is_changed });
				}
				if (t.text) utf8.decode(value.bytes);
				return [at, length];
			}
			if (t.reference === undefined) return take(of, value);
			const memory = memories[t.reference];
			const values = take(memory.of, value, is_changed ? "unique" : "shared");
			if (pointers.has(value)) return pointers.get(value);
			const pointer = invoke(memory.new, 1);
			pointers.set(value, pointer);
			invoke(memory.store, ...pointer, 0, ...values);
			return pointer;
		}

		function commit() {
			for (const [token, access] of uses) {
				const item = get(token);
				if ((access !== "shared" || item.loan?.unique) && loans.has(item.loan)) throw new TypeError("object is also borrowed");
			}
			for (const [token, access] of uses) {
				const item = handles.get(token);
				if (item.loan && (access !== "shared" || item.loan.unique)) item.loan.ended = true;
				if (access === "move") handles.delete(token);
				else {
					if (!item.loan || item.loan.ended) item.loan = { ended: false, unique: access === "unique" };
					loans.add(item.loan);
				}
			}
			return [...loans];
		}
		return { argument, take, commit };
	}

	function call(path, ...args) {
		const fn = exports.get(path);
		if (!fn || args.length !== fn.parameters.length) throw new TypeError("unknown export or wrong arity");
		if (fn.scalars) {
			const given = fn.parameters.flatMap((p, i) => scalar(types[p.of], args[i]));
			return wrap(fn.result, invoke(fn.export, ...given), []);
		}
		const input = inputs(fn.overlap);
		const given = fn.parameters.map((p, i) => input.argument(p, args[i]));
		const loans = input.commit();
		const result = invoke(fn.export, ...given.flat());
		fn.parameters.forEach((p, i) => {
			const ref = types[p.of].reference;
			if (p.is_changed && ref !== undefined) handles.get(args[i]).values = invoke(memories[ref].load, ...given[i], 0);
		});
		return wrap(fn.result, result, loans);
	}

	function make(of, tag, ...fields) {
		if (!Number.isInteger(of) || opaque.includes(of)) throw new TypeError("opaque type");
		const t = types[of];
		const variant = t?.enum?.find((v) => v.name === tag) ?? (tag === "" && t?.struct);
		if (!variant || variant.members.length !== fields.length) throw new TypeError("wrong variant or arity");
		const input = inputs();
		const values = variant.members.flatMap((member, i) => input.take(member.of, fields[i]));
		return wrap(of, invoke(variant.make, ...values), input.commit());
	}

	// Destructuring consumes the parent, so there is never a second owner of a field.
	function split(token) {
		const item = get(token);
		const t = types[item.of];
		const variant = t.struct ?? t.enum?.[item.values[0]];
		if (!variant) throw new TypeError("no fields");
		handles.delete(token);
		if (item.loan) item.loan.ended = true;
		const readOnly = item.readOnly || opaque.includes(item.of);
		const fields = variant.members.map(({ of, get }) => wrap(of, invoke(get, ...item.values), item.loans, readOnly));
		return { tag: variant.name, fields };
	}

	function aggregateBase(index) {
		const full = String(names[index] ?? "Value").replace(/^&(?:mut )?/, "");
		const bare = full.split("<", 1)[0];
		return bare.split("::").at(-1)?.replace(/^impl-/, "").replace(/[^A-Za-z0-9_]/g, "_") || "Value";
	}
	function namedType(index) {
		const base = aggregateBase(index);
		const all = types.map((type, at) => type?.struct || type?.enum || type?.vec || type?.string || type?.slice || type?.text ? aggregateBase(at) : null);
		if (all.filter((name) => name === base).length > 1) {
			return String(names[index] ?? "Value").replace(/^&(?:mut )?/, "").replace(/[^A-Za-z0-9_]/g, "_");
		}
		return base;
	}
	function typedMake(of, tag, fields) {
		const t = types[of];
		const variant = t?.enum?.find((it) => it.name === tag) ?? (tag === "" && t?.struct);
		if (!variant || !fields || typeof fields !== "object") throw new TypeError("wrong aggregate fields");
		const values = variant.members.map(({ name }, index) => fields[name ?? `_${index}`]);
		return make(of, tag, ...values);
	}

	function typedSplit(token) {
		const of = get(token).of;
		const result = split(token);
		const values = {};
		const variant = types[of].struct ?? types[of].enum?.find((it) => it.name === result.tag);
		if (variant) variant.members.forEach(({ name }, index) => { values[name ?? `_${index}`] = result.fields[index]; });
		return { tag: result.tag, fields: values };
	}

	function copyIn(of, source) {
		if (!Number.isInteger(of)) throw new TypeError("expected a type number");
		const t = types[of];
		const list = t.vec ?? t.string ?? t.slice ?? t.text;
		const memory = memories[list.memory];
		if (memory.linear !== null) throw new TypeError("use a region for a direct loan");
		const items = Array.from(source);
		if (items.length > 0x7fff_ffff) throw new RangeError("array too long");
		const input = inputs();
		const pointer = invoke(memory.new, items.length);
		items.forEach((it, i) => invoke(memory.store, ...pointer, i, ...input.take(memory.of, it)));
		if (t.string || t.text) utf8.decode(Uint8Array.from(items));
		return wrap(of, invoke(list.make, ...pointer, BigInt(items.length)), input.commit());
	}

	function copyOut(token) {
		const item = get(token);
		const t = types[item.of];
		const list = t.vec ?? t.string ?? t.slice ?? t.text;
		const memory = memories[list.memory];
		const pointer = invoke(list.split, ...item.values);
		const length = Number(pointer.pop());
		handles.delete(token);
		if (item.loan) item.loan.ended = true;
		return Array.from({ length }, (_, i) => wrap(memory.of, invoke(memory.load, ...pointer, i), item.loans, item.readOnly || !!t.slice));
	}

	// A returned &mut [u8] (e.g. StreamSlab::tail) lives in GC memory. No view
	// of it can escape to the caller and outlive the loan.
	function copyInto(token, source) {
		const bytes = Array.from(source);
		const item = get(token);
		if (item.readOnly || !writable.includes(item.of)) throw new TypeError("not a mutable byte slice");
		const list = types[item.of].slice;
		const memory = memories[list.memory];
		const pointer = invoke(list.split, ...item.values);
		if (bytes.length > pointer.pop()) throw new RangeError("too many bytes");
		for (const byte of bytes) scalar(types[memory.of], byte);
		bytes.forEach((byte, i) => invoke(memory.store, ...pointer, i, byte));
	}

	const api = { region, reserve, copy, end, call, make, split, duplicate, copyIn, copyOut, copyInto };
	const namespaces = new Map();
	const method = (fn) => {
		const parts = fn.call.split("::").filter(Boolean);
		const name = parts.at(-1) ?? fn.export.split("::").at(-1);
		const owner = fn.export.split("::").some((part) => part.startsWith("impl-")) ? parts.at(-2)?.replace(/^impl-/, "") : undefined;
		return { owner, name };
	};
	for (const fn of functions) {
		const crate = fn.export.split("::")[0] ?? "crate";
		const root = namespaces.get(crate) ?? {};
		const { owner, name: methodName } = method(fn);
		const target = owner ? (root[owner] ??= {}) : root;
		target[methodName] = (...args) => call(fn.export, ...args);
		namespaces.set(crate, root);
	}
	for (let index = 0; index < types.length; index++) {
		const type = types[index];
		if (!type?.struct && !type?.enum && !type?.vec && !type?.string && !type?.slice && !type?.text) continue;
		const full = String(names[index] ?? "crate::Value");
		const crate = type.struct || type.enum
			? (full.split("<", 1)[0].includes("::") ? (full.split("::")[0] ?? "crate") : "types")
			: "types";
		const root = namespaces.get(crate) ?? {};
		const owner = namedType(index);
		const target = root[owner] ??= {};
		if (type.struct) target.make = (fields) => typedMake(index, "", fields);
		else if (type.enum) target.make = (tag, fields) => typedMake(index, tag, fields);
		else {
			target.make = (values) => copyIn(index, typeof values === "string" ? new TextEncoder().encode(values) : values);
			target.split = (value) => copyOut(value);
		}
		if (type.struct || type.enum) target.split = typedSplit;
		namespaces.set(crate, root);
	}
	for (const [name, value] of namespaces) {
		for (const child of Object.values(value)) if (child && typeof child === "object") Object.freeze(child);
		api[name] = Object.freeze(value);
	}
	return api;
}
