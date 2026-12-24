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
			section: "video", codec: it.codec, description: orNull(it.description), container: it.container.kind, broadcast: orNull(it.broadcast), width: orNull(it.codedWidth),
			height: orNull(it.codedHeight), framerate: orNull(it.framerate), bitrate: orNull(it.bitrate),
			jitter: orNull(it.jitter), delay: orNull(it.delay),
		};
	}
	for (const [name, it] of Object.entries<Json>(root.audio?.renditions ?? {})) {
		all[name] = {
			section: "audio", codec: it.codec, description: orNull(it.description), container: it.container.kind, broadcast: orNull(it.broadcast), rate: it.sampleRate,
			channels: it.numberOfChannels, lang: orNull(it.lang), bitrate: orNull(it.bitrate), jitter: orNull(it.jitter), delay: orNull(it.delay),
		};
	}
	for (const [name, it] of Object.entries<Json>(root.text?.renditions ?? {})) {
		all[name] = {
			section: "text", container: it.container.kind, broadcast: orNull(it.broadcast), codec: it.format, role: it.role, lang: orNull(it.lang), label: orNull(it.label),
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
		const root = toHang(decoded, base);
		return { read: { interval: orNull(root.sync?.interval), renditions: renditions(root) } };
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
	// Each way that they differ, so that none hides another.
	const ways: [how: string, detail: string][] = [];
	if (rust.read && js.read) {
		const [ours, theirs] = [rust.read.renditions, js.read.renditions];
		for (const name of new Set([...Object.keys(ours), ...Object.keys(theirs)])) {
			const [our, their] = [Object.hasOwn(ours, name) ? ours[name] : undefined, theirs[name]];
			if (!our || !their) ways.push([`only ${our ? "Rust" : "JavaScript"} lists ${(our ?? their).section} in ${(our ?? their).container}`, ""]);
			else
				for (const field of Object.keys(our))
					if (our[field] !== their[field])
						ways.push([`${our.section}'s ${field} in ${our.container}`, `Rust ${JSON.stringify(our[field])}, JavaScript ${JSON.stringify(their[field])}`]);
		}
		if (rust.read.interval !== js.read.interval)
			ways.push(["the join interval", `Rust ${rust.read.interval}, JavaScript ${js.read.interval}`]);
	} else if (!rust.read && js.read) {
		// Of a track that is alone, whether JavaScript lists it.
		const { tracks } = JSON.parse(text);
		const [alone] = Object.values<Json>(js.read.renditions);
		const does = tracks?.length !== 1 ? "" : alone ? `, and JavaScript lists ${alone.container}` : ", and JavaScript leaves it out";
		ways.push([`only Rust refuses (${rust.stage}): ${kind(rust.error)}${does}`, ""]);
	} else if (rust.read && !js.read) {
		ways.push([`only JavaScript refuses (${js.stage}): ${kind(js.error)}`, ""]);
	}
	if (ways.length === 0) same++;
	for (const [how, detail] of ways) {
		const known = found.get(how);
		if (!known) found.set(how, { count: 1, text, detail });
		else {
			known.count++;
			if (text.length < known.text.length) Object.assign(known, { text, detail });
		}
	}
}
console.log(`${total} catalogs, ${same} the same`);
for (const [how, { count, text, detail }] of [...found].sort((a, b) => b[1].count - a[1].count)) {
	console.log(`${count}\t${how}${detail && `: ${detail}`}\n\t${text}`);
}
