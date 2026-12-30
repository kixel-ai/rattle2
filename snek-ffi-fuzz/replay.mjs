// replay.mjs node|web PACKAGE CALLS
//
// Makes the calls of a case through the package that `snek ffi` or `snek js` wrote, as the tests of recorded calls do. Between them are
// those that have to be refused: `../snek-ffi/examples/replay/walk.rs` says why each may be.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { described } from "../snek-ffi/javascript/replay.mjs";
import { replay } from "../mir2llvm/tests/replay.mjs";
import { Web } from "../mir2llvm/tests/shared.mjs";

const [kind, folder, file] = process.argv.slice(2);
const module = await import(pathToFileURL(`${folder}/index.mjs`));
const json = readFileSync(`${folder}/index.json`, "utf8");
const table = JSON.parse(json);
const api = kind === "node" ? await module.load() : await module.instantiate(readFileSync(`${folder}/index.wasm`), json);

// What the error of each has to say, so that a call refused for another reason is a failure.
const WHY = {
	moved: "moved handle",
	freed: "moved handle",
	borrowed: kind === "node" ? "is a handle that is borrowed" : "object is also borrowed",
	outlived: "expired borrow",
	null: "foreign or moved handle",
	tag: "wrong variant or arity",
};

const description = kind === "node" ? described(table) : table;
const values = new Web(api, description);
const objects = values.objects;
const functions = new Map(description.functions.map((it) => [it.call, it]));

function refused({ misuse, call, at, args }) {
	const fn = functions.get(call);
	if (!fn) throw new Error(`missing export for ${call}`);
	// All others are right, and an error of theirs is none of the misuse's.
	const given = misuse === "outlived" ? [] : args.map((json, i) => i === at ? null : values.argument(fn.parameters[i], json).given[0]);
	const run = () => {
		// Only its own bytes are the caller's to pass, so what a call lent is read instead.
		if (misuse === "outlived") return api.copyOut(objects.get(args[at].object));
		if (misuse === "tag") given[at] = api.make(fn.parameters[at].of, "NoVariant");
		else if (misuse !== "null") given[at] = objects.get(args[at].object);
		return api.call(fn.export, ...given);
	};
	let gave;
	try {
		gave = run();
	} catch (error) {
		if (error instanceof TypeError && error.message.includes(WHY[misuse])) return;
		throw new Error(`not refused as ${misuse}: ${error.stack}`);
	}
	throw new Error(`accepted, though ${misuse}: ${gave}`);
}

for (const line of readFileSync(file, "utf8").trimEnd().split("\n")) {
	const step = JSON.parse(line);
	try {
		if (step.misuse) {
			refused(step);
			continue;
		}
		if (step.drop) {
			const it = objects.get(step.drop);
			it[Symbol.dispose]();
			// Which does nothing.
			it[Symbol.dispose]();
		} else {
			const { keep, line: recorded } = step;
			const { wrong, first } = await replay(values, description.functions, async (name) => name === "calls.txt" ? `${recorded}\n` : undefined, []);
			if (wrong) throw new Error(first.join("\n"));
			if (keep) {
				// The first borrow ended as its list was copied out.
				const fn = functions.get(step.call);
				objects.set(keep, api.call(fn.export, ...step.args.map((it, i) => values.argument(fn.parameters[i], it).given[0])));
			}
		}
		step.then?.forEach(refused);
	} catch (error) {
		console.error(`${error.stack}\nat ${line}`);
		process.exit(1);
	}
}
globalThis.gc();
