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
const window = await load("json/src/window/index.ts");
const stream = await load("json/src/stream/index.ts");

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

const encode = (text: string) => new TextEncoder().encode(text);
const refusal = (text: string, error: Json) => (isJson(text) ? kind(error) : "json");
const range = ({ start, end }: Json) => [start, end];

/** What the texts of a group change, up to the first that is refused. */
function read(reader: Json, texts: [Uint8Array, string?][]): Json[] {
	const group = reader.group();
	const changes: Json[] = [];
	for (const [bytes, text] of texts) {
		try {
			group.decode(bytes);
		} catch (error: Json) {
			if (text === undefined) throw error;
			changes.push(refusal(text, error));
			break;
		}
		const change: Json = [null, null, []];
		for (let event = reader.next(); event; event = reader.next()) {
			if ("push" in event) change[2].push([event.push.index, event.push.value]);
			else if ("pop" in event) change[0] = range(event.pop);
			else change[1] = range(event.skip);
		}
		changes.push(change);
	}
	return changes;
}

/** As `run` in `json/tests/steps/window.rs`, but for its checks. */
function runWindow([, ops, most, steps, kept, strangers]: Json): Json[] {
	const writer = new window.Encoder({ ops, checkpointRecords: most ?? undefined });
	const groups: [Uint8Array][][] = [];
	const answers = steps.map(([what, it]: Json) => {
		if (what === "reset") {
			writer.reset();
			return "reset";
		}
		let sent: Json;
		try {
			const frame = what === "restate" ? writer.snapshot() : writer[what.replace("lose ", "")](it);
			sent = frame ? [frame.keyframe, frame.payload.length, decode(frame.payload)] : "nothing";
			if (frame && !what.startsWith("lose")) {
				if (frame.keyframe) groups.push([]);
				groups[groups.length - 1].push([frame.payload]);
				frame.commit();
			}
		} catch (error: Json) {
			sent = kind(error);
		}
		return [sent, range(writer.range), writer.window];
	});
	const follow = (count: (index: number) => number) => {
		const reader = new window.Decoder();
		return groups.flatMap((it, index) => (count(index) ? read(reader, it.slice(0, count(index))) : []));
	};
	answers.push(
		follow(() => Infinity),
		follow((index) => kept[index % kept.length]),
	);
	for (const groups of strangers) {
		const reader = new window.Decoder();
		for (const texts of groups) {
			const changes = read(reader, texts.map((it: string) => [encode(it), it]));
			answers.push([changes, range(reader.range)]);
		}
	}
	return answers;
}

function runStream([, entries, texts]: Json): Json[] {
	const [writer, reader] = [new stream.Encoder(), new stream.Decoder()];
	const sent = entries.map((it: Json) => {
		const text = writer.encode(it);
		return [text.length, decode(text)];
	});
	const read = texts.map((it: string) => {
		try {
			return [reader.decode(encode(it))];
		} catch (error: Json) {
			return refusal(it, error);
		}
	});
	return [...sent, ...read];
}

/** How a window or a stream differs first, and an example. */
function difference(script: Json, own: Json[], answers: Json[]): [string, string] | undefined {
	const index = answers.findIndex((it, index) => !isDeepStrictEqual(own[index], it));
	if (index < 0) return;
	const [ours, theirs] = [own[index], answers[index]];
	if (script[0] === "stream") {
		const isText = index >= script[1].length;
		const asked = isText ? script[2][index - script[1].length] : script[1][index];
		const what = (it: Json) => (typeof it === "string" ? "refuses it" : "takes it");
		const how = what(ours) === what(theirs) ? "read another value" : `JavaScript ${what(ours)}, and Rust ${what(theirs)}`;
		return [`stream: ${isText ? "a text" : "an entry"}: ${how}`, `${JSON.stringify([asked, ours, theirs])}`];
	}
	const steps = script[3].length;
	if (index < steps + 2) {
		const what = index < steps ? script[3][index] : "a reader";
		return ["window: another entry or its text", `${JSON.stringify([what, ours, theirs])}`];
	}
	const texts = script[5].flat()[index - steps - 2];
	const at = theirs[0].findIndex((it: Json, at: number) => !isDeepStrictEqual(ours[0][at], it));
	const what = (it: Json) => (typeof it === "string" ? "refuses it" : "takes it");
	const [one, other] = [ours[0][at], theirs[0][at]];
	const how = what(one) === what(other) ? "both read it, as other entries" : `JavaScript ${what(one)}, and Rust ${what(other)}`;
	return [`window: ${at === 0 ? form(texts[0]) : `a later frame, ${form(texts[at])}`}: ${how}`, `${texts[at]} ${JSON.stringify([one, other])}`];
}

/** What is special about a text. */
function form(text: string): string {
	const it = isJson(text) ? JSON.parse(text) : undefined;
	if (Array.isArray(it)) return "an array";
	if (it?.start === null) return "a null start";
	return typeof it?.pop === "number" || typeof it?.offset === "number" ? "with some index" : "another";
}

/** What a step's answer is, without the values. */
const shape = ([answer]: Json) => (typeof answer === "string" ? answer : answer[0] ? "a snapshot" : "a delta");

const ways = new Map<string, { count: number; example: string }>();
const note = (way: string, example: string) => {
	const found = ways.get(way) ?? { count: 0, example };
	found.count++;
	if (example.length < found.example.length) found.example = example;
	ways.set(way, found);
};
let [count, plain, steps] = [0, 0, 0];
// Two at a time: that of a snapshot, and that of a window or of a stream.
let line = 0;
for await (const text of createInterface({ input: createReadStream(scripts) })) {
	const [script, answers] = JSON.parse(text);
	const isPlain = line++ % 4 < 2;
	count++;
	if (isPlain) plain++;
	if (typeof script[0] === "string") {
		const own = script[0] === "window" ? runWindow(script) : runStream(script);
		const found = difference(script, own, answers);
		if (!found) {
			steps += answers.length;
			continue;
		}
		note(`${found[0]}${isPlain ? ", OF VALUES THAT BOTH HAVE" : ""}`, found[1]);
		if (isPlain) process.exitCode = 1;
		continue;
	}
	const own = run(script);
	for (const [index, answer] of answers.entries()) {
		if (isDeepStrictEqual(own[index], answer)) {
			steps++;
			continue;
		}
		const isAfter = answers.slice(0, index).some(([it]: Json) => it === "large") && own[index][0]?.[0] === true;
		const when = isAfter ? ", after a value that was too large" : isPlain ? ", OF VALUES THAT BOTH HAVE" : "";
		const way = `${script[2][index][0]}: JavaScript has ${shape(own[index])}, and Rust ${shape(answer)}${when}`;
		const example = `${JSON.stringify(script[2][index])} ${JSON.stringify(own[index])} ${JSON.stringify(answer)}`;
		note(way, example);
		if (isPlain && !isAfter) process.exitCode = 1;
		// What follows depends on it.
		break;
	}
}
console.log(`${count} scripts, ${plain} of them with values that both have: ${steps} steps with the same answer`);
for (const [way, { count, example }] of [...ways].sort((a, b) => b[1].count - a[1].count)) console.log(`${count} ${way}\n    ${example.slice(0, 600)}`);
