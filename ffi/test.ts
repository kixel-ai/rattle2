// Compares TypeScript with what the Rust answers, in Node and in a browser: `browser.mjs` runs it in both. `test.sh` puts it
// beside the generated `web/`.

import * as std from "@rust2/std";
import * as Cache from "./web/Cache.js";
import type { Frame as FrameHandle } from "./web/Frame.js";
import * as Frame from "./web/Frame.js";
import type { GroupId } from "./web/GroupId.js";
import type { Kind } from "./web/Kind.js";
import type { Message } from "./web/Message.js";
import type { TrackId } from "./web/TrackId.js";
import type { Version } from "./web/Version.js";
import * as index$ from "./web/index.js";
import { read, write } from "./web/index.js";

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

// Browsers have no `Buffer`, and Node 24 no `Uint8Array.fromHex`.
const DIGITS = Array.from({ length: 256 }, (_, it) => it.toString(16).padStart(2, "0"));
const hex = (it: Uint8Array | std.Bytes) => Array.from(it instanceof std.Bytes ? it.slice() : it, (byte) => DIGITS[byte]).join("");
const text = (it: std.u64) => std.u64ToBig(it).toString();
const option = (it: std.u64 | undefined) => (it === undefined ? null : text(it));
const number = (it: Json) => std.u64FromBig(BigInt(it as string));
const unhex = (it: Json) =>
	Uint8Array.from({ length: (it as string).length / 2 }, (_, at) => Number.parseInt((it as string).slice(2 * at, 2 * at + 2), 16));

function message(it: Message): Json {
	switch (it.tag) {
		case "Group":
			return { kind: it.tag, subscribe: text(it._0.subscribe), key: text(it._0.key), frame_start: text(it._0.frameStart) };
		case "Probe":
			return { kind: it.tag, bitrate: option(it._0.bitrate), rtt: option(it._0.rtt) };
		case "Datagram": {
			const { subscribe, sequence, timestamp, payload } = it._0;
			return { kind: it.tag, subscribe: text(subscribe), sequence: option(sequence), timestamp: text(timestamp), payload: hex(payload) };
		}
		case "AuthError":
			return { kind: it.tag, code: text(it._0.code), reason: it._0.reason };
		default:
			throw new Error(`a new kind: ${it.tag}`);
	}
}

function parsed(it: Record<string, Json>): Message {
	const maybe = (value: Json) => (value === null ? undefined : number(value));
	switch (it.kind) {
		case "Group":
			return { tag: it.kind, _0: { subscribe: number(it.subscribe), key: number(it.key), frameStart: number(it.frame_start) } };
		case "Probe":
			return { tag: it.kind, _0: { bitrate: maybe(it.bitrate), rtt: maybe(it.rtt) } };
		case "Datagram":
			return {
				tag: it.kind,
				_0: { subscribe: number(it.subscribe), sequence: maybe(it.sequence), timestamp: number(it.timestamp), payload: unhex(it.payload) },
			};
		case "AuthError":
			return { tag: it.kind, _0: { code: number(it.code), reason: it.reason as string } };
		default:
			throw new Error(`a new kind: ${it.kind}`);
	}
}

function written(version: Version, it: Message): Json {
	const answer = write(version, it);
	if (!answer.ok) return { error: [answer.error] };
	using bytes = answer.value;
	return { bytes: hex(bytes) };
}

function reads(version: Version, kind: Kind, bytes: Uint8Array): Json {
	const answer = read(version, kind, bytes);
	if (!answer.ok) {
		const error = answer.error;
		return { error: error.tag === "TooLarge" ? [error.tag, text(error.max)] : [error.tag] };
	}
	const { consumed, message: it } = answer.value;
	return { consumed: consumed.toString(), message: message(it), written: written(version, it) };
}

// By the number of the call that gave each.
const tracks = new Map<Json, TrackId>();
const groups = new Map<Json, GroupId>();
let cache: Cache.Cache | undefined;
let index = 0;

function step(call: Json, on: Json, given: Json): Json {
	const it = cache!;
	const group = groups.get(on)!;
	switch (call) {
		case "open": {
			const track = Cache.open(it);
			if (track) tracks.set(index, track);
			return track !== undefined;
		}
		case "begin": {
			const begun = Cache.begin(it, tracks.get(on)!);
			if (begun) groups.set(index, begun);
			return begun !== undefined;
		}
		case "close":
			Cache.close(it, tracks.get(on)!);
			return null;
		case "advance":
			Cache.advance(it, number(given));
			return null;
		case "expire":
			return Cache.expire(it, number(given), 8);
		case "trim":
			Cache.trim(it);
			return null;
		case "sizes":
			return [Cache.used(it), Cache.kept(it), Cache.allocated(it)].map(text);
		case "push":
			return Cache.push(it, group, unhex(given));
		case "append":
			return Cache.append(it, group, unhex(given));
		case "finish":
			return Cache.finish(it, group);
		case "contains":
			return Cache.contains(it, group);
		case "touch":
			Cache.touch(it, group);
			return null;
		case "pin":
			return Cache.pin(it, group);
		case "unpin":
			Cache.unpin(it, group);
			return null;
		case "frame": {
			using frame: FrameHandle | undefined = Cache.frame(it, group, given as number);
			return frame ? [Frame.first(frame), Frame.end(frame), Frame.isFinished(frame)] : null;
		}
		case "chunk": {
			using chunk = Cache.chunk(it, group, given as number);
			return chunk ? hex(chunk) : null;
		}
		default:
			throw new Error(`a new call: ${call}`);
	}
}

// Any other call, by its name and the names of its parameters in the Rattle source.

type Call = { call: string; args: Record<string, Json>; answer: Json; gives?: number };
type Function = (...args: unknown[]) => unknown;
type Object = { [key: string]: Json };

const camel = (it: string) => it.replace(/_(\w)/g, (_, first: string) => first.toUpperCase());
const snake = (it: string) => it.replace(/[A-Z]/g, (it) => `_${it.toLowerCase()}`);
const upper = (it: string) => it[0].toUpperCase() + it.slice(1);

/** What earlier calls gave, by the number that later ones have for it. */
const given = new Map<Json, unknown>();
const functions = new Map<string, { run: Function; names: string[] }>();

/** `auth.check_root` is `authCheckRoot`, and `auth.Claims.authorize` is `authorize` of `AuthClaims`. */
async function find(name: string) {
	const [space, ...rest] = name.split(".");
	const of = rest.length === 1 ? index$ : await import(`./web/${upper(space)}${rest[0]}.js`);
	const run = of[camel(rest.length === 1 ? `${space}_${rest[0]}` : rest[1])];
	if (typeof run !== "function") throw new Error(`no function ${name}`);
	const names = /\(([^)]*)\)/.exec(run.toString())![1].split(",");
	return { run, names: names.map((it: string) => it.trim()).filter((it: string) => it) };
}

function argument(it: Json): unknown {
	if (it === null) return undefined;
	if (typeof it !== "object") return it;
	if (Array.isArray(it)) return it.map(argument);
	const [[kind, value]] = Object.entries(it);
	switch (kind) {
		case "int":
			return (value as string).startsWith("-") ? std.i64FromBig(BigInt(value as string)) : number(value);
		case "hex":
			return unhex(value);
		case "enum":
			return (value as string[])[1];
		case "record":
			return Object.fromEntries(Object.entries((value as [string, Object])[1]).map(([name, it]) => [camel(name), argument(it)]));
		case "pair":
			return (value as Json[]).map(argument);
		case "on":
			if (!given.has(value)) throw new Error(`nothing has the number ${value}`);
			return given.get(value);
		default:
			throw new Error(`a new kind of argument: ${kind}`);
	}
}

function answered(it: unknown): Json {
	if (it === undefined || it === null) return null;
	if (typeof it === "number") return { int: it.toString() };
	if (typeof it === "string" || typeof it === "boolean") return it;
	if (it instanceof std.Bytes) {
		using bytes = it;
		return { hex: hex(bytes) };
	}
	if (Array.isArray(it)) return it.map(answered);
	const fields = Object.entries(it as object);
	if (fields.length === 2 && "hi" in (it as object) && "lo" in (it as object)) return { int: text(it as std.u64) };
	return Object.fromEntries(fields.map(([name, it]) => [snake(name), answered(it)]));
}

async function calls(it: Call): Promise<Json> {
	let found = functions.get(it.call);
	if (!found) functions.set(it.call, (found = await find(it.call)));
	const { run, names } = found;
	const args = Object.fromEntries(Object.entries(it.args).map(([name, value]) => [camel(name), argument(value)]));
	if ([...names].sort().join() !== Object.keys(args).sort().join()) throw new Error(`${it.call} takes ${names}, not ${Object.keys(args)}`);
	let answer = run(...names.map((name) => args[name]));
	if (answer && typeof answer === "object" && "ok" in answer) {
		const { ok, value, error } = answer as { ok: boolean; value: unknown; error: unknown };
		if (!ok) return { error: answered(error) };
		answer = value;
	}
	if (it.gives === undefined) return answered(answer);
	given.set(it.gives, answer);
	return answer === undefined ? null : "given";
}

/** The same text for the same value, whatever the order of its fields. */
const canonical = (it: Json) =>
	JSON.stringify(it, (_, value) =>
		value && typeof value === "object" && !Array.isArray(value) ? Object.fromEntries(Object.entries(value).sort()) : value,
	);

/** Throws unless every answer in these lines of JSON is TypeScript's too, and says how many there are. */
export async function agree(vectors: string): Promise<string> {
	await index$.load();
	const counts: Record<string, number> = {};
	for (const line of vectors.trimEnd().split("\n")) {
		const it = JSON.parse(line);
		let answer: Json = null;
		if (it.op === undefined) answer = await calls(it);
		else if (it.op === "read") answer = reads(it.version, it.kind, unhex(it.bytes));
		else if (it.op === "write") answer = written(it.version, parsed(it.message));
		else if (it.op === "step") answer = step(it.call, it.on, it.given);
		else if (it.op === "cache") {
			cache = Cache.new(it.slab_size, it.slabs, number(it.capacity));
			index = -1;
		} else throw new Error(`a new op: ${it.op}`);
		if (canonical(answer) !== canonical(it.answer ?? null)) throw new Error(`${canonical(answer)} isn't the answer to ${line}`);
		counts[it.op ?? "call"] = (counts[it.op ?? "call"] ?? 0) + 1;
		index += 1;
	}
	if (!(counts.read > 10_000 && counts.write > 500 && counts.step === 4000 && counts.call > 10_000 && functions.size >= 55))
		throw new Error(`too few: ${JSON.stringify(counts)} of ${functions.size} functions`);
	return `${JSON.stringify(counts)}, of ${functions.size} functions`;
}
