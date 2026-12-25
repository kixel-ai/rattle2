// Turns the JSON of `mir/calls.txt` into the arguments of an export, and what it gives back into JSON.
//
// `types.json` says where each field of a value is among its variables ("parts") and among its slots in memory.
// `rattle/record/src/calls.rt` says how a line writes each value.

const view = new DataView(new ArrayBuffer(8));

/** An integer past 32 bits in the one form that the runtime has for it. */
export function wide(value, bits, signed) {
	if (value <= 9007199254740991n && value >= -9007199254740991n) return Number(value);
	const word = (at) => Number(BigInt.asUintN(32, value >> BigInt(at)));
	const hi = signed ? word(bits - 32) | 0 : word(bits - 32);
	return bits === 64 ? { hi, lo: word(0) } : { hi, w2: word(64), w1: word(32), lo: word(0) };
}

export function big(value) {
	if (typeof value === "number") {
		if (!Number.isSafeInteger(value) || Object.is(value, -0)) throw new Error(`${value} is no integer that the runtime makes`);
		return BigInt(value);
	}
	const words = "w1" in value ? [value.w2, value.w1, value.lo] : [value.lo];
	const it = words.reduce((sum, word) => (sum << 32n) + BigInt(word), BigInt(value.hi));
	if (it <= 9007199254740991n && it >= -9007199254740991n) throw new Error(`limbs for ${it}`);
	return it;
}

export const bytesOf = (digits) => Uint8Array.from(digits.match(/../g) ?? [], (it) => Number.parseInt(it, 16));
export const digitsOf = (bytes) => Array.from(bytes, (it) => it.toString(16).padStart(2, "0")).join("");

const isObject = (json) => json !== null && typeof json === "object" && !Array.isArray(json);
export const isHidden = (json) => isObject(json) && Object.keys(json).length === 1 && typeof json.object === "string";

export class Values {
	/** Those that a line can't show, by name: their type, and where in memory they are. */
	objects = new Map();
	/** The object of JavaScript's that stands for each number. */
	foreign = new Map();

	constructor(types, rs) {
		this.types = types;
		this.rs = rs;
	}

	// ---- What a caller has for some parts of a value

	/** The arguments for these parts of a parameter. */
	given(pieces, parts) {
		return pieces.map((piece) => {
			const [[kind, of]] = Object.entries(piece);
			if (kind === "part" || kind === "object") return parts[of];
			if (kind === "view") return parts[of.part];
			if (!of.when.every(([part, variant]) => parts[part] === variant)) return undefined;
			const [block, index] = parts.slice(of.part);
			return kind === "lent" ? new this.rs[of.class](block, index) : new this.rs[of.class](parts.slice(of.part, of.part + 4));
		});
	}

	/** The parts of what an export gives. */
	received(type, pieces, value) {
		const values = pieces.length === 0 ? [] : pieces.length === 1 ? [value] : value;
		if (values.length !== pieces.length) throw new Error(`${values.length} values for ${pieces.length}`);
		const parts = this.empty(type);
		pieces.forEach((piece, i) => {
			const [[kind, of]] = Object.entries(piece);
			if (kind === "part" || kind === "object") {
				parts[of] = values[i];
				return;
			}
			if (kind === "view") {
				parts[of.part] = values[i];
				return;
			}
			const isThere = of.when.every(([part, variant]) => parts[part] === variant);
			if (isThere !== (values[i] !== undefined)) throw new Error(`a ${of.class} is ${isThere ? "missing" : "there"}`);
			if (!isThere) return;
			if (values[i].constructor !== this.rs[of.class]) throw new Error(`a ${values[i].constructor.name} for a ${of.class}`);
			const { header, index } = values[i];
			const own = kind === "lent" ? [header, index] : header.slice(index, index + 4);
			own.forEach((it, k) => (parts[of.part + k] = it));
		});
		return parts;
	}

	// ---- Memory

	load(type, block, index) {
		return this.types[type].parts.map(({ slot, holds }) => {
			const at = index + slot;
			return typeof holds === "object" ? block.slice(at, at + holds.copy) : block[at];
		});
	}

	store(type, block, index, parts) {
		this.types[type].parts.forEach(({ slot, holds }, i) => {
			if (typeof holds !== "object") block[index + slot] = parts[i];
			else for (let k = 0; k < holds.copy; k++) block[index + slot + k] = parts[i][k];
		});
	}

	/** Memory for some values. One of bytes has to be what the runtime makes of it. */
	memory(type, count) {
		const size = this.types[type].slots * count;
		return this.isByte(type) ? new Uint8Array(size) : new Array(size).fill(0);
	}

	isByte(type) {
		const { integer } = this.types[type].is;
		return integer !== undefined && integer[0] === 8 && !integer[1];
	}

	/** Parts of nothing, which the fields of a variant go into. */
	empty(type) {
		return this.types[type].parts.map(({ holds }) => {
			if (typeof holds === "object") return new Array(holds.copy).fill(0);
			return { boolean: false, number: 0, object: 0, block: [] }[holds];
		});
	}

	list(type, items) {
		const block = this.memory(type, items.length);
		const { slots } = this.types[type];
		items.forEach((json, i) => {
			this.store(type, block, i * slots, this.take(type, json));
			// It moved here.
			if (isHidden(json)) this.objects.set(json.object, { type, block, index: i * slots });
		});
		return block;
	}

	/** A list, of which bytes are hexadecimal digits. */
	items(type, json) {
		if (typeof json !== "string") return json;
		if (!this.isByte(type)) throw new Error("digits for a list of no bytes");
		return [...bytesOf(json)];
	}

	// ---- Into the module

	take(type, json) {
		if (isHidden(json) && !this.isOption(this.types[type].is.enum)) {
			const it = this.objects.get(json.object);
			if (it === undefined) throw new Error(`no object ${json.object}`);
			const { reference } = this.types[type].is;
			return reference === undefined ? this.load(type, it.block, it.index) : [it.block, it.index];
		}
		const { is } = this.types[type];
		switch (is) {
			case "unit":
				return [];
			case "boolean":
				return [json];
			case "character":
				return [json.codePointAt(0)];
			case "single":
				view.setUint32(0, json);
				return [view.getFloat32(0)];
			case "double":
				view.setBigUint64(0, BigInt(json));
				return [view.getFloat64(0)];
			case "text":
			case "string": {
				const block = new TextEncoder().encode(json);
				return is === "text" ? [block, 0, block.length] : [block, 0, block.length, block.length];
			}
			case "object": {
				if (!this.foreign.has(json)) this.foreign.set(json, { number: json });
				return [this.foreign.get(json)];
			}
			case "hidden":
				// A float that isn't a NaN is of another crate.
				if (typeof json !== "number" || this.types[type].parts.length !== 1) throw new Error("a value whose fields nothing says");
				view.setUint32(0, json);
				return [view.getFloat32(0)];
		}
		const [[kind, of]] = Object.entries(is);
		switch (kind) {
			case "integer":
				return [of[0] > 32 ? wide(BigInt(json), ...of) : json];
			case "slice":
			case "vec": {
				const block = this.list(of, this.items(of, json));
				const count = json.length / (typeof json === "string" ? 2 : 1);
				return kind === "slice" ? [block, 0, count] : [block, 0, count, count];
			}
			case "array":
				return [this.list(of[0], this.items(of[0], json))];
			case "reference": {
				const block = this.memory(of, 1);
				this.store(of, block, 0, this.take(of, json));
				return [block, 0];
			}
			case "struct":
				return this.fields(this.empty(type), of, json);
			case "enum":
				return this.variant(type, of, json);
		}
		throw new Error(`no rule for ${kind}`);
	}

	fields(parts, members, json) {
		members.forEach(({ name, of, part }, i) => {
			let it;
			if (name !== null && isObject(json)) it = json[name];
			else if (members.length === 1) it = json;
			// A value that is made of bytes is a struct of them.
			else it = typeof json === "string" ? bytesOf(json)[i] : json[i];
			this.take(of, it).forEach((value, k) => {
				parts[part + k] = value;
			});
		});
		return parts;
	}

	variant(type, variants, json) {
		let name = typeof json === "string" ? json : Object.keys(json ?? {})[0];
		let payload = isObject(json) ? json[name] : undefined;
		if (this.isOption(variants)) {
			if (json === null) name = "None";
			else if (!(this.isNullable(variants[1][1][0].of) && isObject(json) && name === "Some")) [name, payload] = ["Some", json];
		}
		// One that is made of a number is the variant of that number.
		const number = typeof json === "number" && name === undefined ? json : variants.findIndex((it) => it[0] === name);
		if (!(number in variants)) throw new Error(`no variant ${name}`);
		const parts = this.empty(type);
		if (this.types[type].has_tag) parts[0] = number;
		return this.fields(parts, variants[number][1], payload);
	}

	isOption(variants) {
		return variants?.length === 2 && variants[0][0] === "None" && variants[1][0] === "Some";
	}

	/** Whether a line writes one of its values as `null`. */
	isNullable(type) {
		const { is } = this.types[type];
		return is === "unit" || (is.enum !== undefined && this.isOption(is.enum));
	}

	// ---- Out of the module

	/** What a line would have for it. `wanted` is what it has, which names an object. */
	show(type, parts, wanted, place) {
		const { is } = this.types[type];
		if (is.reference !== undefined) {
			const [block, index] = parts;
			return this.show(is.reference, this.load(is.reference, block, index), wanted, { block, index });
		}
		if (isHidden(wanted) && !this.isOption(is.enum)) {
			let { block, index } = place ?? { block: this.memory(type, 1), index: 0 };
			if (place === undefined) this.store(type, block, index, parts);
			this.objects.set(wanted.object, { type, block, index });
			return wanted;
		}
		switch (is) {
			case "unit":
				return null;
			case "boolean":
				if (typeof parts[0] !== "boolean") throw new Error(`${parts[0]} is no boolean`);
				return parts[0];
			case "character":
				return String.fromCodePoint(parts[0]);
			case "single":
				view.setFloat32(0, parts[0]);
				if (!Object.is(view.getFloat32(0), parts[0])) throw new Error(`${parts[0]} is no single`);
				return view.getUint32(0);
			case "double":
				view.setFloat64(0, parts[0]);
				return String(view.getBigUint64(0));
			case "text":
			case "string": {
				const [block, index] = parts;
				return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(Uint8Array.from(block.slice(index, index + Number(big(parts.at(-1))))));
			}
			case "object":
				if (this.foreign.get(parts[0]?.number) !== parts[0]) throw new Error("not the object that went in");
				return parts[0].number;
			case "hidden":
				throw new Error("a value whose fields nothing says");
		}
		const [[kind, of]] = Object.entries(is);
		switch (kind) {
			case "integer": {
				const [bits, signed] = of;
				const it = big(parts[0]);
				if (it !== (signed ? BigInt.asIntN(bits, it) : BigInt.asUintN(bits, it))) throw new Error(`${it} isn't of ${bits} bits`);
				return bits > 32 ? String(it) : Number(it);
			}
			case "slice":
			case "vec":
				return this.shown(of, parts[0], parts[1], Number(big(parts.at(-1))), wanted);
			case "array":
				return this.shown(of[0], parts[0], 0, of[1], wanted);
			case "struct": {
				// One that is made of its only field.
				const isMade = of.length === 1 && wanted !== undefined && !(isObject(wanted) && of[0].name in wanted);
				if (isMade) return this.member(of[0], parts, wanted);
				const values = of.map((it, i) => this.member(it, parts, wanted?.[it.name ?? i]));
				if (of.length > 0 && of.every((it) => it.name === null)) return values;
				return Object.fromEntries(of.map((it, i) => [it.name, values[i]]));
			}
			case "enum": {
				const number = this.types[type].has_tag ? parts[0] : 0;
				if (!(number in of)) throw new Error(`no variant ${number}`);
				const [name, members] = of[number];
				if (this.isOption(of)) {
					if (name === "None") return null;
					if (!this.isNullable(members[0].of)) return this.member(members[0], parts, wanted);
				}
				if (members.length === 0) return name;
				const inner = wanted?.[name];
				if (members.length === 1 && members[0].name === null) return { [name]: this.member(members[0], parts, inner) };
				const values = members.map((it, i) => this.member(it, parts, inner?.[it.name ?? i]));
				return { [name]: members[0].name === null ? values : Object.fromEntries(members.map((it, i) => [it.name, values[i]])) };
			}
		}
		throw new Error(`no rule for ${kind}`);
	}

	member({ of, part }, parts, wanted) {
		return this.show(of, parts.slice(part, part + this.types[of].parts.length), wanted);
	}

	shown(type, block, index, count, wanted) {
		if (this.isByte(type)) return digitsOf(block.slice(index, index + count));
		const { slots } = this.types[type];
		return Array.from({ length: count }, (_, i) => {
			const at = index + i * slots;
			return this.show(type, this.load(type, block, at), wanted?.[i], { block, index: at });
		});
	}
}
