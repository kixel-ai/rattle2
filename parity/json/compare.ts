// Has moq's own TypeScript run the scripts that `parity-json` wrote with the port's answers: `node compare.ts SCRIPTS MOQ_JS`, where
// MOQ_JS is the `js` folder of moq. It counts each way that they differ, with an example. Every other script has only values that
// JavaScript has too, and there it answers the same, but for the frame after a value that no group has room for: JavaScript then
// starts a new group.

import { createReadStream } from "node:fs";
import { resolve } from "node:path";
import { createInterface } from "node:readline";
import { isDeepStrictEqual } from "node:util";

const [scripts, folder] = process.argv.slice(2);
const load = (path: string) => import(resolve(folder, path));
const { Encoder, Decoder } = await load("json/src/snapshot/index.ts");

type Json = any;

const errors: Json = { FrameTooLarge: "large", DuplicateKey: "duplicate", MissingSnapshot: "missing" };
const kind = (error: Json) => errors[error.name] ?? "json";
const decode = (text: Uint8Array) => JSON.parse(new TextDecoder().decode(text));
/** Whether it is JSON whose numbers are all finite. */
const isJson = (text: string) => {
	try {
		let isFinite = true;
		JSON.parse(text, (_, it) => ((isFinite &&= typeof it !== "number" || Number.isFinite(it)), it));
		return isFinite;
	} catch {
		return false;
	}
};

/** As `run` in `json/tests/steps/mod.rs`. */
function run([most, deltas, steps]: Json): Json[] {
	const writer = new Encoder({ deltas, maxGroupBytes: most });
	const [reader, other] = [new Decoder(), new Decoder()];
	return steps.map(([what, it]: Json) => {
		let answer: Json;
		try {
			if (what === "reset") {
				writer.reset();
				answer = "reset";
			} else if (what === "snapshot" || what === "delta") {
				other[what](new TextEncoder().encode(it));
				answer = "read";
			} else {
				const frame = what === "restate" ? writer.snapshot() : writer.update(it);
				answer = frame ? [frame.keyframe, frame.payload.length, decode(frame.payload)] : "nothing";
				if (frame && what !== "lose") {
					reader[frame.keyframe ? "snapshot" : "delta"](frame.payload);
					frame.commit();
					if (!isDeepStrictEqual(reader.value, writer.value)) throw new Error("the reader has another value");
				}
			}
		} catch (error: Json) {
			answer = (what === "snapshot" || what === "delta") && !isJson(it) ? "json" : kind(error);
		}
		return [answer, writer.value ?? null, other.value ?? null];
	});
}

/** What a step's answer is, without the values. */
const shape = ([answer]: Json) => (typeof answer === "string" ? answer : answer[0] ? "a snapshot" : "a delta");

const ways = new Map<string, { count: number; example: string }>();
let [count, plain, steps] = [0, 0, 0];
for await (const line of createInterface({ input: createReadStream(scripts) })) {
	const [script, answers] = JSON.parse(line);
	const own = run(script);
	const isPlain = count++ % 2 === 0;
	for (const [index, answer] of answers.entries()) {
		if (isDeepStrictEqual(own[index], answer)) {
			steps++;
			continue;
		}
		const isAfter = answers.slice(0, index).some(([it]: Json) => it === "large") && own[index][0]?.[0] === true;
		const when = isAfter ? ", after a value that was too large" : isPlain ? ", OF VALUES THAT BOTH HAVE" : "";
		const way = `${script[2][index][0]}: JavaScript has ${shape(own[index])}, and Rust ${shape(answer)}${when}`;
		const example = `${JSON.stringify(script[2][index])} ${JSON.stringify(own[index])} ${JSON.stringify(answer)}`;
		const found = ways.get(way) ?? { count: 0, example };
		found.count++;
		if (example.length < found.example.length) found.example = example;
		ways.set(way, found);
		if (isPlain && !isAfter) process.exitCode = 1;
		// What follows depends on it.
		break;
	}
	if (isPlain) plain++;
}
console.log(`${count} scripts, ${plain} of them with values that both have: ${steps} steps with the same answer`);
for (const [way, { count, example }] of [...ways].sort((a, b) => b[1].count - a[1].count)) console.log(`${count} ${way}\n    ${example.slice(0, 600)}`);
