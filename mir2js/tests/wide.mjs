// Compares each operator that the runtime has for 64 and 128 bits with `BigInt`, on every pair of numbers where a limb, a
// plain number or the type ends.
//
//     wide.mjs FOLDER
//
// FOLDER has the runtime. It prints how many results it compared.

import path from "node:path";
import { big, wide } from "./values.mjs";

const rs = await import(path.resolve(process.argv[2], "rs.ts"));
let count = 0;
const wrong = [];

function same(name, inputs, got, want) {
	count++;
	const it = typeof got === "boolean" ? got : big(got);
	if (it !== want) wrong.push(`${name}(${inputs.join(", ")}) is ${it}, not ${want}`);
}

for (const [ty, bits, signed] of [["u64", 64, false], ["i64", 64, true], ["u128", 128, false], ["i128", 128, true]]) {
	const wrap = (it) => (signed ? BigInt.asIntN(bits, it) : BigInt.asUintN(bits, it));
	const [least, greatest] = signed ? [-(1n << BigInt(bits - 1)), (1n << BigInt(bits - 1)) - 1n] : [0n, (1n << BigInt(bits)) - 1n];
	const clamp = (it) => (it < least ? least : it > greatest ? greatest : it);
	const all = new Set([3n, 10n, 1000000007n, least, greatest, greatest / 3n]);
	for (const power of [0, 16, 31, 32, 33, 52, 53, 54, 63, 64, 65, 96, 107, 127]) {
		for (const more of [-1n, 0n, 1n]) for (const sign of [1n, -1n]) all.add(wrap(sign * ((1n << BigInt(power)) + more)));
	}
	const numbers = [...all].map((it) => [it, wide(it, bits, signed)]);

	const binary = {
		Add: (a, b) => a + b,
		Sub: (a, b) => a - b,
		Mul: (a, b) => a * b,
		Div: (a, b) => (b === 0n ? undefined : a / b),
		Rem: (a, b) => (b === 0n ? undefined : a % b),
		And: (a, b) => a & b,
		Or: (a, b) => a | b,
		Xor: (a, b) => a ^ b,
	};
	for (const [a, x] of numbers) {
		for (const [b, y] of numbers) {
			for (const [op, exact] of Object.entries(binary)) {
				const want = exact(a, b);
				if (want === undefined) continue;
				const fits = want === wrap(want);
				if (fits) same(ty + op, [a, b], rs[ty + op](x, y), want);
				for (const [mode, of] of [["Wrapping", wrap], ["Saturating", clamp]]) {
					const name = ty + mode + op;
					if (name in rs) same(name, [a, b], rs[name](x, y), of(want));
				}
				const name = `${ty}${op}Overflows`;
				if (name in rs) same(name, [a, b], rs[name](x, y), !fits);
			}
			same("lt", [a, b], rs.lt(x, y), a < b);
			same("le", [a, b], rs.le(x, y), a <= b);
			same("eq", [a, b], rs.eq(x, y), a === b);
			same("compare", [a, b], rs.compare(x, y), a < b ? -1n : a > b ? 1n : 0n);
			same("min", [a, b], rs.min(x, y), a < b ? a : b);
			same("max", [a, b], rs.max(x, y), a > b ? a : b);
		}
		const digits = BigInt.asUintN(bits, a).toString(2).padStart(bits, "0");
		const ends = (text) => BigInt(text.indexOf("1") < 0 ? bits : text.indexOf("1"));
		const back = [...digits].reverse().join("");
		const number = (text) => wrap(BigInt(`0b${text}`));
		same(`${ty}Not`, [a], rs[`${ty}Not`](x), ~a === wrap(~a) ? ~a : wrap(~a));
		same(`leadingZeros${bits}`, [a], rs[`leadingZeros${bits}`](x), ends(digits));
		same(`trailingZeros${bits}`, [a], rs[`trailingZeros${bits}`](x), ends(back));
		same(`countOnes${bits}`, [a], rs[`countOnes${bits}`](x), BigInt(digits.replaceAll("0", "").length));
		same(`swapBytes${bits}`, [a], rs[`swapBytes${bits}`](x, signed), number(digits.match(/.{8}/g).reverse().join("")));
		same(`reverseBits${bits}`, [a], rs[`reverseBits${bits}`](x, signed), number(back));
		for (let by = 0; by < bits; by++) {
			same(`${ty}Shl`, [a, by], rs[`${ty}Shl`](x, by), wrap(a << BigInt(by)));
			same(`${ty}Shr`, [a, by], rs[`${ty}Shr`](x, by), a >> BigInt(by));
			same(`rotateLeft${bits}`, [a, by], rs[`rotateLeft${bits}`](x, by, signed), number(digits.slice(by) + digits.slice(0, by)));
			same(`rotateRight${bits}`, [a, by], rs[`rotateRight${bits}`](x, by, signed), number(digits.slice(bits - by) + digits.slice(0, bits - by)));
		}
	}
}
// No block has more slots, and the translator counts on it.
for (const [it, fits] of [[0, true], [2 ** 48, true], [2 ** 48 + 1, false], [wide(1n << 60n, 64, false), false]]) {
	let got = false;
	try {
		got = rs.length(it) === it;
	} catch {}
	same("length", [it], got, fits);
}
for (const it of wrong.slice(0, 20)) console.error(it);
if (wrong.length > 0) process.exitCode = 1;
console.log(count);
