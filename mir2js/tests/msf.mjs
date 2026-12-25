// What `cases.rt` and `api.rt` of moq_msf do with a line of `cases.txt`, by calls of its exports.
//
// `mir2js` refuses the functions there that make a float of its bits, as a NaN may lose some. These take the bits as they are in a
// line of `calls.txt`, so Rattle's interpreter still answers for each export. `call` takes and gives JSON as such a line has it.

import { digitsOf } from "./values.mjs";

const lines = (bytes) => {
	try {
		return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes).split("\n");
	} catch {
		return [""];
	}
};

/** The parts of a line, as `Parts` gives them. */
function fields(line) {
	const all = line.split("\t");
	const at = (i) => all[i] ?? "";
	return { at, option: (i) => (at(i).startsWith("=") ? at(i).slice(1) : null), number: (i, bits) => parsed(at(i), bits) };
}

/** `str::parse` for an integer without a sign. One past 32 bits is a string in JSON. */
function parsed(text, bits) {
	if (!/^\+?[0-9]+$/.test(text) || BigInt(text.replace("+", "")) >> BigInt(bits)) return null;
	const it = BigInt(text.replace("+", ""));
	return bits > 32 ? String(it) : Number(it);
}

const same = (got, want, what) => {
	if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${what} gave ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
};

/** `DuplicateEntry` as "duplicate entry". */
const reason = (name) => name.replace(/(?!^)[A-Z]/g, " $&").toLowerCase();

const put = (name, value) => `${name} ${value}\n`;
const option = (name, value) => (value === null ? put(name, "") : `=${put(name, value)}`);
const number = (name, value) => put(name, value ?? "none");
const yes = (name, value) => put(name, value ? "yes" : "no");

const SECTIONS = { Video: "video", Audio: "audio", Text: "text" };

function tracks(call, bytes) {
	const [base, ...rest] = lines(bytes);
	const all = rest.map((line) => {
		const { at, option, number } = fields(line);
		const [packaging, codec, channels, group] = [at(2), option(4), number(5, 8), number(11, 64)];
		const nanos = group === null ? null : call("read_group", { Whole: group });
		return {
			name: at(0),
			namespace: option(1),
			packaging,
			role: option(3),
			codec,
			has_init: channels !== null,
			width: number(8, 32),
			height: number(9, 32),
			framerate: number(10, 64),
			samplerate: number(6, 32),
			channel_config: option(7),
			derived: channels !== null && (packaging === "cmaf" || codec === "opus") ? [48000, channels] : null,
			group: nanos === null ? null : call("write_group", nanos),
		};
	});
	const packagings = all.map((it) => call("Packaging::parse", it.packaging));
	const fit = call(
		"renditions_fit",
		all.map((it, i) => [it.role !== null, packagings[i]]),
	);
	if (!fit) return yes("fit", fit);
	const { Ok: listed, Err: refused } = call("list", all, base);
	if (refused !== undefined) return yes("fit", fit) + put("refused", reason(refused.reason));

	const shown = [];
	listed.tracks.forEach((it, i) => {
		const own = all[i];
		// The interpreter ran this one only within `list`, whose answer it gave.
		const isText = own.codec !== null && call("is_text_codec", own.codec);
		if (it === null) {
			const isLast = !all.slice(i + 1).some((later) => later.name === own.name);
			if (isLast && own.role !== null && call("Role::parse", own.role) === "Unknown") same(isText, false, "is_text_codec");
			return;
		}
		if (it.kind === "Text" && call("Role::parse", own.role) === "Unknown") same(isText, true, "is_text_codec");
		// So with this one.
		if (it.audio !== null) same(call("audio", own.samplerate, own.channel_config, own.derived), { Ok: it.audio }, "audio");
		const container = call("Packaging::is_container", it.packaging) ? call("Packaging::name", it.packaging) : null;
		const text = [
			put(SECTIONS[it.kind], own.name),
			put("container", container ?? "unknown"),
			option("broadcast", it.broadcast),
			number("framerate", it.framerate),
			number("samplerate", it.audio?.[0]),
			number("channels", it.audio?.[1]),
		];
		shown.push({ order: Object.keys(SECTIONS).indexOf(it.kind), name: new TextEncoder().encode(own.name), text: text.join("") });
	});
	shown.sort((a, b) => a.order - b.order || compared(a.name, b.name));
	return yes("fit", fit) + shown.map((it) => it.text).join("") + number("interval", listed.join_interval);
}

/** The order of Rattle's strings, which is that of their bytes. */
function compared(a, b) {
	const at = a.findIndex((it, i) => it !== b[i]);
	return at === -1 || at >= b.length ? a.length - b.length : a[at] - b[at];
}

function inits(call, bytes) {
	const [entries, wired] = [[], []];
	for (const line of lines(bytes)) {
		const { at, option } = fields(line);
		if (at(0) === "e") entries.push({ id: at(1), kind: at(2), data: at(3) });
		else if (at(0) === "t") wired.push({ data: option(1), reference: option(2) });
	}
	const { Ok: all, Err: refused } = call("read", entries, wired);
	if (refused !== undefined) return put("refused", "invalid");
	const written = call("write", all);
	const rows = [
		...written.entries.map((it) => `${it.id}\t${it.kind}\t${it.data}\t\n`),
		...written.tracks.map((it) => `${it.data ?? "-"}\t${it.reference ?? "-"}\n`),
	];
	return all.map((it) => option("has", it)).join("") + rows.join("");
}

/** The same, which `run_inits` gives too. */
function initsTwice(call, bytes) {
	const text = inits(call, bytes);
	same(call("run_inits", digitsOf(bytes)), text, "run_inits");
	return text;
}

function values(call, bytes) {
	const [text, other = "", last = ""] = lines(bytes);
	const { Ok: placed, Err: nowhere } = call("place", text, other);
	const digits = (last.codePointAt(0) < 128 ? parsed(last.slice(1), 64) : null) ?? "0";
	const read = last.startsWith("w") ? { Whole: digits } : { Float: digits };
	const group = call("read_group", read);
	return [
		put("packaging", call("Packaging::name", call("Packaging::parse", text)) ?? text),
		put("role", call("Role::name", call("Role::parse", text)) ?? text),
		yes("reserved", call("is_reserved", text)),
		nowhere === undefined ? option("place", placed) : put("nowhere", reason(nowhere)),
		yes("version", call("reads_version", read)),
		number("group", group),
		group === null ? "" : number("written", call("write_group", group)),
		number("writes", call("write_group", String(BigInt(digits) * 1_000_003n))),
	].join("");
}

/** `hash` of `main.rt`. */
function hash(text) {
	let hash = 1n;
	for (const it of new TextEncoder().encode(text)) hash = BigInt.asUintN(64, hash * 31n + BigInt(it));
	return hash;
}

const hashed = (run) => (call, bytes) => hash(run(call, bytes));

/** By the name of the function that it stands for. */
export const scripts = { tracks_cases: hashed(tracks), inits_cases: hashed(initsTwice), values_cases: hashed(values) };
