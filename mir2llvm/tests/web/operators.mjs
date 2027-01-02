// Calls each function of a module that has one for each operator of each type, and compares it with `BigInt`. What doesn't fit has to trap.
import { describe } from "../shared.mjs";

const bitsOf = (type) => (/size$/.test(type) ? 32 : Number(type.slice(1)));
const isSigned = (type) => type.startsWith("i");
const first = (type) => (isSigned(type) ? -(1n << BigInt(bitsOf(type) - 1)) : 0n);
const last = (type) => (1n << BigInt(bitsOf(type) - (isSigned(type) ? 1 : 0))) - 1n;

/** The same numbers each time, from 0 to 2^128. */
function random(seed) {
	let state = BigInt(seed);
	const next = () => {
		state = BigInt.asUintN(64, state * 6364136223846793005n + 1442695040888963407n);
		return state >> 32n;
	};
	return () => (next() << 96n) | (next() << 64n) | (next() << 32n) | next();
}

/** The ends of a type, what is next to them and to each power of two of a width, and a few in between. */
function numbers(type, more) {
	const [low, high] = [first(type), last(type)];
	const all = [0n, 1n, 2n, 3n, 7n, low, low + 1n, high - 1n, high];
	for (const bits of [7n, 8n, 15n, 16n, 31n, 32n, 63n, 64n]) for (const by of [-1n, 0n, 1n]) all.push((1n << bits) + by, -(1n << bits) + by);
	for (let i = 0; i < 6; i++) all.push(more() >> BigInt(128 - bitsOf(type)), more() >> BigInt(128 - bitsOf(type) / 2));
	return [...new Set(all)].filter((it) => low <= it && it <= high);
}

const DOUBLES = [
	0, -0, 0.5, -0.5, -0.999999, -1, 1.5, 127.9, 128, -128.9, -129, 255.9, 256, 32767.9, 32768, -32768.9, -32769, 65535.9, 65536,
	2147483647.9, 2147483648, -2147483648.9, -2147483649, 4294967295.9, 4294967296, 2 ** 53, 9223372036854774784, 2 ** 63, -(2 ** 63),
	-9223372036854777856, 18446744073709549568, 2 ** 64, 1e300, -1e300, Infinity, -Infinity, NaN, 5e-324,
];

/** What an operator gives, or nothing if it has to trap. */
function wanted(op, type, [a, b], from) {
	const fits = (it) => (first(type) <= it && it <= last(type) ? it : undefined);
	switch (op) {
		case "add": return fits(a + b);
		case "sub": return fits(a - b);
		case "mul": return fits(a * b);
		case "div": return b === 0n ? undefined : fits(a / b);
		// It overflows just where the quotient does.
		case "rem": return b === 0n || fits(a / b) === undefined ? undefined : a % b;
		case "neg": return fits(-a);
		case "cast": return fits(a);
		case "whole": return Number.isFinite(a) ? fits(BigInt(Math.trunc(a))) : undefined;
		// Only the amount has to fit. The bits that go out are lost.
		case "shl": return b >= bitsOf(type) ? undefined : (isSigned(type) ? BigInt.asIntN : BigInt.asUintN)(bitsOf(type), a << b);
		case "shr": return b >= bitsOf(type) ? undefined : a >> b;
		default: throw new Error(`no operator ${op} from ${from}`);
	}
}

export async function operators({ folder }, host) {
	// The binding gives up on a module that trapped, so this calls the exports themselves.
	const wasm = await host.bytes(folder + "/index.wasm");
	const { instance } = await WebAssembly.instantiate(wasm);
	const { functions } = await describe(wasm);
	const { memory, allocate, ...own } = instance.exports;
	const [result, ...places] = [0, 1, 2].map(() => allocate(16, 16));
	const wide = (at) => new BigUint64Array(memory.buffer, at, 2);
	/** What a call takes for a number, whose 128 bits go by their address. */
	const given = (type, value, place) => {
		if (typeof value === "number") return value;
		if (bitsOf(type) < 64) return Number(value);
		if (bitsOf(type) === 64) return value;
		wide(place).set([BigInt.asUintN(64, value), BigInt.asUintN(64, value >> 64n)]);
		return place;
	};
	const got = (type, value) => {
		const bits = bitsOf(type);
		const whole = bits === 128 ? (wide(result)[1] << 64n) | wide(result)[0] : BigInt(value);
		return (isSigned(type) ? BigInt.asIntN : BigInt.asUintN)(bits, whole);
	};
	const more = random(20261227);
	const seen = { functions: functions.length, trapped: 0, gave: 0, wrong: [] };
	for (const { export: path } of functions) {
		host.goes();
		const [op, ...names] = path.split("::")[1].split("_");
		const type = names.at(-1);
		const from = names[0];
		const left = op === "whole" ? DOUBLES : numbers(from, more);
		const right = op.startsWith("sh") ? [0n, 1n, 7n, 8n, 15n, 16n, 31n, 32n, 33n, 63n, 64n, 65n, 127n, 128n, 256n, 0xffff_ffffn] :
			op === "neg" || op === "cast" || op === "whole" ? [undefined] : numbers(from, more);
		for (const a of left) {
			for (const b of right) {
				const want = wanted(op, type, [a, b], from);
				const all = [given(from, a, places[0])];
				if (b !== undefined) all.push(given(op.startsWith("sh") ? "u32" : from, b, places[1]));
				if (bitsOf(type) === 128) all.unshift(result);
				let is;
				try {
					is = got(type, own[path](...all));
					seen.gave++;
				} catch (error) {
					if (!(error instanceof WebAssembly.RuntimeError)) throw error;
					seen.trapped++;
				}
				if (is !== want && seen.wrong.length < 10) seen.wrong.push(`${path}(${a}, ${b}) gave ${is ?? "a trap"}, not ${want ?? "a trap"}`);
			}
		}
	}
	return seen;
}
