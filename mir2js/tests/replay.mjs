// Calls a crate's TypeScript as Rattle's interpreter called its MIR, and compares each answer.
//
//     replay.mjs MODULE CRATE [NAME=EXPORT ...]
//
// MODULE has the output and its `types.json`, and the package that it imports is beside it. CRATE has `mir/calls.txt`, a line for
// each call, and `mir/cases.txt`, whose answers of a function are in `mir/NAME.txt`. It prints how many of each it compared, which
// calls it had no export for, which had an object that one of those made or took, and which exports neither called. An EXPORT such
// as `msf.mjs` is a script beside this, which has a function of that NAME to call the exports. A page of `browser.mjs` calls
// `replay` with the same files.

import { Values, big, bytesOf, isHidden } from "./values.mjs";

/** `read` gives the text of a file in the crate's `mir`, or nothing if there is none. `rs` is the module's runtime. */
export async function replay(own, rs, { functions, types, drops }, read, cases) {
	const seen = { calls: 0, cases: 0, skipped: {}, lost: {} };
	const called = new Set(cases.map((it) => it.split("=")[1]));
	const wrong = [];
	const lines = async (name) => (await read(name))?.split("\n").slice(0, -1);

	const values = new Values(types, rs);
	const missing = new Set();
	const names = (json, found) => {
		if (json !== null && typeof json === "object") {
			if (typeof json.object === "string") found.push(json.object);
			else for (const it of Object.values(json)) names(it, found);
		}
		return found;
	};
	for (const line of (await lines("calls.txt")) ?? []) {
		const want = JSON.parse(line);
		const name = want.call ?? "drop";
		const it = functions.find((it) => it.call === name);
		const lacks = names(want.args ?? { object: want.drop }, []).some((it) => missing.has(it));
		const isRefused = it === undefined && want.call !== undefined;
		if (lacks || isRefused) {
			// Nothing here says which of its arguments it changes.
			for (const it of names([want.args, want.result, want.after], [])) missing.add(it);
			const which = isRefused ? seen.skipped : seen.lost;
			which[name] = (which[name] ?? 0) + 1;
			continue;
		}
		seen.calls++;
		called.add(it?.export);
		try {
			if (want.drop !== undefined) {
				const { type, block, index } = values.objects.get(want.drop);
				values.objects.delete(want.drop);
				own[drops[type]](block, index);
				continue;
			}
			const args = want.args.map((json, i) => values.take(it.parameters[i], json));
			const given = args.map((parts, i) => values.given(it.takes[i], parts));
			const result = values.received(it.result, it.gives, own[it.export](...given.flat()));
			const got = { call: name, args: want.args, result: values.show(it.result, result, want.result) };
			// The recorder says none if the result borrows from it.
			if (want.after !== undefined) got.after = it.changes.filter((i) => !isHidden(want.args[i])).map((i, k) => values.show(it.parameters[i], args[i], want.after[k]));
			if (JSON.stringify(got) !== JSON.stringify(want)) wrong.push(`got ${JSON.stringify(got)}\nfor ${line}`);
			const isLeft = given.some((all, i) => it.takes[i].some((piece, k) => piece.owned !== undefined && all[k] !== undefined && all[k].header.length > 0));
			if (isLeft) wrong.push(`a value that the function took is still there for ${line}`);
		} catch (error) {
			wrong.push(`${error.stack.split("\n").slice(0, 8).join("\n")}\nfor ${line}`);
		}
	}

	// Calls an export with what a line would have, and gives that too. An object is `{ object: NAME }` in both.
	const calling = (wanted, name, ...json) => {
		const it = functions.find((it) => it.call === name);
		if (it === undefined) throw new Error(`no export for ${name}`);
		called.add(it.export);
		const given = json.flatMap((json, i) => values.given(it.takes[i], values.take(it.parameters[i], json)));
		return values.show(it.result, values.received(it.result, it.gives, own[it.export](...given)), wanted);
	};
	const call = (...it) => calling(undefined, ...it);
	call.object = calling;
	for (const pair of cases) {
		const [name, export_] = pair.split("=");
		const script = export_.endsWith(".mjs") ? (await import(`./${export_}`)).scripts[name] : undefined;
		const [answers, inputs] = [await lines(`${name}.txt`), await lines("cases.txt")];
		if (inputs.length !== answers.length) throw new Error(`${name} has ${answers.length} answers for ${inputs.length} cases`);
		inputs.forEach((line, i) => {
			seen.cases++;
			const bytes = bytesOf(line);
			let got;
			try {
				got = String(script === undefined ? big(own[export_](bytes, 0, bytes.length)) : script(call, bytes));
			} catch (error) {
				got = error.stack.split("\n").slice(0, 8).join("\n");
			}
			if (got !== answers[i]) wrong.push(`${name} gave ${got}, not ${answers[i]}, for ${line}`);
		});
	}
	const uncalled = functions.filter((it) => !called.has(it.export) && !(it.call in seen.lost)).map((it) => it.call);
	return { ...seen, uncalled, wrong: wrong.length, first: wrong.slice(0, 5) };
}

// A page has neither.
if (globalThis.process !== undefined && process.argv[1] === import.meta.filename) {
	const fs = await import("node:fs");
	const path = await import("node:path");
	const [module, crate, ...cases] = process.argv.slice(2);
	const [own, rs] = await Promise.all(["index.ts", "../js_std/rs.ts"].map((it) => import(path.resolve(module, it))));
	const types = JSON.parse(fs.readFileSync(path.join(module, "types.json"), "utf8"));
	const read = (name) => {
		const file = path.join(crate, "mir", name);
		return fs.existsSync(file) ? fs.readFileSync(file, "utf8") : undefined;
	};
	const { first, ...seen } = await replay(own, rs, types, read, cases);
	for (const it of first) console.error(it);
	console.log(JSON.stringify(seen));
	process.exitCode = seen.wrong > 0 ? 1 : 0;
}
