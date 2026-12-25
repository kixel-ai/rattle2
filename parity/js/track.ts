// Asks moq's own TypeScript what the scripts of `parity/net/moq-net` ask moq-net's track: `node track.ts MOQ_JS [COUNT]`, where
// MOQ_JS is the `js` folder of moq. It takes the inputs in `rattle/moq_track/moq.txt`, and COUNT random ones of each kind. With a
// script's name and bytes instead, it takes that one and shows all of both.
//
// `asked` and `datagrams` have to give the same. `late` doesn't always, and rattle/moq_track/README.md says where, so it only counts. The other
// scripts depend on what each of the two takes for a group in its cache, on when it asks for one, and on its routes.

import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { resolve } from "node:path";

const [folder, count, only] = process.argv.slice(2);
/** Says what moq-net gives to each line of its input. */
const moqNet = "run -q --profile cache --manifest-path parity/net/Cargo.toml -- trace".split(" ");

// What a script asks and `js/net` has no name for: that nothing comes any more, which `tryNextItem` leaves out, and that a group is
// too late by now, which only a read that waits finds.
const patches: Record<string, [string, string]> = {
	"/net/src/track.ts": ['case "done":\n\t\t\t\treturn undefined;', 'case "done":\n\t\t\t\treturn recv as any;'],
	"/net/src/group.ts": ["\t#expire(): boolean {", "\tisLate(): boolean {\n\t\treturn this.#expire();\n\t}\n\n\t#expire(): boolean {"],
};
registerHooks({
	load(url, context, next) {
		const it = next(url, context);
		const patch = Object.entries(patches).find(([path]) => url.endsWith(path))?.[1];
		if (!patch) return it;
		const source = String(it.source);
		if (source.split(patch[0]).length !== 2) throw new Error(`${url} is another one`);
		return { ...it, source: source.replace(...patch) };
	},
});
const load = (path: string) => import(resolve(folder, path));
const { Producer } = await load("net/src/track.ts");
const { Producer: Datagrams } = await load("net/src/datagram.ts");
const { Pool } = await load("net/src/cache.ts");
const { hooks } = await load("net/src/internal.ts");
const { StreamCode, StreamError } = await load("net/src/error.ts");
const { Timescale, Timestamp } = await load("net/src/time.ts");
const { Duration } = await load("clock/src/index.ts");
const { Manual } = await load("clock/src/test.ts");

type Tell = (word: number | bigint, more?: number | bigint) => void;
type Script = (bytes: Uint8Array, tell: Tell) => void | Promise<void>;

/** Lets everything that is ready run. */
const settle = () => new Promise((done) => setImmediate(done));

/** A script's bytes, and 0 behind its end. */
const reads = (bytes: Uint8Array) => (index: number) => bytes[index] ?? 0;

/** Readers that come, change what they ask for, and go, and what the publisher sees. */
const asked: Script = async (bytes, tell) => {
	const at = reads(bytes);
	const range = (from: number) => {
		const [kind, start, end, rank, late] = [0, 1, 2, 3, 4].map((it) => at(from + it));
		const live = {
			min: start % 3 > 0 ? Duration.millis(start % 3) : null,
			max: late % 5 > 0 ? Duration.millis(late % 5) : null,
		};
		return {
			start: kind % 8 === 0 ? undefined : kind % 8 < 5 ? BigInt(start % 16) : { live },
			end: end % 8 > 0 ? BigInt(end % 20) : undefined,
			priority: (rank % 3) - 1,
			order: rank % 8 < 4 ? "ascending" : "descending",
		};
	};
	const track = new Producer("asked", { timescale: Timescale.MILLI });
	const readers: any[] = [];
	for (let step = 0; step < bytes.length; step += 12) {
		const [op, which] = [at(step), at(step + 1)];
		const ranges = [range(step + 2)];
		if (op % 4 === 3) ranges.push(range(step + 7));
		const place = which % Math.max(1, readers.length);
		if (op % 8 === 0 || op % 8 === 3 || readers.length === 0) {
			readers.push(track.subscribe({ ranges }));
		} else if (op % 8 < 3) {
			readers[place]?.close();
			readers[place] = undefined;
		} else {
			readers[place]?.update({ ranges });
		}
		// It hears of who left a moment later.
		await settle();
		const sum = track.subscription.peek();
		tell(1000);
		const all = (sum?.ranges ?? []).map((it: any) => {
			const start = it.start === undefined ? [1] : typeof it.start === "bigint" ? [2, it.start] : undefined;
			const some = (it: any) => (it == null ? 0 : it.asMillis() + 1);
			const { min, max } = it.start?.live ?? {};
			const end = it.end ?? 2n ** 64n - 1n;
			const order = it.order === "ascending" ? 0 : 1;
			const least = min == null ? -1 : min.asMillis();
			const place = it.start === undefined ? [0, end] : start ? [1, it.start] : [2, 0, least, end];
			return {
				place: [-(it.priority ?? 0), -order, ...place],
				words: [...(start ?? [3, some(min), some(max)]), it.end === undefined ? 0 : it.end + 1n, (it.priority ?? 0) + 128, order],
			};
		});
		all.sort((one: any, two: any) => {
			const at = one.place.findIndex((it: any, index: number) => it != two.place[index]);
			return at < 0 ? 0 : one.place[at] < two.place[at] ? -1 : 1;
		});
		tell(all.length);
		for (const it of all) for (const word of it.words) tell(word);
		// For how long the most patient one waits. That is `Subscription::widest` in Rust, and has no name here.
		const widths = (sum?.ranges ?? []).map((it: any) => it.start?.live?.max?.asMillis() ?? Infinity);
		const widest = Math.max(0, ...widths);
		tell(sum === undefined ? 1 : widest === Infinity ? 0 : widest + 1);
	}
};

const datagrams: Script = async (bytes, tell) => {
	const at = reads(bytes);
	const track = new Datagrams("datagrams", {});
	const readers: any[] = [];
	/** What is there now, which only a promise says. So a copy of the reader asks first. */
	const poll = async (reader: any) => {
		let found: any;
		const probe = reader.clone();
		const waits = probe.recv().then(
			(it: any) => (found = { it }),
			(error: unknown) => (found = { error }),
		);
		await settle();
		if (!found) {
			probe.close();
			await waits;
			return "waits";
		}
		probe.close();
		return reader.recv().then(
			(it: any) => it ?? "ends",
			() => "fails",
		);
	};
	for (let step = 0; step < bytes.length; ) {
		const [op, more] = [at(step), at(step + 1)];
		step += 2;
		tell(op, more);
		const count = readers.length;
		const reader = readers[more % Math.max(1, count)];
		const kind = op % 16;
		if (kind < 4) {
			const payload = new Uint8Array(kind === 3 ? more * 256 : more % 8).fill(step % 251);
			let sent = 1;
			try {
				track.write({ timestamp: Timestamp.unscaled(step), payload });
			} catch {
				sent = 0;
			}
			tell(20, sent);
		} else if (kind < 6 && count < 8) {
			// In Rust, nobody reads a track that ended. Here, one who does is told so.
			const isOpen = track.closed.peek() === undefined;
			const added = more % 4 === 0 ? hooks.observeDatagrams(track) : track.consume();
			if (more % 4 > 0) added.setPriority((more % 4) - 2);
			readers.push(isOpen ? added : undefined);
		} else if (kind === 6) {
			await clock.advance(Duration.millis(more % 32));
		} else if (kind === 7) {
			reader?.setPriority((more >> 4) - 8);
		} else if (kind === 8 && count > 0) {
			reader?.close();
			readers[more % count] = undefined;
		} else if (kind === 9 && more % 8 === 0) {
			track.finish();
		} else if (kind === 10 && more % 8 === 0) {
			track.close();
		} else if (kind > 10 && reader) {
			for (let left = (more >> 5) + 1; left > 0; left--) {
				const found = await poll(reader);
				if (typeof found === "string") {
					tell(found === "waits" ? 6 : found === "ends" ? 7 : 8, 0);
					break;
				}
				tell(1, found.timestamp.value);
				tell(found.payload.length, found.payload[0] ?? 0);
			}
		}
		const priority = track.priority.peek();
		tell(21, priority === undefined ? 0 : priority + 129);
	}
	for (const it of readers) it?.close();
};

/** Groups that come late or never, the times of their frames, and ordered readers that give up on them. */
const late: Script = async (bytes, tell) => {
	const at = reads(bytes);
	const [widest, usual, head, most] = [24, 2, 6, 2 ** 53];
	const ticks = (count: number) => Duration.millis(Math.max(0, count * 1000 - 500));
	const within = (budget: number, end?: number) => ({
		ranges: [{ start: { live: { min: null, max: ticks(budget) } }, end: end === undefined ? undefined : BigInt(end) }],
	});
	const age = at(5) >= 192 ? (at(5) % 32) + 1 : undefined;
	const track = new Producer("late", { timescale: Timescale(1), maxAge: age === undefined ? null : ticks(age) });
	// Groups that nobody reads stay.
	hooks.poolTrack(track, new Pool());
	hooks.receiveTrack(track);
	hooks.answerEdge(track);
	const readers = [0, 1, 2, 3].map((index) => {
		const budget = at(index === 0 ? 4 : index) % widest;
		const end = index === 3 && at(0) < 128 ? at(0) : undefined;
		const groups = track.subscribe(within(budget, end)).ordered();
		return { groups, budget, end, waits: false, now: undefined as any };
	});
	type Reader = (typeof readers)[number];
	const create = (key: number) => hooks.createEmpty(track, BigInt(key));
	const make = (key: number, came: number, isNext = false) => ({
		key,
		high: key,
		isDropped: false,
		cameAgain: false,
		hasEnd: false,
		isNext,
		start: undefined as number | undefined,
		came,
		group: create(key) as any,
	});
	type Made = ReturnType<typeof make>;
	// The first key after a group, which may touch it: see `received`.
	const free = (it: Made) => (!it.hasEnd && it.high > it.key && it.start !== undefined && it.high > it.start ? it.high : it.high + 1);
	const works = (run: () => void) => {
		try {
			run();
			return true;
		} catch {
			return false;
		}
	};
	const write = (it: Made, time: number) => {
		if (!it.group) return false;
		const frame = { timestamp: new Timestamp(time, Timescale(1)), payload: new Uint8Array([120]) };
		const isRight = works(() => it.group.writeFrame(frame));
		if (isRight) {
			it.high = Math.max(time, it.key);
			it.start ??= time;
		}
		return isRight;
	};
	const finishAt = (it: Made, end: number) => {
		const group = it.group;
		it.group = undefined;
		const isRight = works(() => group.finishAt(BigInt(end)));
		// In Rust, one that isn't right drops the group.
		if (!isRight) group.abort();
		if (isRight && end > it.key + 1) hooks.skipTrackGroups(track, BigInt(it.key + 1), BigInt(end));
		it.isDropped = !isRight;
		it.hasEnd = isRight;
		if (isRight) it.high = Math.max(it.high, Math.max(1, end) - 1);
		return isRight;
	};
	const next = async (it: Reader): Promise<boolean> => {
		it.waits = false;
		for (;;) {
			await settle();
			if (!it.now) {
				let item: any;
				try {
					item = it.groups.tryNextItem();
				} catch {
					tell(8, 0);
					return false;
				}
				if (item?.kind === "gap") continue;
				if (item?.kind === "group") {
					tell(1, item.group.start);
					it.now = item.group;
					return true;
				}
				it.waits = item === undefined;
				tell(it.waits ? 6 : 7, 0);
				return false;
			}
			const group = it.now;
			const frame = group.tryReadFrame();
			if (frame) {
				tell(2, frame.timestamp.value);
				continue;
			}
			const isLate = !group.done && group.isLate();
			if (!group.done) {
				it.waits = true;
				tell(6, 0);
				return false;
			}
			const why = group.closed.peek();
			const isOld = isLate || (why instanceof StreamError && why.code === StreamCode.Old);
			tell(isOld ? 4 : why instanceof Error ? 11 : 3, group.start);
			it.now = undefined;
			return true;
		}
	};
	const made = [make(0, 0)];
	let [now, grace, low, isOpen] = [0, most, most, false];
	for (let step = head; step < bytes.length; ) {
		const [op, more] = [at(step), at(step + 1)];
		step += 2;
		tell(op, more);
		const patient = Math.min(age ?? most, ...[Math.max(...readers.map((it) => it.budget))]);
		grace = Math.min(grace, patient === 0 ? usual : patient);
		const last = readers[3];
		low = Math.min(low, last.end ?? most);
		const nextKey = made[made.length - 1].high + 1;
		const open = made.flatMap((it, index) => (it.group ? [index] : []));
		const chosen = open.length > 0 ? open[open.length - 1 - ((more % 16) % open.length)] : undefined;
		const it = chosen === undefined ? undefined : made[chosen];
		const above = chosen === undefined ? undefined : made[chosen + 1];
		const kind = op % 16;
		if (kind < 3) {
			const key = (kind === 1 ? free(made[made.length - 1]) : nextKey) + (kind === 0 ? 0 : more % 8);
			const isNext = kind === 2 && more % 4 > 1;
			if (isNext && key > nextKey) hooks.skipTrackGroups(track, BigInt(nextKey), BigInt(key));
			const added = make(key, now, isNext);
			made.push(added);
			if (more < 192) tell(22, write(added, key + ((more >> 3) % 4)) ? 1 : 0);
		} else if (kind < 5) {
			for (const it of readers) await next(it);
			const key = Math.max(0, nextKey - (more % 32) - 1);
			let index = made.findIndex((it) => it.key >= key);
			if (index < 0) index = made.length;
			const later = made.slice(index);
			const there = made[index];
			const isFree = there !== undefined && there.key !== key && !there.isNext;
			const isSettled =
				later.length > 0 &&
				now >= Math.min(...later.map((it) => it.came)) + grace &&
				last.end !== undefined &&
				key <= last.end &&
				last.end < there.key;
			if (there?.key === key && there.isDropped) {
				if (made.slice(0, index).some((it) => it.hasEnd)) continue;
				if (made[index + 1] && made[index + 1].key <= there.high) continue;
				const end = last.end;
				if (end !== undefined && key <= end && !later.some((it) => it.key <= end && !it.isDropped)) continue;
				there.group = create(key);
				there.isDropped = false;
				there.cameAgain = true;
				there.start = undefined;
				tell(21, key);
				tell(22, write(there, there.high) ? 1 : 0);
			} else if (later.some((it) => it.isDropped) || isSettled) {
			} else if (isFree && (index === 0 || free(made[index - 1]) <= key)) {
				const added = make(key, now);
				made.splice(index, 0, added);
				tell(20, key);
				if (more < 192) tell(22, write(added, key) ? 1 : 0);
			}
		} else if ((kind === 9 || kind === 10 || kind === 14) && chosen === 0) {
		} else if ((kind === 10 || kind === 14) && it && it.key > low) {
		} else if ((kind === 10 || kind === 14) && made.slice(0, chosen).some((it) => it.cameAgain && !it.isDropped)) {
		} else if (kind < 8) {
			if (it) tell(22, write(it, Math.min(it.high + (more >> 4), above?.key ?? most)) ? 1 : 0);
		} else if (kind === 8) {
			it?.group.finish();
			if (it) it.group = undefined;
		} else if (kind === 9) {
			if (it) tell(22, finishAt(it, Math.min(it.high + (more >> 4), above?.key ?? most)) ? 1 : 0);
		} else if (kind === 10) {
			it?.group.abort();
			if (it) {
				it.group = undefined;
				it.isDropped = true;
			}
		} else if (kind === 14) {
			if (it && chosen !== undefined) {
				let time = Math.max(0, nextKey + 4 - (more >> 5) * 2);
				const later = made.slice(chosen + 1);
				const isWrong = later.some((it) => it.start !== undefined && it.start < time);
				if (more % 32 >= 24 && (later.some((it) => it.isDropped || it.cameAgain) || !isWrong)) {
					time = Math.min(time, later[0]?.key ?? most);
				}
				tell(22, (more % 32 < 24 ? write(it, time) : finishAt(it, time)) ? 1 : 0);
			}
		} else if (kind === 11) {
			now += more % 16;
			await clock.advance(Duration.millis((more % 16) * 1000));
		} else if (kind === 15) {
			const before = Math.max(...readers.map((it) => it.budget));
			const reader = readers[more % 8 < 6 ? more % 3 : 3];
			const isLast = reader === last;
			const own = reader.budget;
			if (!isLast) reader.budget = (more >> 3) % widest;
			const after = Math.max(...readers.map((it) => it.budget));
			const others = readers.some((it) => it !== reader && it.waits);
			const reopens = !isLast && after > before && now >= grace;
			if ((isLast && isOpen) || (reopens && last.end !== undefined) || (after < before && others)) {
				reader.budget = own;
				continue;
			}
			isOpen ||= reopens;
			if (more % 8 >= 6) reader.end = more >> 3 !== 31 ? Math.max(0, nextKey + ((more >> 3) % 16) - 8) : undefined;
			reader.groups.update(within(reader.budget, reader.end));
		} else {
			for (let left = (more >> 4) + 1; left > 0 && (await next(readers[more % 4])); left--);
		}
	}
	for (const it of made) {
		works(() => it.group?.finish());
		it.group = undefined;
	}
	await clock.advance(Duration.millis(2 * widest * 1000));
	for (const it of readers) {
		for (let left = 4 * bytes.length; left > 0 && (await next(it)); left--);
	}
};

const scripts: Record<string, Script> = { asked, datagrams, late };

let clock: any;
async function run(script: Script, bytes: Uint8Array): Promise<bigint[]> {
	clock = new Manual();
	const installed = clock.install();
	const words: bigint[] = [];
	try {
		await script(bytes, (...it) => {
			for (const word of it) words.push(BigInt(word));
		});
	} finally {
		installed.close();
	}
	return words;
}

/** `late`'s answers without the frames that a reader took right before it heard that their group was dropped. */
function undrained(words: bigint[]): bigint[] {
	const kept: bigint[] = [];
	for (let at = 0; at < words.length; at += 2) {
		while ((words[at] === 4n || words[at] === 11n) && kept.at(-2) === 2n) kept.splice(-2);
		kept.push(words[at], words[at + 1]);
	}
	return kept;
}

/** A script of `late` whose groups come from a session, for here all of a track do that a session feeds. */
function received(line: string): string {
	const bytes = Buffer.from(line.padEnd(12, "0"), "hex");
	bytes[5] |= 32;
	return bytes.toString("hex");
}

const recorded = readFileSync(new URL("../../rattle/moq_track/moq.txt", import.meta.url), "utf8");
let seed = 1n;
const random = () => {
	seed = (seed * 6364136223846793005n + 1442695040888963407n) % 2n ** 64n;
	return Number(seed >> 56n);
};
for (const [name, script] of Object.entries(scripts)) {
	if (only && name !== count) continue;
	const lines = only ? [only] : recorded.split("\n").flatMap((it) => (it.startsWith(`${name} `) ? [it.split(" ")[1]] : []));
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
		if (name === "datagrams") wanted = wanted.slice(0, -2);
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
