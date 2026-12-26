// Calls crates' modules as Rattle's interpreter called their MIR, and compares each answer.
//
//     run.mjs replay.mjs JSON
//
// JSON is a list of `{ module, crate, cases }`. `module` is the file of a module, and beside it `MODULE.json` says what its exports
// take. `crate` has `mir/calls.txt`, a line for each call, and `mir/cases.txt`, a line `NAME INPUT ANSWER` for each case of
// the functions in `cases`. For each it gives how many answers it compared, which calls it had no export for, how many
// others are lost, as they take an object that one of those gives, how many objects were dropped, which the garbage collector does
// by itself, and which exports nothing called.

const view = new DataView(new ArrayBuffer(8));
const bytesOf = (digits) => Uint8Array.from(digits.match(/../g) ?? [], (it) => Number.parseInt(it, 16));
const isObject = (json) => json !== null && typeof json === "object" && !Array.isArray(json);
const isHidden = (json) => isObject(json) && Object.keys(json).length === 1 && typeof json.object === "string";
/** The names of all objects in a value. */
const hidden = (json) => (isHidden(json) ? [json.object] : isObject(json) || Array.isArray(json) ? Object.values(json).flatMap(hidden) : []);
const isOption = (is) => is.enum?.length === 2 && is.enum[0].name === "None" && is.enum[1].name === "Some";

/** Turns the JSON of a line into values of WebAssembly's, a list for each value of the source, and back. */
export class Values {
	/** Those that a line can't show, by name: the memory that each is in, and the pointer to it, or its values. */
	objects = new Map();

	constructor(own, { types, memories }) {
		this.own = own;
		this.types = types;
		this.memories = memories;
		this.next = own.heap?.value;
	}

	call(name, ...given) {
		const it = this.own[name](...given);
		return it === undefined ? [] : Array.isArray(it) ? it : [it];
	}

	// ---- Memory

	allocate(memory, count) {
		if (memory.linear === null) return memory.new === null ? new Array(memory.pointer).fill(0) : this.call(memory.new, count);
		const at = Math.ceil(this.next / 16) * 16;
		this.next = at + memory.linear * count;
		const missing = this.next - this.own.memory.buffer.byteLength;
		if (missing > 0) this.own.memory.grow(Math.ceil(missing / 65536));
		return [at];
	}

	load(memory, pointer, index) {
		return memory.load === null ? [] : this.call(memory.load, ...pointer, index);
	}

	store(memory, pointer, index, values) {
		if (memory.store !== null) this.call(memory.store, ...pointer, index, ...values);
	}

	list(memory, json) {
		const isBytes = typeof json === "string";
		const items = isBytes ? [...bytesOf(json)] : json;
		if (isBytes && this.types[memory.of].integer?.[0] !== 8) throw new Error("digits for a list of no bytes");
		const pointer = this.allocate(memory, items.length);
		items.forEach((it, i) => this.store(memory, pointer, i, this.take(memory.of, it)));
		return [pointer, items.length];
	}

	/** The pointer to an object, which is in this memory from now on. */
	place(memory, name) {
		const it = this.objects.get(name);
		if (it === undefined) throw new Error(`no object ${name}`);
		if (it.memory === memory && it.index === 0) return it.pointer;
		const values = this.moved(name, memory.of);
		const pointer = this.allocate(memory, 1);
		this.store(memory, pointer, 0, values);
		this.objects.set(name, { type: memory.of, memory, pointer, index: 0 });
		return pointer;
	}

	moved(name, type) {
		const it = this.objects.get(name);
		if (it === undefined) throw new Error(`no object ${name}`);
		if (it.type !== type) throw new Error(`${name} is of type ${it.type}, not ${type}`);
		return it.values ?? this.load(it.memory, it.pointer, it.index);
	}

	// ---- Into the module

	take(type, json) {
		const is = this.types[type];
		if (is.reference !== undefined) {
			const memory = this.memories[is.reference];
			if (isHidden(json)) return this.place(memory, json.object);
			const pointer = this.allocate(memory, 1);
			this.store(memory, pointer, 0, this.take(memory.of, json));
			return pointer;
		}
		if (isHidden(json) && !isOption(is)) return this.moved(json.object, type);
		switch (is) {
			case "unit":
				return [];
			case "boolean":
				return [json ? 1 : 0];
			case "character":
				return [json.codePointAt(0)];
			case "single":
				view.setUint32(0, json);
				return [view.getFloat32(0)];
			case "double":
				view.setBigUint64(0, BigInt(json));
				return [view.getFloat64(0)];
			case "hidden":
				throw new Error("a value whose fields nothing says");
		}
		if (is.integer) {
			const [bits] = is.integer;
			if (bits <= 32) return [json];
			const it = BigInt(json);
			return bits === 64 ? [BigInt.asIntN(64, it)] : [BigInt.asIntN(64, it), BigInt.asIntN(64, it >> 64n)];
		}
		const list = is.slice ?? is.vec ?? is.text ?? is.string;
		if (list) {
			const isText = is.slice === undefined && is.vec === undefined;
			const memory = this.memories[list.memory];
			const [pointer, count] = this.list(memory, isText ? hexOf(new TextEncoder().encode(json)) : json);
			return this.call(list.make, ...pointer, BigInt(count));
		}
		if (is.struct) return this.fields(is.struct, json);
		return this.variant(is, json);
	}

	fields({ make, members }, json) {
		const values = members.map(({ name, of }, i) => {
			let it;
			if (name !== null && isObject(json)) it = json[name];
			else if (members.length === 1) it = json;
			// A value that is made of bytes is a struct of them.
			else it = typeof json === "string" ? bytesOf(json)[i] : json[i];
			return this.take(of, it);
		});
		return this.call(make, ...values.flat());
	}

	variant(is, json) {
		const variants = is.enum;
		let name = typeof json === "string" ? json : Object.keys(json ?? {})[0];
		let payload = isObject(json) ? json[name] : undefined;
		if (isOption(is)) {
			if (json === null) name = "None";
			else if (!(this.isNullable(variants[1].members[0].of) && isObject(json) && name === "Some")) [name, payload] = ["Some", json];
		}
		// One that is made of a number is the variant of that number.
		const number = typeof json === "number" && name === undefined ? json : variants.findIndex((it) => it.name === name);
		if (!(number in variants)) throw new Error(`no variant ${name}`);
		return this.fields(variants[number], payload);
	}

	/** Whether a line writes one of its values as `null`. */
	isNullable(type) {
		return this.types[type] === "unit" || isOption(this.types[type]);
	}

	// ---- Out of the module

	/** What a line would have for it. `wanted` is what it has, which names an object. */
	show(type, values, wanted, place) {
		const is = this.types[type];
		if (is.reference !== undefined) {
			const memory = this.memories[is.reference];
			return this.show(memory.of, this.load(memory, values, 0), wanted, { memory, pointer: values, index: 0 });
		}
		if (isHidden(wanted) && !isOption(is)) {
			this.objects.set(wanted.object, { type, values, ...place, ...(place && { values: undefined }) });
			return wanted;
		}
		switch (is) {
			case "unit":
				return null;
			case "boolean":
				if (values[0] !== 0 && values[0] !== 1) throw new Error(`${values[0]} is no boolean`);
				return values[0] === 1;
			case "character":
				return String.fromCodePoint(values[0]);
			case "single":
				view.setFloat32(0, values[0]);
				return view.getUint32(0);
			case "double":
				view.setFloat64(0, values[0]);
				return String(view.getBigUint64(0));
			case "hidden":
				throw new Error("a value whose fields nothing says");
		}
		if (is.integer) {
			const [bits, isSigned] = is.integer;
			const wrap = isSigned ? BigInt.asIntN : BigInt.asUintN;
			if (bits > 64) return String(wrap(bits, BigInt.asUintN(64, values[0]) + (values[1] << 64n)));
			const it = BigInt(values[0]);
			// One of 32 bits has no sign in WebAssembly, and a smaller one has all of its bits.
			if (bits < 32 && it !== wrap(bits, it)) throw new Error(`${it} isn't of ${bits} bits`);
			return bits === 64 ? String(wrap(64, it)) : Number(wrap(bits, it));
		}
		const list = is.slice ?? is.vec ?? is.text ?? is.string;
		if (list) {
			const all = this.call(list.split, ...values);
			const it = this.shown(this.memories[list.memory], all.slice(0, -1), Number(all.at(-1)), wanted, is.text || is.string);
			return is.text || is.string ? new TextDecoder("utf-8", { fatal: true }).decode(bytesOf(it)) : it;
		}
		if (is.struct) {
			const { members } = is.struct;
			// One that is made of its only field.
			const isMade = members.length === 1 && wanted !== undefined && !(isObject(wanted) && members[0].name in wanted);
			if (isMade) return this.member(members[0], values, wanted);
			return this.named(members, values, wanted);
		}
		const number = values[0];
		if (!(number in is.enum)) throw new Error(`no variant ${number}`);
		const { name, members } = is.enum[number];
		if (isOption(is)) {
			if (name === "None") return null;
			if (!this.isNullable(members[0].of)) return this.member(members[0], values, wanted);
		}
		if (members.length === 0) return name;
		const inner = wanted?.[name];
		if (members.length === 1 && members[0].name === null) return { [name]: this.member(members[0], values, inner) };
		return { [name]: this.named(members, values, inner) };
	}

	named(members, values, wanted) {
		const all = members.map((it, i) => this.member(it, values, wanted?.[it.name ?? i]));
		if (members.length > 0 && members[0].name === null) return all;
		return Object.fromEntries(members.map((it, i) => [it.name, all[i]]));
	}

	member({ of, get }, values, wanted) {
		return this.show(of, this.call(get, ...values), wanted);
	}

	shown(memory, pointer, count, wanted, isText) {
		const all = Array.from({ length: count }, (_, i) => this.show(memory.of, this.load(memory, pointer, i), wanted?.[i], { memory, pointer, index: i }));
		const { integer } = this.types[memory.of];
		return isText || (integer?.[0] === 8 && !integer[1]) ? hexOf(all) : all;
	}

	// ---- What a host gives by itself

	/** The arguments for a parameter, and what it is after the call. */
	argument({ of, lent }, json) {
		if (lent === null) {
			const values = this.take(of, json);
			return { given: values, after: (wanted) => this.show(of, values, wanted) };
		}
		const memory = this.memories[lent];
		const isText = this.types[of].text !== undefined;
		const [pointer, count] = this.list(memory, isText ? hexOf(new TextEncoder().encode(json)) : json);
		// The shell has no index into an array.
		return { given: [pointer[0], count], after: (wanted) => this.shown(memory, pointer, count, wanted, isText) };
	}
}

function hexOf(bytes) {
	return Array.from(bytes, (it) => it.toString(16).padStart(2, "0")).join("");
}

/** `read` gives the text of a file in the crate's `mir`, or nothing if there is none. */
async function replay(own, description, read, cases) {
	const { functions } = description;
	const seen = { calls: 0, cases: 0, drops: 0, skipped: {}, lost: 0 };
	// The objects that a skipped call gives.
	const missing = new Set();
	const called = new Set(cases);
	const wrong = [];
	const lines = async (name) => (await read(name))?.split("\n").slice(0, -1);
	const top = (error) => error.stack.split("\n").slice(0, 8).join("\n");

	const values = new Values(own, description);
	for (const line of (await lines("calls.txt")) ?? []) {
		const want = JSON.parse(line);
		if (want.drop !== undefined) {
			seen.drops++;
			values.objects.delete(want.drop);
			continue;
		}
		const it = functions.find((it) => it.call === want.call);
		if (it === undefined) {
			seen.skipped[want.call] = (seen.skipped[want.call] ?? 0) + 1;
			for (const name of hidden(want.result)) missing.add(name);
			continue;
		}
		if (hidden(want.args).some((name) => missing.has(name))) {
			seen.lost++;
			called.add(it.export);
			for (const name of hidden(want.result)) missing.add(name);
			continue;
		}
		seen.calls++;
		called.add(it.export);
		try {
			const args = want.args.map((json, i) => values.argument(it.parameters[i], json));
			const result = values.call(it.export, ...args.flatMap((it) => it.given));
			const got = { call: want.call, args: want.args, result: values.show(it.result, result, want.result) };
			// The recorder says none if the result borrows from it.
			if (want.after !== undefined) {
				const changed = args.filter((_, i) => it.parameters[i].is_changed && !isHidden(want.args[i]));
				got.after = changed.map((it, k) => it.after(want.after[k]));
			}
			if (JSON.stringify(got) !== JSON.stringify(want)) wrong.push(`got ${JSON.stringify(got)}\nfor ${line}`);
		} catch (error) {
			wrong.push(`${top(error)}\nfor ${line}`);
		}
	}

	for (const name of cases) {
		const rows = (await lines("cases.txt")).filter((it) => it.startsWith(`${name} `));
		if (rows.length === 0) throw new Error(`${name} has no cases`);
		const { parameters } = functions.find((it) => it.export === name);
		const memory = description.memories[parameters[0].lent];
		for (const line of rows) {
			seen.cases++;
			const [, input, answer] = line.split(" ");
			const bytes = bytesOf(input);
			let got;
			try {
				// Nothing keeps one of these, so the next one can have the same place.
				values.next = own.heap?.value;
				const pointer = values.allocate(memory, bytes.length);
				if (memory.linear === null) bytes.forEach((it, i) => values.store(memory, pointer, i, [it]));
				else new Uint8Array(own.memory.buffer).set(bytes, pointer[0]);
				got = String(BigInt.asUintN(64, own[name](pointer[0], bytes.length)));
			} catch (error) {
				got = top(error);
			}
			if (got !== answer) wrong.push(`${name} gave ${got} for ${line}`);
		}
	}
	const uncalled = functions.filter((it) => !called.has(it.export)).map((it) => it.call);
	return { ...seen, uncalled, wrong: wrong.length, first: wrong.slice(0, 5) };
}

export async function main([all], host) {
	const one = async ({ module, crate, cases }) => {
		const { instance } = await WebAssembly.instantiate(await host.bytes(module));
		const description = JSON.parse(await host.text(`${module}.json`));
		return replay(instance.exports, description, (name) => host.text(`${crate}/mir/${name}`), cases);
	};
	const found = [];
	for (const it of JSON.parse(all)) found.push(await one(it));
	return found;
}
