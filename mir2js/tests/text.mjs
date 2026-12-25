// Turns texts of JavaScript's into Rattle's and back, many times.
//
//     text.mjs MODULES
//
// MODULES has `js_std`. An encoder or a decoder for each call has memory of its own, of which workerd kept 75 MB over 200,000 calls.
// Node and Bun free it, so this also counts how many there are.

import path from "node:path";

const made = { TextEncoder: 0, TextDecoder: 0 };
for (const name of Object.keys(made)) {
	globalThis[name] = class extends globalThis[name] {
		constructor(...options) {
			super(...options);
			made[name]++;
		}
	};
}
const std = await import(path.resolve(process.argv[2], "js_std/index.ts"));

const same = (got, want) => {
	if (got !== want) throw new Error(`${JSON.stringify(got)} for ${JSON.stringify(want)}`);
};

/** Bytes as a `String`, which Rattle never has if they are no text. */
function unchecked(...bytes) {
	const text = std.RattleString_new();
	std.RattleString_push_str(text, Uint8Array.from(bytes), 0, bytes.length);
	return text;
}

// The first is no text, and the others end within a character, which a decoder may wait for the rest of.
const BROKEN = [[0xff], [0x61, 0xc3], [0xe6, 0xbc], [0xf0, 0x9f, 0x8e]];
const TEXTS = ["", "a", "é", "漢字🎈", "\u{feff}a byte order mark", "\0"];

function run(count) {
	for (let i = 0; i < count; i++) {
		const text = TEXTS[i % TEXTS.length] + i;
		same(std.RattleString_to_js(std.RattleString_from_js(text)), text);
		if (i % 8 !== 0) continue;
		let failed;
		try {
			std.RattleString_to_js(unchecked(...BROKEN[(i / 8) % BROKEN.length]));
		} catch (error) {
			failed = error;
		}
		same(failed instanceof TypeError, true);
		// The rest of the character above would make this one text, if the decoder still had it.
		same(std.RattleString_to_js(unchecked(0x62)), "b");
	}
}

async function used() {
	globalThis.Bun === undefined ? globalThis.gc() : Bun.gc(true);
	// What a collection frees may need another turn of the event loop.
	await new Promise((done) => setTimeout(done));
	return process.memoryUsage().heapUsed;
}

const COUNT = 200_000;
run(COUNT / 10);
const before = await used();
run(COUNT);
const grown = (await used()) - before;
// The least object takes 16 bytes, so this is less than one for each call.
if (grown >= COUNT * 16) throw new Error(`${grown} bytes are left of ${COUNT} calls`);
for (const [name, count] of Object.entries(made)) if (count > 1) throw new Error(`${count} of ${name}`);
console.log(JSON.stringify({ grown, made }));
