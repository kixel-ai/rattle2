// Differentially checks recorded QMux scalar calls against moq/js.
// Endpoint scripts remain in Rust parity because moq/js has no endpoint oracle.

import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const [recording, folder] = process.argv.slice(2);
if (!recording || !folder) throw new Error("qmux.ts CALLS MOQ_JS");
const { VarInt } = await import(resolve(folder, "qmux/src/varint.ts"));
let checked = 0;
const objects = new Map<string, bigint>();
for (const line of readFileSync(recording, "utf8").trimEnd().split("\n")) {
	const row = JSON.parse(line);
	if (row.call === "VarInt::from_u32") {
		objects.set(row.result.object, VarInt.from(row.args[0]).value);
		checked++;
	} else if (row.call === "VarInt::get") {
		const wanted = objects.get(row.args[0].object);
		if (wanted !== undefined) {
			if (wanted.toString() !== row.result) throw new Error(`VarInt::get differs for ${line}`);
			checked++;
		}
	} else if (row.call === "VarInt::new") {
		const value = BigInt(row.args[0]);
		const succeeds = value >= 0n && value <= VarInt.MAX;
		if (succeeds !== (row.result !== null)) throw new Error(`VarInt::new differs for ${line}`);
		if (succeeds) objects.set(row.result.object, value);
		checked++;
	}
}
if (checked < 2) throw new Error("recording has no scalar QMux calls");
console.log(`qmux/js agrees on ${checked} scalar calls`);
