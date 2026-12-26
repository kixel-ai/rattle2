// Asks moq's own TypeScript what the scripts of `parity/net/moq-net` ask moq-net's track: `node track.ts MOQ_JS [COUNT]`.
// It takes the inputs in `rattle/moq_track/mir/cases.txt`, and COUNT random ones of each kind. With a
// script's name and bytes instead, it takes that one and shows all of both.
//
// `asked` and `datagram` have to give the same. `late` doesn't always, and the README says where, so it only counts. The other
// scripts depend on what each of the two takes for a group in its cache, on when it asks for one, and on its routes.

import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { resolve } from "node:path";
import { patches } from "./track-hooks.ts";

const [folder, count, only] = process.argv.slice(2);
/** Says what moq-net gives to each line of its input. */
const moqNet = "run -q --profile cache --manifest-path parity/net/Cargo.toml -- trace".split(" ");

// Keep the standalone runner's checkout selectable. Bun resolves the same
// static imports against the net pin for the three-engine bundle.
registerHooks({
	resolve(specifier, context, next) {
		const prefix = "../../.tmp/net/moq/js/";
		return next(specifier.startsWith(prefix) ? resolve(folder, specifier.slice(prefix.length)) : specifier, context);
	},
	load(url, context, next) {
		const it = next(url, context);
		const patch = Object.entries(patches).find(([path]) => url.endsWith(path))?.[1];
		if (!patch) return it;
		const source = String(it.source);
		if (source.split(patch[0]).length !== 2) throw new Error(`${url} is another one`);
		return { ...it, source: source.replace(...patch) };
	},
});
const { run, scripts, undrained } = await import("./track-scripts.ts");

/** A script of `late` whose groups come from a session, for here all of a track do that a session feeds. */
function received(line: string): string {
	const bytes = Buffer.from(line.padEnd(12, "0"), "hex");
	bytes[5] |= 32;
	return bytes.toString("hex");
}

const recorded = readFileSync(new URL("../../rattle/moq_track/mir/cases.txt", import.meta.url), "utf8");
let seed = 1n;
const random = () => {
	seed = (seed * 6364136223846793005n + 1442695040888963407n) % 2n ** 64n;
	return Number(seed >> 56n);
};
for (const [name, script] of Object.entries(scripts)) {
	if (only && name !== count) continue;
	const lines = only ? [only] : recorded.split("\n").flatMap((it) => (it.startsWith(`${name}_cases `) ? [it.split(" ")[1]] : []));
	for (let left = only ? 0 : Number(count ?? 0); left > 0; left--) {
		lines.push(Buffer.from(Array.from({ length: (random() % 90) + 4 }, random)).toString("hex"));
	}
	if (name === "late") lines.splice(0, lines.length, ...lines.map(received));
	const { stdout } = spawnSync("cargo", [...moqNet, name], { input: lines.join("\n"), encoding: "utf8", maxBuffer: 2 ** 30 });
	const answers = stdout.trimEnd().split("\n");
	let [same, drained] = [0, 0];
	const wrong: string[] = [];
	for (const [index, line] of lines.entries()) {
		const answer = Buffer.from(answers[index], "hex");
		let wanted = Array.from({ length: answer.length / 8 }, (_, at) => answer.readBigUInt64LE(at * 8));
		let words = await run(script, Buffer.from(line, "hex"));
		// How many bytes it holds in the end, which has no counterpart here.
		if (name === "datagram") wanted = wanted.slice(0, -2);
		const isSame = () => String(words) === String(wanted);
		if (isSame()) {
			same++;
			continue;
		}
		if (name === "late") {
			[words, wanted] = [undrained(words), undrained(wanted)];
			if (isSame()) {
				drained++;
				continue;
			}
		}
		const at = wanted.findIndex((it, at) => it !== words[at]);
		const some = (it: bigint[]) => (only ? it : it.slice(Math.max(0, at - 12), at + 8)).join(" ");
		wrong.push(`${line}\n  js/net:  ${some(words)}\n  moq-net: ${some(wanted)}`);
	}
	const but = drained > 0 ? `, and to ${drained} but for the frames of a dropped group` : "";
	console.log(`${name}: the same answers to ${same} of ${lines.length}${but}`);
	wrong.sort((one, two) => one.length - two.length);
	for (const it of wrong.slice(0, 3)) console.log(it);
	if (name !== "late" && wrong.length > 0) process.exitCode = 1;
}
