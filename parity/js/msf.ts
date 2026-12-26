import * as Catalog from "../../.tmp/msf/moq/js/msf/src/catalog.ts";
import { toHang } from "../../.tmp/msf/moq/js/watch/src/msf.ts";
import { bytesOf } from "../../mir2wasmgc/tests/replay.mjs";
import { canonical } from "./cores.ts";

const utf8 = new TextEncoder();
const text = new TextDecoder("utf-8", { fatal: true });
const raw = (value) => utf8.encode(JSON.stringify(value));
const track = (i) => ({ name: String(i), packaging: "loc" });

// The web core accepts structured fields. JS takes and returns serialized catalogs.
function decode([entries, tracks]) {
	const bytes = raw({
		version: Catalog.VERSION,
		initDataList: entries.map(({ id, kind, data }) => ({ id, type: kind, data })),
		tracks: tracks.map(({ data, reference }, i) => ({
			...track(i), initData: data ?? undefined, initRef: reference ?? undefined,
		})),
	});
	try {
		return { Ok: Catalog.decode(bytes).tracks.map((it) => it.initData ?? null) };
	} catch (error) {
		const message = error.message;
		if (message.includes("duplicate initData id")) return { Err: "DuplicateEntry" };
		if (message.includes("references missing initData")) return { Err: "MissingEntry" };
		if (message.includes("unsupported type")) return { Err: "UnknownEntry" };
		if (message.includes("conflicting initData")) return { Err: "Conflict" };
		throw error;
	}
}

function encode(inits) {
	const tracks = inits.map((it, i) => ({ ...track(i), initData: it ?? undefined }));
	const wire = JSON.parse(text.decode(Catalog.encode({ tracks })));
	return {
		entries: (wire.initDataList ?? []).map(({ id, type, data }) => ({ id, kind: type, data })),
		tracks: wire.tracks.map((it) => ({ data: it.initData ?? null, reference: it.initRef ?? null })),
	};
}

function script(hex) {
	const entries = [], tracks = [];
	const optional = (it = "") => it.startsWith("=") ? it.slice(1) : null;
	for (const line of text.decode(bytesOf(hex)).split("\n")) {
		const [op, a = "", b = "", c = ""] = line.split("\t");
		if (op === "e") entries.push({ id: a, kind: b, data: c });
		if (op === "t") tracks.push({ data: optional(a), reference: optional(b) });
	}
	return [entries, tracks];
}

export function msfCases(web, cases, catalogs, measure) {
	const read = (args) => {
		const result = web.invoke("moq_msf", "read", args);
		return result.Err ? { Err: result.Err.reason } : result;
	};
	const write = (inits) => web.invoke("moq_msf", "write", [inits]);
	const reads = [], writes = [], lists = [];
	let refused = 0;
	function check(input) {
		const result = read(input), other = decode(input);
		if (canonical(result) !== canonical(other)) throw new Error(canonical({ input, result, other }));
		if (result.Err) { refused++; return; }
		reads.push(input);
		if (canonical(write(result.Ok)) !== canonical(encode(result.Ok))) throw new Error("MSF write " + canonical(input));
		writes.push(result.Ok);
	}
	for (const line of cases.trimEnd().split("\n")) {
		const [name, hex] = line.split(" ");
		if (name === "inits_cases") check(script(hex));
	}
	const list = ({ tracks, base }) => {
		const result = web.invoke("moq_msf", "list", [tracks.map((it) => ({
			name: it.name, namespace: it.namespace ?? null, packaging: it.packaging, role: it.role ?? null,
			codec: it.codec ?? null, has_init: false, width: it.width ?? null, height: it.height ?? null,
			framerate: null, samplerate: it.samplerate ?? null, channel_config: it.channelConfig ?? null, derived: null, group: null,
		})), base]);
		if (result.Err) throw new Error(canonical({ tracks, result }));
		return result.Ok.tracks.map((it) => it && [it.kind.toLowerCase(), it.packaging.toLowerCase(), it.broadcast, it.audio]);
	};
	const hang = ({ tracks, base }) => {
		const catalog = toHang({ tracks }, base);
		return tracks.map(({ name }) => {
			for (const kind of ["audio", "video", "text"]) {
				const all = catalog[kind]?.renditions;
				if (!all || !Object.hasOwn(all, name)) continue;
				const it = all[name];
				return [kind, it.container.kind, it.broadcast ?? null, kind === "audio" ? [it.sampleRate, it.numberOfChannels] : null];
			}
			return null;
		});
	};
	for (const line of catalogs.trimEnd().split("\n")) {
		const { text, base, rust } = JSON.parse(line);
		if (rust.stage === "decode") continue;
		const wire = JSON.parse(text);
		check([(wire.initDataList ?? []).map(({ id, type, data }) => ({ id, kind: type, data })),
			(wire.tracks ?? []).map((it) => ({ data: it.initData ?? null, reference: it.initRef ?? null }))]);
		// Compare track selection without codec-specific init parsing, unsupported
		// containers or JS-only fractional sizes. Both sides see the same tracks.
		if (!rust.read) continue;
		const tracks = (wire.tracks ?? []).filter((it) => ["loc", "legacy", "raw", "cts"].includes(it.packaging) &&
			it.initData == null && it.initRef == null && it.framerate == null && it.codec && it.role &&
			[it.width, it.height, it.samplerate].every((n) => n == null || Number.isInteger(n) && n > 0 && n <= 0xffffffff) &&
			(it.role !== "audio" || it.samplerate && /^[1-9][0-9]*$/.test(it.channelConfig)));
		if (!tracks.length || new Set(tracks.map((it) => it.name)).size !== tracks.length) continue;
		const input = { tracks, base };
		const a = list(input), b = hang(input);
		if (canonical(a) !== canonical(b)) throw new Error(canonical({ input, a, b }));
		lists.push(input);
	}
	if (!refused) throw new Error("missing MSF refusals");
	measure("msfRead", reads, read, decode);
	measure("msfWrite", writes, write, encode);
	measure("msfList", lists, list, hang);
	return "MSF " + reads.length + " init reads and writes, " + refused + " refused, " + lists.length + " track lists";
}
