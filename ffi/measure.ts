// What a call from TypeScript costs: `node measure.ts count` or `node measure.ts time`. `measure.sh` puts it beside `web/`.

import { readFileSync } from "node:fs";
import * as Cache from "./web/Cache.ts";
import type { Message } from "./web/Message.ts";
import { load, read, write } from "./web/index.ts";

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
