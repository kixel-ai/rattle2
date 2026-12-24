// bench.mjs PROGRAM NAME=MODULE...
//
// Prints how many nanoseconds this engine takes for a call of each export, by module, as JSON. NAME is `mir2js`, `wasm` or
// `moq`. The modules take turns, and each number is the least of a few samples, since whatever else the host does only adds
// to one. All have to give the same.

import { readFileSync } from "node:fs";
import path from "node:path";

const [program, ...named] = process.argv.slice(2);
const SAMPLES = 12;
const SAMPLE_MS = 4;

const plain = (it) => (typeof it === "object" ? (BigInt(it.hi) << 32n) + BigInt(it.lo) : BigInt(it));

async function load(file) {
	if (!file.endsWith(".wasm")) return import(path.resolve(file));
	const module = new WebAssembly.Module(readFileSync(file));
	// Rust's standard library asks for WASI, which nothing here calls.
	const imports = {};
	for (const { module: from, name } of WebAssembly.Module.imports(module)) {
		(imports[from] ??= {})[name] = () => {
			throw new Error(`${name} was called`);
		};
	}
	return new WebAssembly.Instance(module, imports).exports;
}

// Each gives a function for each export that makes one call, and what it gives for all inputs.
const workloads = {
	varint(kind, own) {
		// QUIC's forms of 1, 2, 4 and 8 bytes, and then the numbers that these say, the lowest byte first.
		const read = [
			[0, 0x25, 1, 2, 3, 4, 5, 6, 7, 8],
			[0, 0x7b, 0xbd, 2, 3, 4, 5, 6, 7, 8],
			[0, 0x9d, 0x7f, 0x3e, 0x7d, 4, 5, 6, 7, 8],
			[0, 0xc2, 0x19, 0x7c, 0x5e, 0xff, 0x14, 0xe8, 0x8c, 8],
		];
		const sized = [
			[0, 0x25, 0, 0, 0, 0, 0, 0, 0, 0],
			[0, 0xbd, 0x3b, 0, 0, 0, 0, 0, 0, 0],
			[0, 0x7d, 0x3e, 0x7f, 0x1d, 0, 0, 0, 0, 0],
			[0, 0x8c, 0xe8, 0x14, 0xff, 0x5e, 0x7c, 0x19, 0x02, 0],
		];
		const inputs = (cases) => {
			if (kind !== "wasm") return cases.map((it) => Uint8Array.from(it));
			const at = own.memory.grow(1) * 0x10000;
			cases.forEach((it, i) => new Uint8Array(own.memory.buffer).set(it, at + 16 * i));
			return cases.map((_, i) => at + 16 * i);
		};
		return ["value", "rest", "size", "written"].filter((name) => name in own).map((name) => {
			const all = inputs(name === "value" || name === "rest" ? read : sized);
			const call = own[name];
			const one = { mir2js: (it) => call(it, 0, 10), wasm: (it) => call(it, 10), moq: (it) => call(it) }[kind];
			let next = 0;
			let last;
			return { name, call: () => (last = one(all[next++ & 3])), last: () => last, gives: () => all.map((it) => String(BigInt.asUintN(64, plain(one(it))))) };
		});
	},
	comb(kind, own) {
		const [start, n] = [1024, 960];
		const weights = Float32Array.from({ length: 120 }, (_, it) => (it + 1) / 121);
		const fill = (samples) => samples.forEach((_, it) => (samples[it] = Math.sin(it) / 2));
		let samples = new Float32Array(start + n);
		let call;
		if (kind === "wasm") {
			const at = own.memory.grow(1) * 0x10000;
			samples = new Float32Array(own.memory.buffer, at, start + n);
			new Float32Array(own.memory.buffer, at + 4 * samples.length, 120).set(weights);
			call = () => own.run(at, at + 4 * samples.length, start, n);
		} else {
			call = () => {
				const old = own.filter(100, 0.5, 0);
				const next = own.filter(150, 0.25, 1);
				const made = own.comb(...own.fade(...old, ...next, 1, weights, 0, 120), start, n);
				if (made[0] !== 1) throw new Error("no comb");
				return own.filter_in_place(samples, 0, start + n, ...made.slice(1)) === 0 ? 1 : 0;
			};
		}
		const gives = () => {
			fill(samples);
			return [call(), ...new Uint32Array(samples.buffer, samples.byteOffset, samples.length)].map(String);
		};
		return [{ name: "filter_in_place", call, last: () => samples[0], gives }];
	},
};

const spin = (call, count) => {
	const start = performance.now();
	for (let it = 0; it < count; it++) call();
	return performance.now() - start;
};

const kinds = [];
for (const it of named) {
	const [kind, file] = it.split("=");
	kinds.push([kind, workloads[program](kind, await load(file))]);
}
const found = {};
for (const { name } of kinds[0][1]) {
	const runs = kinds.map(([kind, all]) => ({ kind, ...all.find((it) => it.name === name) })).filter((it) => it.call);
	const given = new Set(runs.map((it) => it.gives().join()));
	if (given.size !== 1) throw new Error(`${name} doesn't give the same in each: ${[...given].map((it) => it.slice(0, 200)).join(" or ")}`);
	const counts = runs.map(({ call }) => {
		// Until the engine has compiled it as well as it does.
		let count = 1;
		while (spin(call, count) < SAMPLE_MS * 5) count *= 2;
		return Math.max(1, Math.ceil(count / 5));
	});
	const best = runs.map(() => Infinity);
	for (let sample = 0; sample < SAMPLES; sample++) {
		runs.forEach(({ call }, it) => (best[it] = Math.min(best[it], (spin(call, counts[it]) / counts[it]) * 1e6)));
	}
	runs.forEach((it) => it.last());
	found[name] = Object.fromEntries(runs.map(({ kind }, it) => [kind, best[it]]));
}
console.log(JSON.stringify(found));
