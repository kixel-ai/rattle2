// Asks moq's own TypeScript what it makes of the catalogs that `parity-msf` wrote with moq's Rust's answers:
// `node compare.ts CATALOGS MOQ_JS`, where MOQ_JS is the `js` folder of moq. It counts each way that they differ, with an input.

import { createReadStream } from "node:fs";
import { resolve } from "node:path";
import { createInterface } from "node:readline";

const [catalogs, folder] = process.argv.slice(2);
const load = (path: string) => import(resolve(folder, path));
const Msf = await load("msf/src/catalog.ts");
const { toHang } = await load("watch/src/msf.ts");

type Json = any;

const orNull = (it: Json) => it ?? null;

/** What both languages can say of each rendition, as `open.rs` has it. */
function renditions(root: Json): Json {
	const all: Json = Object.create(null);
	for (const [name, it] of Object.entries<Json>(root.video?.renditions ?? {})) {
		all[name] = {
			section: "video", container: it.container.kind, broadcast: orNull(it.broadcast), width: orNull(it.codedWidth),
			height: orNull(it.codedHeight), framerate: orNull(it.framerate), bitrate: orNull(it.bitrate),
			jitter: orNull(it.jitter), delay: orNull(it.delay),
		};
	}
	for (const [name, it] of Object.entries<Json>(root.audio?.renditions ?? {})) {
		all[name] = {
			section: "audio", container: it.container.kind, broadcast: orNull(it.broadcast), rate: it.sampleRate,
			channels: it.numberOfChannels, bitrate: orNull(it.bitrate), jitter: orNull(it.jitter), delay: orNull(it.delay),
		};
	}
	for (const [name, it] of Object.entries<Json>(root.text?.renditions ?? {})) {
		all[name] = {
			section: "text", container: it.container.kind, broadcast: orNull(it.broadcast), format: it.format,
			jitter: orNull(it.jitter), delay: orNull(it.delay),
		};
	}
	return all;
}

function read(text: string, base: string): Json {
	let decoded: Json;
	try {
		decoded = Msf.decode(new TextEncoder().encode(text));
	} catch (error: Json) {
		const issue = error.issues?.[0];
		return { stage: "decode", error: issue ? `${issue.path.filter((it: Json) => typeof it === "string").join(".")}: ${issue.message}` : String(error.message) };
	}
	try {
		return { read: renditions(toHang(decoded, base)) };
	} catch (error: Json) {
		return { stage: "convert", error: String(error.message) };
	}
}

/** An error without what is only of this input. */
const kind = (error: string) => error.replaceAll(/"(\\.|[^"\\])*"/g, "_").replaceAll(/`[^`]*`/g, "_").replaceAll(/ at line \d+ column \d+/g, "").replaceAll(/-?\d[\d.e+]*/g, "N").replaceAll(/track \S* /g, "track _ ");

const found = new Map<string, { count: number; text: string; detail: string }>();
let total = 0;
let same = 0;
for await (const line of createInterface({ input: createReadStream(catalogs) })) {
	const { text, base, rust } = JSON.parse(line);
	const js = read(text, base);
	total++;
	let how: string | undefined;
	let detail = "";
	if (rust.read && js.read) {
		for (const name of new Set([...Object.keys(rust.read), ...Object.keys(js.read)])) {
			const [ours, theirs] = [Object.hasOwn(rust.read, name) ? rust.read[name] : undefined, js.read[name]];
			if (!ours || !theirs) how = `only ${ours ? "Rust" : "JavaScript"} lists ${(ours ?? theirs).section} in ${(ours ?? theirs).container}`;
			else
				for (const field of Object.keys(ours)) {
					if (ours[field] !== theirs[field]) {
						how = `${ours.section}'s ${field}`;
						detail = `Rust ${JSON.stringify(ours[field])}, JavaScript ${JSON.stringify(theirs[field])}`;
					}
				}
		}
	} else if (!rust.read && js.read) {
		how = `only Rust refuses (${rust.stage}): ${kind(rust.error)}`;
	} else if (rust.read && !js.read) {
		how = `only JavaScript refuses (${js.stage}): ${kind(js.error)}`;
	}
	if (how === undefined) {
		same++;
		continue;
	}
	const known = found.get(how);
	if (!known) found.set(how, { count: 1, text, detail });
	else {
		known.count++;
		if (text.length < known.text.length) Object.assign(known, { text, detail });
	}
}
console.log(`${total} catalogs, ${same} the same`);
for (const [how, { count, text, detail }] of [...found].sort((a, b) => b[1].count - a[1].count)) {
	console.log(`${count}\t${how}${detail && `: ${detail}`}\n\t${text}`);
}
