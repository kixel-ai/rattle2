// Times the kernels of AAC in the JavaScript engine that runs this, for `web.py`: `mir2js`'s TypeScript beside the WebAssembly of
// `mir2rs` and, for the parsers, of `mir2wasmgc`. It refuses to time anything that doesn't give the same bits as the others.

import { readFileSync } from "node:fs";

const [scriptPath, collectedPath, ...modulePaths] = process.argv.slice(2);
const js = await import(scriptPath);

/** Numbers of about the size that a decoder has. */
function floats(count, seed) {
	let state = seed;
	return Float32Array.from({ length: count }, () => {
		state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
		return (state / 2 ** 31 - 1) * 1000;
	});
}

const a = floats(2048, 1);
const b = floats(2048, 2);
let state = 3;
// A codeword comes as often as its length says. No escape is too long in these.
const bytes = Uint8Array.from({ length: 4096 }, () => {
	state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
	return state >>> 24;
});

/** The functions as TypeScript has them. A slice is an array, where it starts, and how long it is. */
function script() {
	const past = new Float32Array(1152);
	const c = new Float32Array(2048);
	const d = new Float32Array(2048);
	const lines = new Int16Array(1024);
	// As a decoder does, one for all frames.
	const scratch = js.Scratch_new();
	const qmf = js.QmfScratch_new();
	return {
		clear: () => past.fill(0),
		synthesize: (window) => (js.synthesize(a, 0, 1024, window, 0, 1, past, 0, 1024, c, 0, 1024, scratch, 0), c),
		analyze: (window) => (js.analyze(a, 0, 1024, a, 1024, 1024, window, 0, 1, c, 0, 1024, scratch, 0), c),
		split: () => (js.split(a, 0, 1024, past, 0, 288, c, 0, 1024, c, 1024, 1024, qmf, 0), c),
		join: () => (js.join(a, 0, 2048, b, 0, 2048, past, 0, 1152, d, 0, 2048, qmf, 0), d),
		interleave: () => (js.interleave(a, 0, 1024, a, 1024, 1024, c, 0, 2048), c),
		spectral: (book) => (js.spectral(bytes, 0, 4096, 0, book, lines, 0, 1024), lines),
	};
}

async function wasm(path) {
	const { instance } = await WebAssembly.instantiate(readFileSync(path));
	const own = instance.exports;
	const at = own.memory_at();
	const view = (kind, start, count) => new kind(own.memory.buffer, at + start, count);
	const [first, second, third] = [0, 1, 2].map((it) => view(Float32Array, 8192 * it, 2048));
	const past = view(Float32Array, 24576, 1152);
	const input = view(Uint8Array, 29184, 4096);
	const lines = view(Int16Array, 33280, 1024);
	first.set(a);
	input.set(bytes);
	// `join` alone reads what the others write.
	const kept = () => second.set(b);
	return {
		clear: () => past.fill(0),
		synthesize: (window) => (own.synthesize(window, 0, 1), second),
		analyze: (window) => (own.analyze(window, 0, 1), second),
		split: () => (own.split(), second),
		join: () => (kept(), own.join(), third),
		interleave: () => (own.interleave(), second),
		spectral: (book) => (own.spectral(4096, 0, book, 1024), lines),
	};
}

/** The parsers as `mir2wasmgc` has them, whose arrays are the engine's own. It refuses the filterbanks. */
async function collected(path) {
	const own = (await WebAssembly.instantiate(readFileSync(path))).instance.exports;
	const input = own.$new_u8(4096);
	bytes.forEach((it, at) => own.$set_u8(input, at, it));
	const lines = own.$new_i16(1024);
	return {
		clear: () => {},
		spectral: (book) => own.spectral(input, 4096, 0, book, lines, 1024),
		read: () => Int16Array.from({ length: 1024 }, (_, at) => own.$get_i16(lines, at)),
	};
}

const works = [
	["synthesize", 0, 1024],
	["synthesize", 2, 1024],
	["analyze", 0, 1024],
	["split", 0, 2048],
	["join", 0, 2048],
	["interleave", 0, 2048],
	["spectral", 1, 1024],
	["spectral", 3, 1024],
	["spectral", 5, 1024],
	["spectral", 7, 1024],
];

/** Nanoseconds a call: the least of many samples of about 2 ms, after half a second to compile it. */
function least(run) {
	let calls = 0;
	const start = performance.now();
	while (performance.now() - start < 500) {
		run();
		calls++;
	}
	const each = Math.max(1, Math.ceil(calls / 250));
	let found = Number.POSITIVE_INFINITY;
	for (let sample = 0; sample < 200; sample++) {
		const before = performance.now();
		for (let it = 0; it < each; it++) run();
		found = Math.min(found, performance.now() - before);
	}
	return (found / each) * 1e6;
}

const kinds = [script(), await collected(collectedPath), ...(await Promise.all(modulePaths.map(wasm)))];
const found = {};
for (const [name, argument, count] of works) {
	const answers = kinds.map((it) => {
		if (it[name] === undefined) return undefined;
		it.clear();
		// The second call has what the first left.
		it[name](argument);
		const given = it[name](argument);
		const answer = (it.read?.() ?? given).slice(0, count);
		return Buffer.from(answer.buffer, 0, answer.byteLength).toString("base64");
	});
	if (answers.some((it) => it !== undefined && it !== answers[0]) || !/[^A=]/.test(answers[0])) throw new Error(`${name} ${argument} differs`);
	found[`${name} ${argument}`] = kinds.map((it) => (it[name] === undefined ? null : least(() => it[name](argument))));
}
console.log(JSON.stringify(found));
