// run.mjs bench.mjs JSON
//
// Times what `run.py` made in this engine. JSON is `{ glue, crates, micro, packages }`: where the glue is, for each crate the
// module of each kind, the folder with its cases and their functions, the module of micro.wat, and the folders of whole packages. The
// modules of a crate take turns, and each number is the least of a few samples, since whatever else the host does only adds to one.
// All have to give the same.

import { Lender, ROOM, named } from "./glue.mjs";

import { Values } from "../tests/replay.mjs";

const SAMPLES = 7;
const SAMPLE_MS = 4;
const LENGTHS = [10, 200, 3800, 65536];

const plain = (it) => BigInt.asUintN(64, BigInt(it));

const spin = (call, count) => {
	const start = performance.now();
	for (let it = 0; it < count; it++) call();
	return performance.now() - start;
};

/** The nanoseconds of a call of each, which take turns. */
export function timed(runs) {
	const counts = {};
	for (const [name, call] of Object.entries(runs)) {
		// Until the engine has compiled it as well as it does.
		let count = 1;
		while (spin(call, count) < SAMPLE_MS * 5) count *= 2;
		counts[name] = Math.max(1, Math.ceil(count / 5));
	}
	const best = {};
	for (let sample = 0; sample < SAMPLES; sample++) {
		for (const [name, call] of Object.entries(runs)) {
			const it = (spin(call, counts[name]) / counts[name]) * 1e6;
			best[name] = Math.min(best[name] ?? Infinity, it);
		}
	}
	return best;
}

/** A module of one kind, and how to call a function of it with bytes that JavaScript has. */
async function opened(kind, file, host, Lender) {
	if (kind === "moq/js") {
		const own = await host.load(file);
		return { own, call: (name, bytes) => own[name](bytes) };
	}
	const module = await WebAssembly.compile(await host.bytes(file));
	// Rust's standard library asks for WASI, which nothing here calls.
	const imports = {};
	for (const { module: from, name } of WebAssembly.Module.imports(module)) {
		(imports[from] ??= {})[name] = () => {
			throw new Error(`${name} was called`);
		};
	}
	let own = (await WebAssembly.instantiate(module, imports)).exports;
	if (own.allocate !== undefined) own = named(own, ROOM);
	// Rust's allocator has no page that it didn't ask for itself.
	const heap = own.heap ?? { value: own.memory.grow(2) * 0x10000 };
	const lender = new Lender({ memory: own.memory, heap });
	const call = (name, bytes) => {
		const it = own[name](lender.lend(bytes), bytes.length);
		lender.end();
		return it;
	};
	return { own, lend: (bytes) => lender.lend(bytes), call };
}

async function varint(all) {
	// QUIC's forms of 1, 2, 4 and 8 bytes, and then the numbers that these say, the lowest byte first.
	const read = ["0025010203040506070800", "007bbd0203040506070800", "009d7f3e7d040506070800", "00c2197c5eff14e88c0800"];
	const sized = ["0025000000000000000000", "00bd3b0000000000000000", "007d3e7f1d000000000000", "008ce814ff5e7c19020000"];
	const found = {};
	for (const name of ["value", "rest", "size", "written"]) {
		const texts = name === "value" || name === "rest" ? read : sized;
		const inputs = texts.map((it) => Uint8Array.from(it.match(/../g).slice(0, 10), (it) => Number.parseInt(it, 16)));
		const [there, given] = [{}, {}];
		for (const [kind, { own, lend, call }] of Object.entries(all)) {
			if (kind === "moq/js" && name === "written") continue;
			let next = 0;
			given[kind] = () => call(name, inputs[next++ & 3]);
			if (lend === undefined) {
				there[kind] = given[kind];
				continue;
			}
			const places = inputs.map(lend);
			there[kind] = () => own[name](places[next++ & 3], 10);
		}
		same(name, Object.values(given).map((call) => inputs.map(() => plain(call()))));
		found[name] = { there: timed(there), given: timed(given) };
	}
	return found;
}

function same(name, all) {
	const texts = new Set(all.map((it) => it.join()));
	if (texts.size !== 1) throw new Error(`${name} gives ${[...texts].map((it) => it.slice(0, 200)).join(" or ")}`);
}

const COUNT = 960;

/** Filters 960 samples in place, each from five. */
async function fir(all) {
	const weights = Float32Array.of(0.0625, 0.25, 0.375, 0.25, 0.0625);
	const length = COUNT + weights.length - 1;
	const fill = (samples) => samples.forEach((_, it) => (samples[it] = Math.sin(it) / 2));
	const [runs, checks] = [{}, []];
	for (const [kind, { own }] of Object.entries(all)) {
		const isRust = own.run !== undefined;
		const at = isRust ? own.memory.grow(1) * 0x10000 : own.allocate(4 * (length + weights.length), 4);
		const from = at + 4 * length;
		if (isRust) {
			runs[kind] = () => own.run(at, from, COUNT);
		} else {
			// Results go to the address that comes first. A `Fir` has 16 bytes, and an `Option<Weights>` is a slice.
			const [it, lent, result] = [16, 8, 1].map((size) => own.allocate(size, 4));
			new Uint32Array(own.memory.buffer, lent, 2).set([from, weights.length]);
			own.fir(it, lent, 0.5, COUNT);
			runs[kind] = () => own.filter_in_place(result, at, length, it);
		}
		// After all that may grow the memory.
		const samples = new Float32Array(own.memory.buffer, at, length);
		new Float32Array(own.memory.buffer, from, weights.length).set(weights);
		checks.push(() => {
			fill(samples);
			runs[kind]();
			return Array.from(samples);
		});
	}
	// By hand, so that modules which all do nothing don't agree.
	const wanted = new Float32Array(length);
	fill(wanted);
	const taps = weights.map((it) => it * 0.5);
	const sum = (at) => taps.reduce((sum, tap, it) => Math.fround(sum + Math.fround(tap * wanted[at + it])), -0);
	for (let at = 0; at < COUNT; at++) wanted[at] = sum(at);
	same("filter_in_place", [Array.from(wanted), ...checks.map((it) => it())]);
	return { filter_in_place: { there: timed(runs) } };
}

/** Gives each function its cases, of which each call copies the bytes that it lends. Those for the clock are each fifth one. */
async function cases(all, host, { mir, functions }) {
	const rows = (await host.text(`${mir}/cases.txt`)).split("\n").map((it) => it.split(" "));
	const found = {};
	for (const name of functions) {
		const own = rows.filter((it) => it[0] === name);
		if (!own.length) throw new Error("no cases for " + name);
		const inputs = own.map((it) => Uint8Array.from(it[1].match(/../g) ?? [], (it) => Number.parseInt(it, 16)));
		const some = inputs.filter((_, it) => it % 5 === 0);
		const runs = {};
		for (const [kind, { call }] of Object.entries(all)) {
			runs[kind] = () => {
				for (let it = 0; it < some.length; it++) call(name, some[it]);
			};
		}
		const answers = own.map((it) => it[2]);
		for (const [kind, { call }] of Object.entries(all)) {
			same(`${name} of ${kind}`, [answers, inputs.map((it) => plain(call(name, it)))]);
		}
		found[name] = { given: timed(runs) };
	}
	return found;
}

async function micro(file, host, Lender) {
	const own = (await WebAssembly.instantiate(await host.bytes(file))).instance.exports;
	const lender = new Lender(own);
	const found = { copies: {} };
	for (const length of LENGTHS) {
		const bytes = Uint8Array.from({ length }, (_, it) => it);
		const array = own.copy_in(lender.lend(bytes), length);
		lender.end();
		found.copies[length] = timed({
			"in, linear": () => {
				lender.lend(bytes);
				lender.end();
			},
			"in, one by one": () => {
				const it = own.new(length);
				for (let at = 0; at < length; at++) own.set(it, at, bytes[at]);
			},
			"in, through linear": () => {
				own.copy_in(lender.lend(bytes), length);
				lender.end();
			},
			"out, linear": () => new Uint8Array(own.memory.buffer).slice(1024, 1024 + length),
			"out, one by one": () => {
				const it = new Uint8Array(length);
				for (let at = 0; at < length; at++) it[at] = own.get(array, at);
			},
			"out, through linear": () => {
				own.copy_out(array, 1024, length);
				return new Uint8Array(own.memory.buffer).slice(1024, 1024 + length);
			},
			"array.copy": () => own.array_copy(1000, length),
			"memory.copy": () => own.memory_copy(1000, length),
		});
		for (const it of ["array.copy", "memory.copy"]) found.copies[length][it] /= 1000;
	}
	const reads = timed({ checked: () => own.casts(100_000), known: () => own.no_casts(100_000) });
	found.casts = { checked: reads.checked / 1e5, known: reads.known / 1e5 };
	return found;
}

const STEPS = ["fill", "find", "forth", "near", "remove", "drain"];

/** A map of 1000 keys from its start to its end, by the nanoseconds for a key. */
async function collections(all, host, files) {
	const count = 1000;
	const args = (step) => ({ forth: [], drain: [count] })[step] ?? [1, count];
	const found = {};
	for (const name of ["Numbers", "Pairs", "Names"]) {
		const makes = {};
		for (const [kind, { own }] of Object.entries(all)) {
			if (own.allocate !== undefined) {
				// More than the largest of these maps has.
				const at = own.allocate(64, 8);
				const path = `collections::maps::impl-${name}::`;
				makes[kind] = () => {
					own[`${path}new`](at);
					return (step) => own[path + step](at, ...args(step));
				};
				continue;
			}
			const description = JSON.parse(await host.text(`${files[kind]}.json`));
			const values = new Values(own, description);
			const { result } = description.functions.find((it) => it.export === `${name}_new`);
			const { parameters } = description.functions.find((it) => it.export === `${name}_fill`);
			const memory = description.memories[description.types[parameters[0].of].reference];
			if (memory.of !== result) throw new Error("a map is of two types");
			makes[kind] = () => {
				const pointer = values.allocate(memory, 1);
				values.store(memory, pointer, 0, values.call(`${name}_new`));
				return (step) => own[`${name}_${step}`](...pointer, ...args(step));
			};
		}
		const run = (make) => () => {
			const step = make();
			return STEPS.map(step);
		};
		const runs = Object.fromEntries(Object.entries(makes).map(([kind, make]) => [kind, run(make)]));
		// Without a sign, which WebAssembly's have.
		same(name, Object.values(runs).map((it) => it().map((it) => it >>> 0)));
		const times = timed(runs);
		for (const kind in times) times[kind] /= count * STEPS.length;
		found[name] = { there: times };
	}
	return found;
}

/** Each request goes through a whole package as a program would call it, and leaves nothing behind. */
const REQUESTS = {
	"claims of a token": ({ moq_auth, types }) => {
		const { String: text, Vec_String: Vec, Result_unit_moq_auth_decide_Refused: Result } = types;
		const list = (...all) => Vec.make(all.map((it) => text.make(it)));
		const claims = moq_auth.Claims.make({ root: text.make("demo"), publish: list("camera/front", "screen"), subscribe: list("") });
		return Result.split(moq_auth.Claims.validate(claims)).tag;
	},
	"read a GROUP": ({ moq_coding, moq_lite, moq_wire, types, made }) => {
		const result = moq_wire.read(moq_coding.Version.make("Lite07", {}), moq_wire.Kind.make("Group", {}), made);
		const { fields } = types.Result_moq_wire_messages_Read_moq_wire_messages_ReadError.split(result);
		const { message } = moq_wire.Read.split(fields._0).fields;
		const { subscribe, key, frame_start } = moq_lite.Group.split(moq_wire.Message.split(message).fields._0).fields;
		return `${subscribe} ${key} ${frame_start}`;
	},
};

/** The nanoseconds of each request by each package, whose handles go one by one or, with `arena`, all at once. */
async function requests(packages, host) {
	const found = {};
	for (const [name, crate, answer] of [["claims of a token", "moq_auth", "Ok"], ["read a GROUP", "moq_wire", "7 900 3"]]) {
		const runs = {};
		for (const [kind, folder] of Object.entries(packages[crate])) {
			const { instantiate } = await host.load(folder + "/index.mjs");
			const open = async () => {
				const own = await instantiate(await host.bytes(folder + "/index.wasm"), await host.text(folder + "/index.json"));
				if (crate !== "moq_wire") return own;
				const made = own.reserve(5);
				made.write(Uint8Array.of(4, 7, 0x83, 0x84, 3));
				return { ...own, made };
			};
			const own = await open();
			runs[kind] = () => REQUESTS[name](own);
			if (own.arena === undefined) continue;
			const other = await open();
			runs[`${kind}, arena`] = () => other.arena(() => REQUESTS[name](other));
		}
		same(name, [[answer], ...Object.values(runs).map((it) => [it()])]);
		found[name] = timed(runs);
	}
	return found;
}

export async function main([json], host) {
	const { glue, crates, micro: file, packages } = JSON.parse(json);
	const { Lender } = await host.load(glue);
	const found = { micro: await micro(file, host, Lender), requests: await requests(packages, host) };
	for (const [name, { files, ...rest }] of Object.entries(crates)) {
		const all = {};
		for (const [kind, file] of Object.entries(files)) all[kind] = await opened(kind, file, host, Lender);
		const run = { varint, fir, collections }[name];
		found[name] = run === undefined ? await cases(all, host, rest) : await run(all, host, files);
	}
	return found;
}
