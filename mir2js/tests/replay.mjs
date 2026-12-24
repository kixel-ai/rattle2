// Calls a crate's TypeScript as Rattle's interpreter called its MIR, and compares each answer.
//
//     replay.mjs MODULE CRATE [NAME=EXPORT ...]
//
// MODULE has the output and its `types.json`. CRATE has `mir/calls.txt`, a line for each call, and `mir/cases.txt`, whose
// answers of a function are in `mir/NAME.txt`. It prints how many of each it compared and which calls it had no export for.

import fs from "node:fs";
import path from "node:path";
import { Values, big, isHidden, results } from "./values.mjs";

const [module, crate, ...cases] = process.argv.slice(2);
const own = await import(path.resolve(module, "index.ts"));
const { functions, types, drops } = JSON.parse(fs.readFileSync(path.join(module, "types.json"), "utf8"));
const lines = (name) => fs.readFileSync(path.join(crate, "mir", name), "utf8").split("\n").slice(0, -1);
const seen = { calls: 0, cases: 0, skipped: {} };
const wrong = [];

if (fs.existsSync(path.join(crate, "mir/calls.txt"))) {
	const values = new Values(types);
	const missing = new Set();
	const names = (json, found) => {
		if (json !== null && typeof json === "object") {
			if (typeof json.object === "string") found.push(json.object);
			else for (const it of Object.values(json)) names(it, found);
		}
		return found;
	};
	for (const line of lines("calls.txt")) {
		const want = JSON.parse(line);
		const name = want.call ?? "drop";
		const it = functions.find((it) => it.call === name);
		const lacks = names(want.args ?? { object: want.drop }, []).some((it) => missing.has(it));
		if (lacks || (it === undefined && want.call !== undefined)) {
			for (const it of names([want.result, want.after], [])) missing.add(it);
			seen.skipped[name] = (seen.skipped[name] ?? 0) + 1;
			continue;
		}
		seen.calls++;
		try {
			if (want.drop !== undefined) {
				const { type, block, index } = values.objects.get(want.drop);
				values.objects.delete(want.drop);
				own[drops[type]](block, index);
				continue;
			}
			const args = want.args.map((json, i) => values.take(it.parameters[i], json));
			const result = results(types[it.result], own[it.export](...args.flat()));
			const got = { call: name, args: want.args, result: values.show(it.result, result, want.result) };
			// The recorder says none if the result borrows from it.
			if (want.after !== undefined) got.after = it.changes.filter((i) => !isHidden(want.args[i])).map((i, k) => values.show(it.parameters[i], args[i], want.after[k]));
			if (JSON.stringify(got) !== JSON.stringify(want)) wrong.push(`got ${JSON.stringify(got)}\nfor ${line}`);
		} catch (error) {
			wrong.push(`${error.stack.split("\n").slice(0, 8).join("\n")}\nfor ${line}`);
		}
	}
}

for (const pair of cases) {
	const [name, export_] = pair.split("=");
	const answers = lines(`${name}.txt`);
	const inputs = lines("cases.txt");
	if (inputs.length !== answers.length) throw new Error(`${name} has ${answers.length} answers for ${inputs.length} cases`);
	inputs.forEach((line, i) => {
		seen.cases++;
		const bytes = Uint8Array.from(Buffer.from(line, "hex"));
		let got;
		try {
			got = String(big(own[export_](bytes, 0, bytes.length)));
		} catch (error) {
			got = error.stack.split("\n").slice(0, 8).join("\n");
		}
		if (got !== answers[i]) wrong.push(`${name} gave ${got}, not ${answers[i]}, for ${line}`);
	});
}

for (const it of wrong.slice(0, 5)) console.error(it);
console.log(JSON.stringify({ ...seen, wrong: wrong.length }));
process.exitCode = wrong.length > 0 ? 1 : 0;
