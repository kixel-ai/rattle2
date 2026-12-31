// Replays Rattle's recordings through a web package of `mir2llvm`, and looks for what its binding leaves behind.
//
//     mir2llvm/tests/run/run.mjs mir2llvm/tests/web.mjs JSON
//
// The harness is the web backend's, as both bindings have the same calls. JSON says which part to `run`, and what that needs.
import { Values, replay } from "./replay.mjs";
import { Web, main as checks } from "./shared.mjs";
import { arrays } from "./web/arrays.mjs";
import { binding, borrows, exhausted, kept, lends, reprValid, rounds, started, trapped, views, words } from "./web/binding.mjs";
import { lists } from "./web/lists.mjs";
import { operators } from "./web/operators.mjs";
import { runtime } from "./web/runtime.mjs";

const isFloat = (t) => /(single|double)$/.test(t);

/** The harness for a description whose variants have no constructors in the module, which keeps each handle to dispose of it. */
export class Linear extends Web {
	constructor(api, description) {
		let next = 0;
		for (const t of description.types) for (const it of t.enum ?? (t.struct ? [t.struct] : [])) it.make = next++;
		const handles = [];
		const kept = (it) => {
			if (typeof it?.[Symbol.dispose] === "function") handles.push(it);
			return it;
		};
		// The typed methods in the tree call the same functions, so their results are kept by `call` below.
		super(
			{
				...api,
				make: (...args) => kept(api.make(...args)),
				duplicate: (it) => kept(api.duplicate(it)),
				copyIn: (...args) => kept(api.copyIn(...args)),
				split(token) {
					const it = api.split(token);
					it.fields.forEach(kept);
					return it;
				},
				copyOut(token) {
					const it = api.copyOut(token);
					if (Array.isArray(it)) it.forEach(kept);
					return it;
				},
			},
			description,
		);
		this.kept = kept;
		this.handles = handles;
		this.hasArena = description.arena;
	}

	call(path, ...args) {
		return super.call(path, ...args).map(this.kept);
	}

	// A kind without parts is a string here, and so has a `slice` that is no list.
	take(of, json) {
		return isFloat(this.types[of]) ? Values.prototype.take.call(this, of, json) : super.take(of, json);
	}

	show(of, values, wanted) {
		return isFloat(this.types[of]) ? Values.prototype.show.call(this, of, values, wanted) : super.show(of, values, wanted);
	}

	// A line has the bits of a float.
	argument(parameter, json) {
		const { of, lent } = parameter;
		const element = lent === null ? undefined : this.types[this.memories[lent].of];
		if (!isFloat(element)) return super.argument(parameter, json);
		const Bits = element.endsWith("single") ? Uint32Array : BigUint64Array;
		const from = Bits.from(json, Bits === Uint32Array ? Number : BigInt);
		this.next = Math.ceil(this.next / 8) * 8;
		const region = this.own.region(this.next, from.byteLength);
		this.next += from.byteLength;
		region.write(new Uint8Array(from.buffer));
		const after = () => Array.from(new Bits(region.readBytes().buffer), (it) => (typeof it === "bigint" ? String(it) : it));
		return { given: [region], after };
	}

	// One case is a request that keeps nothing.
	script(fn, bytes) {
		return this.hasArena ? this.own.arena(() => super.script(fn, bytes)) : super.script(fn, bytes);
	}

	/** Disposes of all that is left, what borrows before what it borrows from. */
	dispose() {
		for (const it of this.handles.reverse()) it[Symbol.dispose]();
		this.own.end();
	}
}

async function replays({ folder, crate, cases, hasCalls, makesWeights }, host) {
	let json = await host.text(folder + "/index.json");
	let wasm;
	if (makesWeights) {
		// This is a recording fixture only. Keep production instantiate strict by
		// rewriting both test inputs together instead of overriding authenticated
		// metadata at runtime.
		const fixture = JSON.parse(json);
		// It has a `Weights`, which only its crate makes, so nothing says that it is a slice like the one of samples.
		const taken = (call) => fixture.functions.find((it) => it.call === call).parameters[0].of;
		const weights = fixture.types[taken("fir")].enum[1].members[0].of;
		if (fixture.types[weights] !== "hidden") throw new Error("a description of private fields");
		fixture.types[weights] = { struct: { name: "", members: [{ name: "all", of: taken("filter_into"), at: 0 }] } };
		fixture.opaque = [];
		json = JSON.stringify(fixture);
		wasm = replaceCustomSection(await host.bytes(folder + "/index.wasm"), "snek.index", json);
	}
	const description = JSON.parse(json);
	const { api, live } = await started(folder, json, host, undefined, wasm);
	// The window of `region` stays.
	api.region(0, 0);
	const before = live();
	const values = new Linear(api, description);
	const read = async (file) => (file !== "calls.txt" || hasCalls ? host.text(crate + "/mir/" + file) : undefined);
	const seen = await replay(values, description.functions, read, cases);
	values.dispose();
	return { ...seen, uncalled: seen.uncalled.length, left: live() - before };
}

/** The recorded calls of these exports alone, whose values have fixed-size arrays. */
async function recorded({ folder, crate }, host) {
	const json = await host.text(folder + "/index.json");
	const description = JSON.parse(json);
	const { api, live } = await started(folder, json, host);
	// The window of `region` stays.
	api.region(0, 0);
	const before = live();
	const values = new Linear(api, description);
	const calls = new Set(description.functions.map((it) => it.call));
	const lines = (await host.text(crate + "/mir/calls.txt")).split("\n").filter((it) => it && calls.has(JSON.parse(it).call));
	const read = async (file) => (file === "calls.txt" ? lines.join("\n") + "\n" : undefined);
	const seen = await replay(values, description.functions, read, []);
	values.dispose();
	return { ...seen, left: live() - before };
}

async function optional({ folder }, host) {
	const json = await host.text(folder + "/index.json");
	const description = JSON.parse(json);
	const { instantiate } = await host.load(folder + "/index.mjs");
	const api = await instantiate(await host.bytes(folder + "/index.wasm"), json);
	const joined = description.functions.find((it) => it.export === "boundary::owned::joined");
	const option = joined.parameters[0].of;
	const journal = api.call("boundary::owned::impl-Journal::new");
	api.call("boundary::owned::impl-Journal::push", journal, 65);
	const some = api.make(option, "Some", journal);
	const result = api.call(joined.export, some, null);
	if (!result || typeof result !== "object") throw new Error("nullable handle result");
	result[Symbol.dispose]();
	const none = api.make(option, "None");
	none[Symbol.dispose]();
	const another = api.make(option, "Some", api.call("boundary::owned::impl-Journal::new"));
	try {
		api.call(joined.export, another, undefined);
		throw new Error("accepted undefined optional handle");
	} catch (error) {
		if (!(error instanceof TypeError) || !error.message.includes("nullable handle")) throw error;
	}
	try {
		api.call(joined.export, another, 3);
		throw new Error("accepted wrong optional handle");
	} catch (error) {
		if (!(error instanceof TypeError)) throw error;
	}
	another[Symbol.dispose]();
	return true;
}

async function optional_mut({ folder }, host) {
	const json = await host.text(folder + "/index.json");
	const description = JSON.parse(json);
	const { instantiate } = await host.load(folder + "/index.mjs");
	const api = await instantiate(await host.bytes(folder + "/index.wasm"), json);
	const fn = description.functions[0];
	const memory = description.memories[description.types[fn.parameters[0].of].reference];
	const own = api.make(memory.of, "", 7);
	api.call(fn.export, null);
	api.call(fn.export, own);
	try {
		api.call(fn.export, undefined);
		throw new Error("accepted undefined optional mutable handle");
	} catch (error) {
		if (!(error instanceof TypeError) || !error.message.includes("nullable handle")) throw error;
	}
	own[Symbol.dispose]();
	return true;
}

function replaceCustomSection(module, wanted, text) {
	const bytes = new Uint8Array(module);
	const uleb = (at) => {
		let value = 0, shift = 0;
		for (;;) {
			const byte = bytes[at++];
			value += (byte & 0x7f) * 2 ** shift;
			if (!(byte & 0x80)) return [value, at];
			shift += 7;
		}
	};
	const encode = (value) => {
		const out = [];
		do { const byte = value & 0x7f; value >>>= 7; out.push(byte | (value ? 0x80 : 0)); } while (value);
		return out;
	};
	const name = new TextEncoder().encode(wanted);
	const payload = [...encode(name.length), ...name, ...new TextEncoder().encode(text)];
	const replacement = new Uint8Array([0, ...encode(payload.length), ...payload]);
	const kept = [bytes.slice(0, 8)];
	let at = 8;
	while (at < bytes.length) {
		const start = at;
		const id = bytes[at++];
		const [size, afterSize] = uleb(at);
		at = afterSize;
		const end = at + size;
		let drop = false;
		if (id === 0) {
			const [nameLength, afterNameLength] = uleb(at);
			const sectionName = new TextDecoder().decode(bytes.subarray(afterNameLength, afterNameLength + nameLength));
			drop = sectionName === wanted;
		}
		if (!drop) kept.push(bytes.slice(start, end));
		at = end;
	}
	kept.push(replacement);
	const result = new Uint8Array(kept.reduce((sum, it) => sum + it.length, 0));
	let offset = 0;
	for (const it of kept) { result.set(it, offset); offset += it.length; }
	return result;
}

/** The checks of the web backend's own harness, for which each variant needs the number that its own description has. */
function shared(given, host) {
	return checks([JSON.stringify(given)], host);
}

export function main([input], host) {
	const { run, ...given } = JSON.parse(input);
	return { replay: replays, recorded, optional, optional_mut, arrays, lists, operators, runtime, binding, borrows, lends, exhausted, kept, reprValid, trapped, rounds, views, words, shared }[run](given, host);
}
