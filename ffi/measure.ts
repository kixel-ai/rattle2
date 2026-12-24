// What a call from TypeScript costs: `node measure.ts count` or `node measure.ts time`. `measure.sh` puts it beside `web/`.

import { readFileSync } from "node:fs";
import * as Cache from "./web/Cache.ts";
import * as Claims from "./web/AuthClaims.ts";
import type { Message } from "./web/Message.ts";
import * as Defaults from "./web/MuxDefaults.ts";
import * as Timescale from "./web/MuxTimescale.ts";
import * as Timestamp from "./web/MuxTimestamp.ts";
import * as Track from "./web/MuxTrack.ts";
import { load, muxAnnexbUnits, muxFragmentFrames, read, write } from "./web/index.ts";

const isCounting = process.argv[2] === "count";
let calls: string[] = [];
let [into, out] = [0, 0];

if (isCounting) {
	// Of the module's memory, what JavaScript copies in and out, and which functions it calls.
	let memory: WebAssembly.Memory | undefined;
	const { set, slice } = Uint8Array.prototype;
	Uint8Array.prototype.set = function (from, at) {
		if (this.buffer === memory?.buffer) into += from.length;
		return set.call(this, from, at);
	};
	Uint8Array.prototype.slice = function (from, to) {
		const copy = slice.call(this, from, to);
		if (this.buffer === memory?.buffer) out += copy.length;
		return copy as Uint8Array<ArrayBuffer>;
	};
	const view = DataView.prototype as unknown as Record<string, (...args: unknown[]) => unknown>;
	for (const name of Object.getOwnPropertyNames(DataView.prototype)) {
		const [, way, bits] = /^([gs])et\D+(\d+)$/.exec(name) ?? [];
		if (!way) continue;
		const real = view[name];
		view[name] = function (this: DataView, ...args: unknown[]) {
			if (this.buffer === memory?.buffer) way === "s" ? (into += +bits / 8) : (out += +bits / 8);
			return real.apply(this, args);
		};
	}
	const instantiate = WebAssembly.instantiate as (module: WebAssembly.Module, imports: WebAssembly.Imports) => Promise<WebAssembly.Instance>;
	(WebAssembly as { instantiate: unknown }).instantiate = async (module: WebAssembly.Module, imports: WebAssembly.Imports) => {
		const { exports } = await instantiate(module, imports);
		memory = exports.memory as WebAssembly.Memory;
		const wrapped = Object.entries(exports).map(([name, it]) => {
			if (typeof it !== "function") return [name, it];
			const counted = (...args: unknown[]) => {
				calls.push(name.replace(/^rattle2_moq_/, ""));
				return it(...args);
			};
			return [name, counted];
		});
		return { exports: Object.fromEntries(wrapped) };
	};
}

await load(readFileSync(new URL("./web/rattle2_moq.wasm", import.meta.url)));

const payload = new Uint8Array(1200).fill(7);
const group: Message = { tag: "Group", _0: { subscribe: 3, key: 70_000, frameStart: 0 } };
const datagram: Message = { tag: "Datagram", _0: { subscribe: 3, sequence: undefined, timestamp: 90_000, payload } };
function bytesOf(it: Message): Uint8Array {
	const answer = write("Lite07", it);
	if (!answer.ok) throw new Error(answer.error);
	using bytes = answer.value;
	return bytes.slice();
}
/** Looks at no byte, so this copies none out. */
function written(it: Message) {
	const answer = write("Lite07", it);
	if (!answer.ok) throw new Error(answer.error);
	answer.value[Symbol.dispose]();
}
const [groupBytes, datagramBytes] = [bytesOf(group), bytesOf(datagram)];

const cache = Cache.new(65536, 64, 1 << 20);
const track = Cache.open(cache)!;
let newest = Cache.begin(cache, track)!;
let pushed = 0;
function push() {
	if (++pushed % 50 === 0) {
		newest[Symbol.dispose]();
		newest = Cache.begin(cache, track)!;
	}
	if (!Cache.push(cache, newest, payload)) throw new Error("the cache is full");
}
push();

// A fragment with one sample, and a unit with its start code.
const u32 = (it: number) => [it >>> 24, (it >>> 16) & 255, (it >>> 8) & 255, it & 255];
const box = (kind: string, ...body: number[]) => [...u32(8 + body.length), ...Array.from(kind, (it) => it.charCodeAt(0)), ...body];
const moof = (offset: number) => {
	const run = [...u32(0x701), ...u32(1), ...u32(offset), ...u32(3000), ...u32(payload.length), ...u32(0x0200_0000)];
	const track = box("traf", ...box("tfhd", ...u32(0x02_0000), ...u32(1)), ...box("tfdt", ...u32(0), ...u32(90_000)), ...box("trun", ...run));
	return box("moof", ...box("mfhd", ...u32(0), ...u32(1)), ...track);
};
const fragment = Uint8Array.from([...moof(moof(0).length + 8), ...box("mdat", ...payload)]);
const unit = Uint8Array.from([0, 0, 0, 1, 0x65, ...payload.subarray(5)]);
const scale = Timescale.new(90_000)!;
const video = Track.new(scale, true, Defaults.new(0, 0, 0));
const claims = { root: "customer/room", publish: ["camera"], subscribe: [""] };

const operations: Record<string, () => void> = {
	"read GROUP": () => {
		if (!read("Lite07", "Group", groupBytes).ok) throw new Error();
	},
	"write GROUP": () => written(group),
	"read datagram": () => {
		if (!read("Lite07", "Datagram", datagramBytes).ok) throw new Error();
	},
	"write datagram": () => written(datagram),
	"push frame": push,
	"read frame": () => {
		using chunk = Cache.chunk(cache, newest, 0);
		if (chunk?.length !== 1200) throw new Error();
	},
	"read frame, copied": () => {
		using chunk = Cache.chunk(cache, newest, 0);
		if (chunk!.slice().length !== 1200) throw new Error();
	},
	"read fragment": () => {
		const frames = muxFragmentFrames(fragment, undefined, video);
		if (!frames.ok || frames.value.length !== 1) throw new Error();
	},
	"find unit": () => {
		if (muxAnnexbUnits(unit, true).all.length !== 1) throw new Error();
	},
	"rescale time": () => {
		if (Timestamp.ticks(Timestamp.new(90_000, scale)!, scale) !== 90_000) throw new Error();
	},
	"authorize path": () => {
		if (!Claims.authorize(claims, "customer/room").ok) throw new Error();
	},
};

for (const [name, run] of Object.entries(operations)) {
	if (isCounting) {
		run();
		[calls, into, out] = [[], 0, 0];
		run();
		console.log(`| ${name} | ${calls.length} | ${into} | ${out} | ${calls.map((it) => `\`${it}\``).join(", ")} |`);
		continue;
	}
	const rounds = [];
	for (let round = 0; round < 15; round++) {
		const start = performance.now();
		for (let i = 0; i < 50_000; i++) run();
		rounds.push(((performance.now() - start) * 1e6) / 50_000);
	}
	rounds.splice(0, 5);
	console.log(`TypeScript | ${name} | ${Math.round(rounds.sort((a, b) => a - b)[5])}`);
}
