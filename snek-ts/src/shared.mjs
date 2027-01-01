// What the bindings over WebAssembly and over native code have in common. Generated packages have a copy of it.

const utf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

// Checks a value of a type without a handle, and says whether it is of one. No check converts anything.
export function check(t, value) {
	if (typeof t === "object") {
		if (!t.integer) return false;
		const [bits, signed] = t.integer;
		if (bits <= 32) {
			const top = 2 ** (signed ? bits - 1 : bits);
			if (!Number.isInteger(value) || value < (signed ? -top : 0) || value >= top) throw new RangeError("integer out of range");
		} else if (typeof value !== "bigint" || value !== (signed ? BigInt.asIntN : BigInt.asUintN)(bits, value)) {
			throw new RangeError("bigint out of range");
		}
		return true;
	}
	switch (t) {
		case "unit": if (value === null) return true; break;
		case "boolean": if (typeof value === "boolean") return true; break;
		case "single":
			if (typeof value === "number" && !Number.isNaN(value) && Math.fround(value) === value) return true;
			if (typeof value === "number" && !Number.isNaN(value)) throw new RangeError("f32 is not exact");
			break;
		case "maybe_single":
			if (typeof value === "number" && (Number.isNaN(value) || Math.fround(value) === value)) return true;
			if (typeof value === "number") throw new RangeError("f32 is not exact");
			break;
		case "double": if (typeof value === "number" && !Number.isNaN(value)) return true; break;
		case "maybe_double": if (typeof value === "number") return true; break;
		default: return false;
	}
	throw new TypeError("invalid scalar");
}

export const isFloat = (t) => t === "single" || t === "double" || t === "maybe_single" || t === "maybe_double";

// The typed array whose elements are of this type, if there is one. A word has none, which only its binding can tell from 64 bits.
export function arrayOf(t) {
	if (isFloat(t)) return t.endsWith("single") ? Float32Array : Float64Array;
	const [bits, isSigned] = t.integer ?? [];
	switch (bits) {
		case 8: return isSigned ? Int8Array : Uint8Array;
		case 16: return isSigned ? Int16Array : Uint16Array;
		case 32: return isSigned ? Int32Array : Uint32Array;
		case 64: return isSigned ? BigInt64Array : BigUint64Array;
		default: return undefined;
	}
}

// What a typed array is, which neither a subclass, a prototype nor a property of its own can change. The kind is `undefined` for others.
const [kindOf, bufferOf, offsetOf, lengthOf] = [Symbol.toStringTag, "buffer", "byteOffset", "length"].map((name) => {
	const { get } = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(Uint8Array.prototype), name);
	return (it) => get.call(it);
});

export { bufferOf, offsetOf, lengthOf };
export const isKind = (Kind, it) => Kind !== undefined && kindOf(it) === Kind.name;

// Numbers of this type as the typed array for it, from one of that kind or from whatever has or gives them, each of which is checked.
// It has the caller's own memory only if no other thread changes that and it isn't `memory`, whose growth would detach it.
export function numbersOf(t, source, memory) {
	const Kind = arrayOf(t);
	if (!isKind(Kind, source)) {
		const length = source.length;
		if (length !== undefined && (!Number.isSafeInteger(length) || length < 0 || length > 0x7fff_ffff))
			throw new RangeError("array too long");
		if (source[Symbol.iterator] != null) {
			const all = [];
			for (const item of source) {
				if (all.length === 0x7fff_ffff) throw new RangeError("array too long");
				all.push(item);
			}
			return Kind.from(all, (it) => check(t, it) && it);
		}
		// Read the length only once, including for array-like objects with getters.
		const all = new Kind(length);
		for (let i = 0; i < length; i++) {
			const item = source[i];
			check(t, item);
			all[i] = item;
		}
		return all;
	}
	if (lengthOf(source) > 0x7fff_ffff) throw new RangeError("array too long");
	let own = new Kind(bufferOf(source), offsetOf(source), lengthOf(source));
	if (!(own.buffer instanceof ArrayBuffer) || own.buffer === memory) own = own.slice();
	// Any bits are a number of the other types.
	if (t === "single" || t === "double") for (let i = 0; i < own.length; i++) if (Number.isNaN(own[i])) check(t, own[i]);
	return own;
}

export function decode(bytes) {
	return utf8.decode(bytes);
}

// Byte ranges of a memory with `base` bytes that are not the host's, a `buffer`, and `grow(bytes)` for at least that many more.
export function regions(memory, base = 0) {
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

// The same tree that printed the declarations selects every operation. `own` has those by number: `of(token)`, `call(function, ...args)`,
// `make(type, tag, ...fields)`, `split(token)`, `copyIn(type, items)`, `copyOut(token)`,
// `copyBytes(token)`, and `variants(type)` with the members of each.
export function bind(bindings, own) {
	function make(of, tag, fields) {
		const variant = own.variants(of).find((it) => it.name === tag);
		if (!variant || !fields || typeof fields !== "object") throw new TypeError("wrong aggregate fields");
		return own.make(of, tag, ...variant.members.map(({ name }, index) => fields[name ?? `_${index}`]));
	}

	function split(of, token) {
		const { tag, fields } = own.split(token);
		const values = Object.create(null);
		const variant = own.variants(of).find((it) => it.name === tag);
		variant.members.forEach(({ name }, index) => { values[name ?? `_${index}`] = fields[index]; });
		return { tag, fields: values };
	}

	function visit(entry) {
		if (!Array.isArray(entry)) return Object.freeze(Object.fromEntries(Object.entries(entry).map(([key, value]) => [key, visit(value)])));
		const [op, index] = entry;
		function checked(value) {
			if (own.of(value) !== index) throw new TypeError("wrong handle type");
			return value;
		}
		switch (op) {
			case "call": return (...args) => own.call(index, ...args);
			case "struct": return (fields) => make(index, "", fields);
			case "enum": return (tag, fields) => make(index, tag, fields);
			case "split": return (value) => split(index, checked(value));
			case "copyIn": return (values) => own.copyIn(index, values);
			case "copyOut": return (value) => own.copyOut(checked(value));
			case "copyBytes": return (value) => own.copyBytes(checked(value));
			case "encode": return (text) => {
				if (typeof text !== "string") throw new TypeError("expected a string");
				return own.copyIn(index, new TextEncoder().encode(text));
			};
			case "decode": return (value) => decode(own.copyOut(checked(value)));
			default: throw new TypeError("unknown binding " + op);
		}
	}
	return visit(bindings);
}
