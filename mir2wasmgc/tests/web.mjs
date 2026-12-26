// The same recordings through the binding that ships. Only the recorder knows which
// results have names, when to copy a Copy value, and how to spell a value in JSON.
import { Values, bytesOf, hexOf, isHidden, isOption, replay } from "./replay.mjs";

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
		this.types.forEach((t, of) => {
			for (const v of t.enum ?? (t.struct ? [t.struct] : [])) this.build.set(v.make, { of, tag: v.name });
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
		region.bytes.set(bytes);
		return this.calls.get(fn.export)(region);
	}

	argument({ of, lent }, json) {
		if (lent === null) return super.argument({ of, lent }, json);
		const bytes = this.types[of].text ? new TextEncoder().encode(json) : bytesOf(json);
		const region = this.own.region(this.next, bytes.length);
		this.next += bytes.length;
		region.bytes.set(bytes);
		return { given: [region], after: () => hexOf(region.bytes) };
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
		if (t.integer) return typeof value === "bigint" ? String(value) : value;
		if (t === "boolean" || t === "unit") return value;
		const list = t.vec ?? t.slice ?? t.text ?? t.string;
		if (list) {
			const items = this.own.copyOut(value);
			if (t.text || t.string) return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(Uint8Array.from(items));
			const item = this.memories[list.memory].of;
			if (this.types[item].integer?.[0] === 8) return hexOf(items);
			return items.map((it, i) => this.show(item, [it], wanted?.[i]));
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

export async function main([input], host) {
	const { folder, crates, motion } = JSON.parse(input);
	const { instantiate } = await host.load(folder + "/index.mjs");
	const json = await host.text(folder + "/index.json");
	const description = JSON.parse(json);
	const api = await instantiate(await host.bytes(folder + "/index.wasm"), json);
	if (motion) return aliases(api, description, motion, host);
	if (crates.length > 1) {
		const { exercise } = await host.load(folder + "/consumer.mjs");
		exercise(api, description.names);
		shared(api, description);
	}
	const results = {};
	for (const { name, path, cases, exports } of crates) {
		const functions = description.functions.filter((fn) => exports.includes(fn.export));
		const read = (file) => host.text(path + "/mir/" + file);
		results[name] = await replay(new Web(api, description), functions, read, cases);
		results[name].uncalled = results[name].uncalled.length;
	}
	return results;
}

function assert(ok, message) {
	if (!ok) throw new Error(message);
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

async function aliases(api, description, motion, host) {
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
	const fn = description.functions.find((fn) => fn.call === "scalar_chroma");
	const rows = await host.text(motion + "/mir/calls.txt");
	const row = rows.trim().split("\n").map(JSON.parse).find((it) => it.call === fn.call);
	const values = new Web(api, description);
	const args = row.args.map((arg, i) => values.argument(fn.parameters[i], arg).given[0]);
	const [dst, src, ...rest] = args;
	const overlap = api.region(16384 + dst.bytes.length - 1, src.bytes.length);
	refuses(() => api.call(fn.export, dst, overlap, ...rest), "overlapping slice");
	assert(hexOf(dst.bytes) === row.args[0], "overlap wrote output");
	assert(api.call(fn.export, ...args) === row.result && hexOf(dst.bytes) === row.after[0], "adjacent loans");
	return true;
}

function shared(api, description) {
	assert(typeof api.moq_auth?.Claims?.validate === "function", "caller-facing namespace");
	const reserved = api.reserve(4);
	reserved.bytes.set([1, 2, 3, 4]);
	const copied = api.copy(new Uint8Array([5, 6]));
	assert(hexOf(reserved.bytes) === "01020304" && hexOf(copied.bytes) === "0506", "reserved and copied regions");
	api.end();
	assert(hexOf(reserved.bytes) === "01020304", "reserved region survives end");
	const reused = api.copy(new Uint8Array([7, 8]));
	assert(reused.at === copied.at, "temporary storage reused");
	refuses(() => copied.bytes, "expired region");
	api.end();
	const slab = (method, ...args) => api.call("slab::store::impl-StreamSlab::" + method, ...args);
	const store = slab("new", 8, 2);
	const tail = api.split(slab("tail", store, 2)).fields[0];
	api.copyInto(tail, [7, 8]);
	const piece = api.split(slab("publish", store, 2)).fields[0];
	refuses(() => api.copyInto(tail, [9]), "expired borrow");
	const data = api.split(slab("get", store, piece)).fields[0];
	refuses(() => api.copyInto(data, [9]), "not a mutable");
	assert(hexOf(api.copyOut(data)) === "0708", "published bytes");
	slab("release", store, piece);
	refuses(() => slab("get", store, piece), "moved handle");

	const pattern = description.functions.find((it) => it.call === "read_pattern");
	const invalid = api.region(4096, 2);
	invalid.bytes.set([0xc0, 0x80]);
	refuses(() => api.call(pattern.export, invalid));
	const vector = description.names.indexOf("Vec<String>");
	const string = description.memories[description.types[vector].vec.memory].of;
	refuses(() => api.copyIn(string, invalid.bytes));
	const text = (s) => api.copyIn(string, new TextEncoder().encode(s));
	const bytes = api.region(8192, 4);
	bytes.bytes.set(new TextEncoder().encode("a/**"));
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
