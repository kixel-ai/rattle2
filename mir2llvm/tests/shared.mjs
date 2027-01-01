// The same recordings through the binding that ships. Only the recorder knows which
// results have names, when to copy a Copy value, and how to spell a value in JSON.
import { Values, bytesOf, hexOf, isHidden, isOption, replay } from "./replay.mjs";

const bytesOfRegion = (region) => region.readBytes();

export class Web extends Values {
	constructor(api, description) {
		super(api, description);
		this.copy = new Set(description.copy);
		// Exercise the typed method for each recorded call, including methods
		// whose owner has a qualified name in a joined package.
		this.calls = new Map();
		this.functions = new Map(description.functions.map((fn) => [fn.export.split("::")[0] + "." + fn.call, fn]));
		const visit = (entries, parent) => {
			for (const [name, entry] of Object.entries(entries)) {
				if (!Array.isArray(entry)) visit(entry, parent[name]);
				else {
					assert(typeof parent[name] === "function", name);
					if (entry[0] === "call") this.calls.set(description.functions[entry[1]].export, parent[name]);
				}
			}
		};
		visit(description.bindings, api);
		assert(this.calls.size === description.functions.length, "missing export");
		this.build = new Map();
		let make = 0;
		this.types.forEach((t, of) => {
			for (const v of t.enum ?? (t.struct ? [t.struct] : [])) {
				v.make ??= make++;
				this.build.set(v.make, { of, tag: v.name });
			}
		});
		this.next = 16384;
	}

	// Generated differential cases use the same JSON convention as recordings.
	invoke(crate, call, args, wanted) {
		const fn = this.functions.get(crate + "." + call);
		this.next = 16384;
		const given = args.map((arg, i) => this.argument(fn.parameters[i], arg).given[0]);
		return this.show(fn.result, this.call(fn.export, ...given), wanted);
	}

	script(fn, bytes) {
		const region = this.own.region(this.next, bytes.length);
		region.write(bytes);
		return this.calls.get(fn.export)(region);
	}

	argument({ of, lent, optional }, json) {
		if (optional) {
			const given = json === null ? null : this.take(of, json)[0];
			return json === null ? { given: [given] } : { given: [given], after: (wanted) => this.show(of, given, wanted) };
		}
		if (lent === null) return super.argument({ of, lent }, json);
		const bytes = encodeLent(this.types, this.memories, of, json);
		const stride = this.memories[lent].linear;
		this.next = Math.ceil(this.next / stride) * stride;
		const region = this.own.region(this.next, bytes.length);
		this.next += bytes.length;
		region.write(bytes);
		return { given: [region], after: (wanted) => decodeLent(this.types, this.memories, of, bytesOfRegion(region), wanted) };
	}

	call(path, ...args) {
		this.next = 16384;
		return [this.calls.get(path)(...args)];
	}

	construct(make, fields) {
		const { of, tag } = this.build.get(make);
		return [this.own.make(of, tag, ...fields)];
	}

	take(of, json) {
		const t = this.types[of];
		if (t.reference !== undefined) {
			if (isHidden(json)) return [this.objects.get(json.object)];
			return this.take(this.memories[t.reference].of, json);
		}
		if (isHidden(json) && !isOption(t)) {
			const handle = this.objects.get(json.object);
			return [this.copy.has(of) ? this.own.duplicate(handle) : handle];
		}
		if (t.integer) return [t.integer[0] > 32 ? BigInt(json) : json];
		if (t === "boolean" || t === "unit") return [json];
		// Each string has a `slice`, and such a type is no list.
		if (typeof t === "string") return super.take(of, json);
		if (t.array) {
			const items = typeof json === "string" ? bytesOf(json) : json.map((it) => this.take(t.array.of, it)[0]);
			return [kindOf(this.types[t.array.of]).from(items)];
		}
		const list = t.vec ?? t.slice ?? t.text ?? t.string;
		if (list) {
			const item = this.memories[list.memory].of;
			const items = t.string || t.text ? new TextEncoder().encode(json) :
				typeof json === "string" ? bytesOf(json) : json.map((it) => this.take(item, it)[0]);
			return [this.own.copyIn(of, items)];
		}
		return super.take(of, json);
	}

	show(of, [value], wanted) {
		const t = this.types[of];
		if (isHidden(wanted) && !isOption(t)) {
			this.objects.set(wanted.object, value);
			return wanted;
		}
		// The handle that a call changed is of what the reference leads to.
		if (t.reference !== undefined) return this.show(this.memories[t.reference].of, [value], wanted);
		if (t.integer) return typeof value === "bigint" ? String(value) : value;
		if (t === "boolean" || t === "unit") return value;
		if (typeof t === "string") return super.show(of, [value], wanted);
		if (t.array) {
			const element = this.types[t.array.of];
			assert(value.constructor === kindOf(element) && value.length === t.array.len, "another typed array");
			if (element.integer?.[0] === 8 && !element.integer[1]) return hexOf(value);
			return Array.from(value, (it, i) => this.show(t.array.of, [it], wanted?.[i]));
		}
		const list = t.vec ?? t.slice ?? t.text ?? t.string;
		if (list) {
			const items = this.own.copyOut(value);
			if (t.text || t.string) return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(items);
			const item = this.memories[list.memory].of;
			const { integer } = this.types[item];
			if (integer?.[0] === 8 && !integer[1]) return hexOf(items);
			// The `map` of a typed array would make numbers of what this shows.
			return Array.from(items, (it, i) => this.show(item, [it], wanted?.[i]));
		}
		const { tag, fields } = this.own.split(value);
		const index = t.enum?.findIndex((it) => it.name === tag);
		const variant = t.struct ?? t.enum[index];
		return super.show(of, [index, variant.members, fields], wanted);
	}

	member(member, [, members, fields], wanted) {
		return this.show(member.of, [fields[members.indexOf(member)]], wanted);
	}
}

/** The typed array for elements of this type. */
function kindOf(t) {
	const name = t.integer ? `${t.integer[0] === 64 ? "Big" : ""}${t.integer[1] ? "Int" : "Uint"}${t.integer[0]}Array` :
		t.endsWith("single") ? "Float32Array" : "Float64Array";
	assert(name in globalThis, name);
	return globalThis[name];
}

function encodeLent(types, memories, of, json) {
	const t = types[of];
	if (t.text) return new TextEncoder().encode(json);
	if (typeof json === "string") return bytesOf(json);
	if (!Array.isArray(json)) throw new TypeError("expected a lent slice recording");
	const list = t.slice;
	const memory = memories[list.memory];
	const element = types[memory.of];
	const stride = memory.linear;
	const bytes = new Uint8Array(json.length * stride);
	const view = new DataView(bytes.buffer);
	json.forEach((value, index) => putElement(view, index * stride, element, value, stride));
	return bytes;
}

function putElement(view, at, type, value, stride = type.integer?.[0] / 8) {
	if (type.integer) {
		const [bits, signed] = type.integer;
		if (bits === 8) return signed ? view.setInt8(at, Number(value)) : view.setUint8(at, Number(value));
		if (bits === 16) return signed ? view.setInt16(at, Number(value), true) : view.setUint16(at, Number(value), true);
		if (bits === 32) return signed ? view.setInt32(at, Number(value), true) : view.setUint32(at, Number(value), true);
		if (bits === 64 && stride === 4) return signed ? view.setInt32(at, Number(value), true) : view.setUint32(at, Number(value), true);
		if (bits === 128) {
			view.setBigUint64(at, BigInt.asUintN(64, BigInt(value)), true);
			return view.setBigUint64(at + 8, BigInt.asUintN(64, BigInt(value) >> 64n), true);
		}
		return signed ? view.setBigInt64(at, BigInt(value), true) : view.setBigUint64(at, BigInt(value), true);
	}
	if (type === "single") return view.setFloat32(at, Number(value), true);
	if (type === "double") return view.setFloat64(at, Number(value), true);
	throw new TypeError("unsupported lent recording element");
}

function decodeLent(types, memories, of, bytes, wanted) {
	const t = types[of];
	if (t.text) return hexOf(bytes);
	const memory = memories[t.slice.memory];
	const element = types[memory.of];
	if (element.integer?.[0] === 8 && !element.integer[1]) return hexOf(bytes);
	const stride = memory.linear;
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	return Array.from({ length: bytes.byteLength / stride }, (_, index) => getElement(view, index * stride, element, stride));
}

function getElement(view, at, type, stride = type.integer?.[0] / 8) {
	if (type.integer) {
		const [bits, signed] = type.integer;
		if (bits === 8) return signed ? view.getInt8(at) : view.getUint8(at);
		if (bits === 16) return signed ? view.getInt16(at, true) : view.getUint16(at, true);
		if (bits === 32) return signed ? view.getInt32(at, true) : view.getUint32(at, true);
		if (bits === 64 && stride === 4) return String(signed ? view.getInt32(at, true) : view.getUint32(at, true));
		if (bits === 128) {
			const high = signed ? view.getBigInt64(at + 8, true) : view.getBigUint64(at + 8, true);
			return String((high << 64n) + view.getBigUint64(at, true));
		}
		return String(signed ? view.getBigInt64(at, true) : view.getBigUint64(at, true));
	}
	if (type === "single") return view.getFloat32(at, true);
	if (type === "double") return view.getFloat64(at, true);
	throw new TypeError("unsupported lent recording element");
}

export async function main([input], host) {
	const { run, folder, crates, borrows, contract, lent, widths, nan } = JSON.parse(input);
	if (contract) return contractChecks(contract, host);
	if (lent) return lentChecks(lent, JSON.parse(input).crate, host);
	if (widths) return lentWidthChecks(widths, host);
	const { instantiate, RegionPool } = await host.load(folder + "/index.mjs");
	const wasm = await host.bytes(folder + "/index.wasm");
	const description = await describe(wasm);
	const api = await instantiate(wasm);
	if (nan) return nanChecks(api, description);
	if (borrows) return aliases(api);
	if (crates.length > 1) {
		const { exercise } = await host.load(folder + "/consumer.mjs");
		exercise(api, description.names);
		shared(api, description);
		// Growing this instance would overlap the replay harness's explicit offsets.
		const other = await instantiate(wasm);
		poolChecks(other, RegionPool);
		const { instance } = await WebAssembly.instantiate(wasm);
		byteBounds(instance.exports, description);
		const bytesApi = await instantiate(wasm);
		byteCopies(bytesApi, description);
	}
	const results = {};
	for (const { name, path, cases, exports } of crates) {
		if (name === "moq_json") documentIterators(api);
		const functions = description.functions.filter((fn) => exports.includes(fn.export));
		const read = (file) => host.text(path + "/mir/" + file);
		results[name] = await replay(new Web(api, description), functions, read, cases);
		results[name].uncalled = results[name].uncalled.length;
	}
	return results;
}

async function contractChecks(folder, host) {
	const { instantiate } = await host.load(folder + "/index.mjs");
	const wasm = await host.bytes(folder + "/index.wasm");
	const index = JSON.stringify(await describe(wasm));
	// What the others change is only the section.
	await instantiate(withIndex(wasm, index));
	const schema = (version) => JSON.stringify({ ...JSON.parse(index), schema: version });
	for (const [why, kind, message, ...sections] of [
		["no section", Error, "expected one snek.index section, not 0"],
		["the same section twice", Error, "expected one snek.index section, not 2", index, index],
		["an older schema", Error, "schema", schema(1)],
		["a newer schema", Error, "schema", schema(3)],
		["no schema", Error, "schema", schema(undefined)],
		["half of the JSON", SyntaxError, "", index.slice(0, index.length / 2)],
		["what is no UTF-8", TypeError, "", Uint8Array.of(...new TextEncoder().encode(index), 0xff)],
	]) {
		let error;
		try {
			await instantiate(withIndex(wasm, ...sections));
		} catch (it) {
			error = it;
		}
		if (!error) throw new Error(`accepted ${why}`);
		if (!(error instanceof kind) || !error.message.includes(message)) throw error;
	}
	return true;
}

async function lentChecks(folder, crate, host) {
	const { instantiate } = await host.load(folder + "/index.mjs");
	const wasm = await host.bytes(folder + "/index.wasm");
	const description = await describe(wasm);
	const api = await instantiate(wasm);
	const selected = new Set(["scalar_read_varints"]);
	const recorded = (await host.text(crate + "/mir/calls.txt"))
		.split("\n")
		.filter((line) => line && selected.has(JSON.parse(line).call))
		.join("\n") + "\n";
	const replayed = await replay(new Web(api, description), description.functions, (name) =>
		name === "calls.txt" ? recorded : host.text(crate + "/mir/" + name), []);
	assert(replayed.wrong === 0 && replayed.calls === 1, "numeric lent slices differ from Rattle");
	const fn = description.functions.find((it) => it.call === "scalar_read_varints");
	const bytes = api.region(16384, 3);
	bytes.write(Uint8Array.of(1, 2, 3));
	const values = api.region(16400, 16);
	values.fill((bytes) => bytes.fill(0xaa));
	const canary = api.region(16416, 8);
	canary.fill((bytes) => bytes.fill(0xcc));
	const result = api.call(fn.export, bytes, values);
	assert(bytesOfRegion(values).slice(0, 8).every((byte, at) => byte === (at === 0 ? 1 : 0)), "first element");
	assert(bytesOfRegion(values).slice(8, 16).every((byte, at) => byte === (at === 0 ? 2 : 0)), "second element");
	assert(bytesOfRegion(canary).every((byte) => byte === 0xcc), "lent slice overran its element count");
	const unaligned = api.region(16386, 16);
	refusesRange(() => api.call(fn.export, bytes, unaligned), "region offset");
	const partial = api.region(16432, 6);
	refusesRange(() => api.call(fn.export, bytes, partial), "region byte length");
	const overlap = api.region(16384, 16);
	refuses(() => api.call(fn.export, overlap, overlap), "overlapping slice");
	api.region(32768, 3);
	assert(api.reserve(16).at % 16 === 0, "managed allocation alignment");
	api.split(result);
	return true;
}

function wasmVector(items) {
	return [items.length, ...items.flat()];
}

function wasmSection(id, payload) {
	return [id, payload.length, ...payload];
}

/** What a package says of its module, which only the module has. */
export async function describe(wasm) {
	const sections = WebAssembly.Module.customSections(await WebAssembly.compile(wasm), "snek.index");
	assert(sections.length === 1, "one snek.index section");
	return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(sections[0]));
}

/** The module with these `snek.index` sections, each text or bytes, instead of its own. */
export function withIndex(module, ...indices) {
	const bytes = new Uint8Array(module);
	const encode = (value) => {
		const out = [];
		do { const byte = value & 0x7f; value >>>= 7; out.push(byte | (value ? 0x80 : 0)); } while (value);
		return out;
	};
	const decode = (at) => {
		for (let value = 0, shift = 0;; shift += 7) {
			const byte = bytes[at++];
			value += (byte & 0x7f) * 2 ** shift;
			if (!(byte & 0x80)) return [value, at];
		}
	};
	const utf8 = new TextEncoder();
	const wanted = utf8.encode("snek.index");
	const kept = [bytes.slice(0, 8)];
	for (let at = 8; at < bytes.length;) {
		const [size, content] = decode(at + 1);
		const end = content + size;
		const [length, name] = bytes[at] === 0 ? decode(content) : [];
		if (length !== wanted.length || !wanted.every((it, i) => bytes[name + i] === it)) kept.push(bytes.slice(at, end));
		at = end;
	}
	for (const index of indices) {
		const text = typeof index === "string" ? utf8.encode(index) : index;
		const size = 1 + wanted.length + text.length;
		kept.push(Uint8Array.of(0, ...encode(size), wanted.length), wanted, text);
	}
	const result = new Uint8Array(kept.reduce((sum, it) => sum + it.length, 0));
	let offset = 0;
	for (const it of kept) { result.set(it, offset); offset += it.length; }
	return result;
}

function signedLeb(value) {
	const bytes = [];
	value |= 0;
	for (;;) {
		let byte = value & 0x7f;
		value >>= 7;
		const done = (value === 0 && (byte & 0x40) === 0) || (value === -1 && (byte & 0x40) !== 0);
		if (!done) byte |= 0x80;
		bytes.push(byte);
		if (done) return bytes;
	}
}

function i32Const(value) {
	return [0x41, ...signedLeb(value)];
}

function i32Load(offset = 0) {
	return [0x28, 2, offset];
}

function checkFirst(local, load, low, high = null) {
	const code = [0x20, local, ...load, ...i32Const(low), 0x46];
	if (high !== null) code.push(0x20, local, ...i32Load(4), ...i32Const(high), 0x46, 0x71);
	return code;
}

function syntheticLentWasm() {
	const type = (parameters) => [0x60, ...wasmVector(parameters), 1, 0x7f];
	const types = [type([0x7f, 0x7f]), type([0x7f, 0x7f, 0x7f, 0x7f])];
	const functions = [0, 0, 0, 0, 1];
	const body = (code) => [code.length + 2, 0, ...code, 0x0b];
	const checkedLength = (code) => [...code, 0x20, 1, 0x6c];
	const u16 = checkedLength(checkFirst(0, [0x2f, 1, 0], 0x1234));
	const u32 = checkedLength(checkFirst(0, i32Load(), 0x12345678));
	const u64 = checkedLength(checkFirst(0, i32Load(), 0x89abcdef, 0x01234567));
	const f64 = checkedLength(checkFirst(0, i32Load(), 0, 0x3ff80000));
	const pair = [
		...checkFirst(0, i32Load(), 0x12345678),
		0x04, 0x40,
		0x20, 2, ...i32Const(0xdeadbeef), 0x36, 2, 0,
		0x0b,
		0x20, 3,
	];
	const exports = [
		["memory", 2, 0],
		["heap", 3, 0],
		["contract", 3, 1],
		["u16", 0, 0],
		["u32", 0, 1],
		["u64", 0, 2],
		["f64", 0, 3],
		["pair", 0, 4],
	];
	const exportBytes = wasmVector(exports.map(([name, kind, index]) => [name.length, ...name.split("").map((it) => it.charCodeAt(0)), kind, index]));
	return new Uint8Array([
		0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
		...wasmSection(1, wasmVector(types)),
		...wasmSection(3, wasmVector(functions)),
		...wasmSection(5, [1, 0, 1]),
		...wasmSection(6, [2, 0x7f, 0, 0x41, 0x80, 0x08, 0x0b, 0x7e, 0, 0x42, 0, 0x0b]),
		...wasmSection(7, exportBytes),
		...wasmSection(10, wasmVector([body(u16), body(u32), body(u64), body(f64), body(pair)])),
	]);
}

function lentWidthChecks(folder, host) {
	const names = ["u16", "u32", "u64", "f64"];
	const strides = [2, 4, 8, 8];
	const memories = strides.map((linear) => ({ of: 1, pointer: 1, linear, new: null, load: null, store: null, load_bytes: null, store_bytes: null }));
	const functions = names.map((name, lent) => ({ call: name, export: name, parameters: [{ of: 0, lent, is_changed: false }], result: 1 }));
	functions.push({
		call: "pair",
		export: "pair",
		parameters: [{ of: 0, lent: 1, is_changed: false }, { of: 0, lent: 1, is_changed: true }],
		result: 1,
	});
	const description = JSON.stringify({ schema: 2, functions, types: [{ slice: { memory: 0 } }, { integer: [32, false] }, "unit"], memories, bindings: {}, opaque: [], copy: [], borrowed: [], writable: [] });
	const module = withIndex(syntheticLentWasm(), description);
	return instantiateAndCheckWidths(folder, module, host);
}

async function instantiateAndCheckWidths(folder, wasm, host) {
	const { instantiate } = await host.load(folder + "/index.mjs");
	const api = await instantiate(wasm);
	const values = {
		u16: [0x1234, 0x5678, 0x9abc],
		u32: [0x12345678, 0xabcdef01, 0x10203040],
		u64: ["0x0123456789abcdef", "0x1122334455667788", "0x99aabbccddeeff00"],
		f64: [1.5, 2.5, 3.5],
	};
	for (const [name, stride] of [["u16", 2], ["u32", 4], ["u64", 8], ["f64", 8]]) {
		const surrounding = api.region(128 + stride * 8, stride * 5);
		const target = api.region(128 + stride * 9, stride * 3);
		surrounding.fill((bytes) => bytes.fill(0xcc));
		target.fill((bytes) => {
			const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
			values[name].forEach((value, index) => putElement(view, index * stride, name === "f64" ? "double" : { integer: [stride * 8, false] }, value, stride));
		});
		const before = surrounding.readBytes();
		assert(api.call(name, target) === 3, `${name} element count and value`);
		assertEqual(surrounding.readBytes(), before, `${name} immutable canaries`);
	}
	const firstSurrounding = api.region(512, 20);
	const secondSurrounding = api.region(640, 20);
	const first = api.region(516, 12);
	const second = api.region(644, 12);
	firstSurrounding.fill((bytes) => bytes.fill(0xcc));
	secondSurrounding.fill((bytes) => bytes.fill(0xcc));
	first.fill((bytes) => [0x12345678, 2, 3].forEach((value, index) => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).setUint32(index * 4, value, true)));
	second.fill((bytes) => [4, 5, 6].forEach((value, index) => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).setUint32(index * 4, value, true)));
	const firstBefore = firstSurrounding.readBytes();
	const secondBefore = secondSurrounding.readBytes();
	assert(api.call("pair", first, second) === 3, "mutable u32 element count and input");
	assert(new DataView(second.readBytes().buffer).getUint32(0, true) === 0xdeadbeef, "mutable u32 write");
	assert(firstSurrounding.readBytes().slice(0, 4).every((value) => value === 0xcc), "mutable u32 input canary");
	assert(secondSurrounding.readBytes().slice(0, 4).every((value) => value === 0xcc), "mutable u32 output prefix canary");
	assert(secondSurrounding.readBytes().slice(16).every((value) => value === 0xcc), "mutable u32 output suffix canary");
	assert(firstSurrounding.readBytes().slice(4).every((value, index) => value === firstBefore[index + 4]), "mutable u32 input values");
	assert(secondSurrounding.readBytes().slice(8).every((value, index) => value === secondBefore[index + 8]), "mutable u32 output tail");
	const unaligned = api.region(130, 8);
	refusesRange(() => api.call("u32", unaligned), "region offset");
	const partial = api.region(192, 6);
	refusesRange(() => api.call("u32", partial), "region byte length");
	const overlap = api.region(256, 8);
	refuses(() => api.call("pair", overlap, overlap), "overlapping slice");
	return true;
}

function documentIterators({ moq_json: json, copy, copyOut, split, end }) {
	// {"a":[{},[]],"b":null} in document blocks.
	const block = Uint8Array.of(
		0, 0, 0, 0x80, 34, 0, 0, 0,
		1, 0, 0, 0x70, 16, 0, 0, 0, 97,
		0, 0, 0, 0x80, 0, 0, 0, 0,
		0, 0, 0, 0x70, 0, 0, 0, 0,
		1, 0, 0, 0, 0, 0, 0, 0, 98,
	);
	function fields(handle, expected) {
		const { tag, fields } = split(handle);
		assert(tag === expected, `expected ${expected}, got ${tag}`);
		return fields;
	}
	const next = (option) => split(fields(option, "Some")[0]).fields;
	for (let i = 0; i < 2; i++) {
		const [value] = fields(json.read(copy(block)), "Ok");
		end();
		const [members] = fields(value, "Object");
		const [a, array, more] = next(json.next_member(members));
		assert(hexOf(copyOut(a)) === "61", "first key");
		const [elements] = fields(array, "Array");
		const [object, rest] = next(json.next_element(elements));
		fields(json.next_member(fields(object, "Object")[0]), "None");
		const [empty, tail] = next(json.next_element(rest));
		fields(json.next_element(fields(empty, "Array")[0]), "None");
		fields(json.next_element(tail), "None");
		const [b, item, last] = next(json.next_member(more));
		assert(hexOf(copyOut(b)) === "62", "second key");
		fields(item, "Null");
		fields(json.next_member(last), "None");
	}
}

function assert(ok, message) {
	if (!ok) throw new Error(message);
}

function assertEqual(actual, expected, message) {
	assert(actual.length === expected.length && actual.every((value, index) => value === expected[index]), message);
}

// Call the generated exports directly. Observe GC storage independently via scalar loads.
function byteBounds(own, description) {
	const m = description.memories.find((it) => it.load_bytes && it.store_bytes);
	const [block] = own[m.new](4);
	const size = own.memory.buffer.byteLength;
	const at = size - 4;
	const linear = new Uint8Array(own.memory.buffer, at, 4);
	const gc = () => Array.from({ length: 4 }, (_, i) => own[m.load](block, 0, i));
	linear.set([1, 2, 3, 4]);
	own[m.store_bytes](block, 1, at + 1, 3);
	assertEqual(gc(), [0, 2, 3, 4], "store at both ends");
	linear.fill(5);
	own[m.load_bytes](block, 2, at + 2, 2);
	assertEqual(linear, [5, 5, 3, 4], "load at both ends");
	linear.fill(0xcc);
	for (const copy of [own[m.load_bytes], own[m.store_bytes]]) {
		copy(null, -1, -1, 0);
		for (const args of [
			[block, 0, at, -1], [block, -1, at, 1], [block, 3, at, 2],
			[block, 0x7fff_ffff, at, 2], [null, 0, at, 1],
			[block, 0, size - 1, 2], [block, 0, 0xffff_ffff, 2],
		]) {
			try {
				copy(...args);
				throw new Error("accepted invalid range " + args.slice(1));
			} catch (error) {
				if (!(error instanceof WebAssembly.RuntimeError)) throw error;
			}
			assertEqual(gc(), [0, 2, 3, 4], "failed store changed GC memory");
			assert(linear.every((it) => it === 0xcc), "failed load changed linear memory");
		}
	}
}

function byteCopies(api, description) {
	const { Vec_u8, Vec_String, String: text } = api.types;
	const { StreamSlab } = api.slab;
	const some = (option) => {
		const { tag, fields } = api.split(option);
		assert(tag === "Some", "missing slab piece");
		return fields[0];
	};
	const strings = Vec_String.make([text.make("démo")]);
	refuses(() => api.copyBytes(strings), "no list of bytes");
	const items = api.copyOut(strings);
	assert(Array.isArray(items) && text.split(items[0]) === "démo", "non-byte list");
	for (const length of [0, 1, 15, 16, 1200, 65537]) {
		const expected = Uint8Array.from({ length }, (_, i) => i * 71 + 9);
		const source = expected.slice();
		const vector = Vec_u8.make(source);
		source.fill(0);
		const result = api.copyOut(vector);
		assert(result instanceof Uint8Array, "byte list");
		refuses(() => api.copyOut(vector), "moved handle");
		const store = StreamSlab.new(length + 2, 1);
		// Keep a published prefix, forcing both tail and get to use a nonzero offset.
		api.copyInto(some(StreamSlab.tail(store, 1)), [42]);
		const prefix = some(StreamSlab.publish(store, 1));
		const tail = some(StreamSlab.tail(store, length + 1));
		api.copyInto(tail, new Uint8Array(length + 1).fill(0xff));
		api.copyInto(tail, expected);
		refusesRange(() => api.copyInto(tail, new Uint8Array(length + 2)), "too many bytes");
		for (const bad of [-1, 256, 1.5]) {
			refusesRange(() => Vec_u8.make([3, bad]), "out of range");
			refusesRange(() => api.copyInto(tail, [3, bad]), "out of range");
		}
		const piece = some(StreamSlab.publish(store, length + 1));
		const bytes = api.copyOut(some(StreamSlab.get(store, piece)));
		assert(bytes instanceof Uint8Array && bytes[length] === 0xff, "short write touched suffix");
		assertEqual(bytes.subarray(0, length), expected, "slab contents");
		assertEqual(api.copyBytes(some(StreamSlab.get(store, prefix))), [42], "overwrote prefix");
		assertEqual(result, expected, "vector contents after reusing staging");
	}

	const store = StreamSlab.new(4, 1);
	const tail = some(StreamSlab.tail(store, 4));
	let piece;
	function* expire() {
		yield 9;
		piece = some(StreamSlab.publish(store, 4));
	}
	refuses(() => api.copyInto(tail, expire()), "expired borrow");
	assertEqual(api.copyOut(some(StreamSlab.get(store, piece))), [0, 0, 0, 0], "expired write");

	const reserved = api.reserve(16);
	reserved.fill((bytes) => bytes.fill(0x11));
	const temporary = api.copy(Uint8Array.of(3, 4));
	const atEnd = () => api.region((1 << 20) - 16, 16);
	const string = description.bindings.types.String.make[1];
	const invalid = atEnd();
	const before = invalid.readBytes();
	refuses(() => api.copyIn(string, [0xc0, 0x80]));
	assert(before.byteLength === 16, "invalid UTF-8 grew memory");
	for (const into of [false, true]) {
		for (const grow of [true, false]) {
			const region = grow ? atEnd() : invalid;
			region.fill((bytes) => bytes.fill(0x22));
			const source = region.readBytes();
			const token = into ? some(StreamSlab.tail(StreamSlab.new(16, 1), 16)) : Vec_u8.make(source);
			if (into) api.copyInto(token, source);
			assert(source.byteLength === (grow ? 0 : 16), "unexpected input detachment");
			assert(region.readBytes().every((it) => it === 0x22), "source overwritten");
			region.fill((bytes) => bytes.fill(0));
			const out = api.copyOut(token);
			assert(out.buffer !== region.readBytes().buffer && out.length === 16 && out.every((it) => it === 0x22), "aliased byte copy");
			assertEqual(temporary.readBytes(), [3, 4], "temporary region overwritten");
			assert(reserved.readBytes().every((it) => it === 0x11), "reserved region overwritten");
		}
	}
	const owned = text.make("λ");
	const last = atEnd().readBytes();
	assert(text.split(owned) === "λ" && last.byteLength === 0, "decode across growth");
	api.end();
	refuses(() => temporary.readBytes(), "expired region");
}

function refuses(run, why) {
	try {
		run();
	} catch (e) {
		if (e instanceof TypeError && (!why || e.message.includes(why))) return;
		throw e;
	}
	throw new Error("accepted " + why);
}

function refusesRange(run, why) {
	try {
		run();
	} catch (e) {
		if (e instanceof RangeError && e.message.includes(why)) return;
		throw e;
	}
	throw new Error("accepted " + why);
}

function aliases(api) {
	const journal = (method, ...args) => api.call("boundary::owned::impl-Journal::" + method, ...args);
	const first = journal("new");
	const other = journal("new");
	journal("push", first, 65);
	journal("push", other, 200);
	const stale = journal("bytes", first);
	refuses(() => journal("append", first, first), "overlapping object");
	assert(hexOf(api.copyOut(stale)) === "41", "refusal changed the journal");
	const before = journal("bytes", first);
	journal("append", first, other);
	refuses(() => api.copyOut(before), "expired borrow");
	refuses(() => journal("bytes", other), "moved handle");
	refuses(() => journal("finish", other), "moved handle");
	assert(journal("finish", first) === 8942n, "Journal::finish");
	const copied = (to, from) => api.call("boundary::cases::copied", to, from);
	const all = api.region(16384, 8);
	all.write([1, 2, 3, 4, 5, 6, 7, 8]);
	const to = api.region(16384, 4);
	// One byte is in both, from either end, and then all of them are.
	refuses(() => copied(to, api.region(16384 + 3, 4)), "overlapping slice");
	refuses(() => copied(api.region(16384 + 3, 4), to), "overlapping slice");
	refuses(() => copied(to, to), "overlapping slice");
	assert(hexOf(all.readBytes()) === "0102030405060708", "overlap wrote output");
	assert(copied(to, api.region(16384 + 4, 3)) === 3n, "adjacent loans");
	assert(hexOf(all.readBytes()) === "0506070405060708", "adjacent loans wrote something else");
	return true;
}

function shared(api, description) {
	assert(typeof api.moq_auth?.Claims?.validate === "function", "caller-facing namespace");
	const reserved = api.reserve(4);
	reserved.write([1, 2, 3, 4]);
	const copied = api.copy(new Uint8Array([5, 6]));
	assert(hexOf(reserved.readBytes()) === "01020304" && hexOf(copied.readBytes()) === "0506", "reserved and copied regions");
	api.end();
	assert(hexOf(reserved.readBytes()) === "01020304", "reserved region survives end");
	const reused = api.copy(new Uint8Array([7, 8]));
	assert(reused.at === copied.at, "temporary storage reused");
	refuses(() => copied.readBytes(), "expired region");
	api.end();
	const slab = (method, ...args) => api.call("slab::store::impl-StreamSlab::" + method, ...args);
	const store = slab("new", 8, 2);
	const tail = api.split(slab("tail", store, 2)).fields[0];
	api.copyInto(tail, [7, 8]);
	const piece = api.split(slab("publish", store, 2)).fields[0];
	refuses(() => api.copyInto(tail, [9]), "expired borrow");
	const data = api.split(slab("get", store, piece)).fields[0];
	refuses(() => api.copyInto(data, [9]), "not a mutable");
	refuses(() => api.withView(data, () => 0), "shared slice");
	assert(hexOf(api.copyOut(data)) === "0708", "published bytes");
	slab("release", store, piece);
	refuses(() => slab("get", store, piece), "moved handle");

	const pattern = description.functions.find((it) => it.call === "read_pattern");
	const invalid = api.region(4096, 2);
	invalid.write([0xc0, 0x80]);
	refuses(() => api.call(pattern.export, invalid));
	const vector = description.names.indexOf("Vec<String>");
	const string = description.memories[description.types[vector].vec.memory].of;
	refuses(() => api.copyIn(string, invalid.readBytes()));
	const text = (s) => api.copyIn(string, new TextEncoder().encode(s));
	const bytes = api.region(8192, 4);
	bytes.write(new TextEncoder().encode("a/**"));
	const result = api.split(api.call(pattern.export, bytes));
	assert(result.tag === "Ok", "pattern");
	const before = api.copyIn(vector, result.fields);
	const after = api.copyIn(vector, [text("a/b")]);
	const held = api.copyIn(vector, ["", "a", "a/b", "a/b/c", "b", "c/d"].map(text));
	const path = description.functions.find((it) => it.call === "moved_paths").export;
	refuses(() => api.call(path, before, before, held), "overlapping object");
	const moved = api.split(api.call(path, before, after, held));
	assert(moved.tag === "Ok", "paths");
	refuses(() => api.copyOut(before), "moved handle");
	const claims = description.names.indexOf("moq_auth::decide::Claims");
	const arg = api.make(claims, "", text("demo"), moved.fields[0], api.copyIn(vector, []));
	const typed = api.moq_auth.Claims.make({ root: text("demo"), publish: api.copyIn(vector, []), subscribe: api.copyIn(vector, []) });
	const typedParts = api.moq_auth.Claims.split(typed);
	assert(typedParts.tag === "" && typedParts.fields.root, "typed aggregate namespace");
	assert(!("make" in api.moq_mux_core.Defaults), "opaque constructor");
	const strings = api.types.Vec_String.make([]);
	refuses(() => api.types.Vec_u8.split(strings), "wrong handle type");
	assert(api.types.Vec_String.split(strings).length === 0, "refusal left the list intact");
	const validate = description.functions.find((it) => it.call === "Claims::validate");
	assert(api.split(api.call(validate.export, arg)).tag === "Ok", "authorization of moved paths");
}

function poolChecks(api, RegionPool) {
	refusesRange(() => new RegionPool(api, 0), "invalid region pool");
	refusesRange(() => new RegionPool(api, 1, 1.5), "invalid region pool");
	const pool = new RegionPool(api, 3, 2);
	const first = pool.acquire();
	const second = pool.acquire();
	refusesRange(() => pool.acquire(), "exhausted");
	first.write(Uint8Array.of(1, 2, 3));
	second.write(Uint8Array.of(4, 5, 6));
	pool.release(first);
	refuses(() => pool.release(first), "not checked out");
	const replacement = pool.acquire();
	refuses(() => first.readBytes(), "region from this instance");
	const other = api.reserve(65537);
	refuses(() => pool.release(other), "not checked out");
	assert(hexOf(replacement.readBytes()) === "010203" && hexOf(second.readBytes()) === "040506", "pool retained its bytes");
	if (typeof EncodedVideoChunk === "function") {
		const chunk = new EncodedVideoChunk({ type: "key", timestamp: 0, data: replacement.readBytes() });
		second.fill((bytes) => chunk.copyTo(bytes));
		assert(hexOf(second.readBytes()) === "010203", "WebCodecs region copy");
	}
	pool.release(second);
	pool.release(replacement);
	pool[Symbol.dispose]();
}

function nanChecks(api, { functions, types }) {
	for (const name of ["single", "double", "maybe_single", "maybe_double"]) {
		const fn = functions.find((it) => it.call === name);
		assert(types[fn.parameters[0].of] === name && types[fn.result] === name, name + " descriptor");
		const identity = api.nan[name];
		refuses(() => identity("NaN"), "invalid scalar");
		if (name.startsWith("maybe_")) {
			assert(Number.isNaN(identity(NaN)), name + " accepts NaN");
		} else {
			refuses(() => identity(NaN), "invalid scalar");
		}
		if (name.endsWith("single")) {
			refusesRange(() => identity(0.1), "f32 is not exact");
			assert(identity(Math.fround(0.1)) === Math.fround(0.1), name + " exact precision");
		} else {
			assert(identity(0.1) === 0.1, name + " precision");
		}
	}
	return true;
}
