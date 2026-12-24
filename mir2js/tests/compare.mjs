// Calls the functions of a module as Rust did, and compares each result.
//
//     compare.mjs MODULE ANSWERS
//
// Each line of ANSWERS has a function's name, its arguments, and what it gave, as `type:value`. A float is its bits.
// The address of a byte is `at:DIGITS:INDEX`, in a `Buffer`, whose own `slice` copies nothing, and a result of `bytes:DIGITS` is what is there after the call.

import fs from "node:fs";
import path from "node:path";
import { big, wide } from "./values.mjs";

const [module, answers] = process.argv.slice(2);
const own = await import(path.resolve(module, "index.ts"));
const view = new DataView(new ArrayBuffer(8));

function read(text) {
	const [type, value, index] = text.split(":");
	if (type === "bool") return value === "true";
	if (value === "nan") return NaN;
	if (type === "bytes") return value;
	if (type === "at") return [Buffer.from(value, "hex"), Number(index)];
	const it = BigInt(value);
	view.setBigUint64(0, BigInt.asUintN(64, it));
	if (type === "f32") return view.getFloat32(4);
	if (type === "f64") return view.getFloat64(0);
	const bits = type.endsWith("size") ? 64 : Number(type.slice(1));
	return wide(it, bits, type[0] === "i");
}

function isSame(a, b) {
	return typeof a === "object" || typeof b === "object" ? big(a) === big(b) : Object.is(a, b);
}

let count = 0;
const wrong = [];
for (const line of fs.readFileSync(answers, "utf8").split("\n").slice(0, -1)) {
	const [name, ...values] = line.split(" ");
	const last = values.pop();
	const want = read(last);
	let got;
	try {
		const args = values.map(read);
		got = own[name](...args.flat());
		if (last.startsWith("bytes:")) got = Buffer.from(args[0][0]).toString("hex");
		if (isSame(got, want)) count++;
		else wrong.push(`${line}: ${JSON.stringify(got)}`);
	} catch (error) {
		wrong.push(`${line}: ${error.stack}`);
	}
}
if (wrong.length > 0) {
	console.error(wrong.slice(0, 30).join("\n"));
	console.error(`${wrong.length} of ${wrong.length + count} are wrong`);
	process.exitCode = 1;
}
console.log(count);
