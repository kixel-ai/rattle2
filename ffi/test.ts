// Compares TypeScript with what the Rust answers: `node test.ts VECTORS`. `test.sh` puts it beside the generated `web/`.

import { readFileSync } from "node:fs";
import * as std from "@rust2/std";
import * as Cache from "./web/Cache.ts";
import type { Frame as FrameHandle } from "./web/Frame.ts";
import * as Frame from "./web/Frame.ts";
import type { GroupId } from "./web/GroupId.ts";
import type { Kind } from "./web/Kind.ts";
import type { Message } from "./web/Message.ts";
import type { TrackId } from "./web/TrackId.ts";
import type { Version } from "./web/Version.ts";
import { load, read, write } from "./web/index.ts";

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

const hex = (it: Uint8Array | std.Bytes) => Buffer.from(it instanceof std.Bytes ? it.slice() : it).toString("hex");
const text = (it: std.u64) => std.u64ToBig(it).toString();
const option = (it: std.u64 | undefined) => (it === undefined ? null : text(it));
const number = (it: Json) => std.u64FromBig(BigInt(it as string));
const unhex = (it: Json) => new Uint8Array(Buffer.from(it as string, "hex"));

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

/** The same text for the same value, whatever the order of its fields. */
const canonical = (it: Json) =>
	JSON.stringify(it, (_, value) =>
		value && typeof value === "object" && !Array.isArray(value) ? Object.fromEntries(Object.entries(value).sort()) : value,
	);

await load();
const counts: Record<string, number> = {};
for (const line of readFileSync(process.argv[2], "utf8").trimEnd().split("\n")) {
	const it = JSON.parse(line);
	let answer: Json = null;
	if (it.op === "read") answer = reads(it.version, it.kind, unhex(it.bytes));
	else if (it.op === "write") answer = written(it.version, parsed(it.message));
	else if (it.op === "step") answer = step(it.call, it.on, it.given);
	else if (it.op === "cache") {
		cache = Cache.new(it.slab_size, it.slabs, number(it.capacity));
		index = -1;
	} else throw new Error(`a new op: ${it.op}`);
	if (canonical(answer) !== canonical(it.answer ?? null)) throw new Error(`${canonical(answer)} isn't the answer to ${line}`);
	counts[it.op] = (counts[it.op] ?? 0) + 1;
	index += 1;
}
if (!(counts.read > 10_000 && counts.write > 500 && counts.step === 4000)) throw new Error(`too few: ${JSON.stringify(counts)}`);
console.log("TypeScript agrees on", counts);
