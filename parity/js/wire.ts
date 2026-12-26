// The same codec table and projection rules as moq-net's own corpus test.
// build.ts exposes the dispatch without the Bun test runner.
import { lite, ietf, liteVersions, ietfVersions, Reader, Writer, UnsafeInteger, announce }
	from "../../.tmp/net/moq/js/net/src/lite/corpus.test.ts";
import { Manual } from "../../.tmp/net/moq/js/clock/src/test.ts";
import { bytesOf, hexOf } from "../../mir2wasmgc/tests/replay.mjs";
import { canonical } from "./cores.ts";

export async function wire(api, lines, measure) {
	const core = api.moq_wire;
	function wasm({ method, draft, kind, bytes }) {
		const decoded = api.split(core[method](draft, kind, api.copy(bytes)));
		api.end();
		if (decoded.tag === "None") return null;
		const { consumed, written } = core.Decoded.split(decoded.fields[0]).fields;
		const encoded = api.split(written);
		return { consumed: Number(consumed), reencoded: encoded.tag === "None" ? null : hexOf(api.copyOut(encoded.fields[0])) };
	}
	async function js({ codec, version, bytes, row }) {
		const r = new Reader(undefined, bytes, version);
		let encode;
		try {
			encode = await codec(r, version, row);
		} catch (err) {
			if (err instanceof UnsafeInteger && row.integers === "u53") return "wide";
			if (err instanceof ReferenceError) throw err;
			if (err instanceof TypeError && !String(err.message).includes("encoded data was not valid")) throw err;
			if (row.result && row.comparison !== "routing") throw err;
			return null;
		}
		const consumed = bytes.length - (await r.readAll()).length;
		if (row.comparison.decode_only) return { consumed };
		try {
			return { consumed, reencoded: hexOf(await Writer.collect(version, encode)) };
		} catch (err) {
			if (err instanceof ReferenceError) throw err;
			if (err instanceof TypeError && !String(err.message).includes("encoded data was not valid")) throw err;
			return { consumed, reencoded: null };
		}
	}
	const roundTrips = { lite: [], ietf: [] };
	const kinds = new Set<string>();
	let streams = 0, messages = 0, wide = 0, projected = 0, only = 0, checked = 0, accepted = 0, refused = 0, routing = 0, rustOnly = 0;
	const installed = new Manual().install();
	try {
		for (const line of lines.trimEnd().split("\n")) {
			const [method, selectors, row] = JSON.parse(line);
			const bytes = bytesOf(row.hex);
			if (method === "announce") {
				const trace = api.split(core.announces(7, api.copy(bytes))).fields[0];
				const got = hexOf(api.copyOut(core.Trace.bytes(trace)));
				api.end();
				if (got !== selectors || canonical(await announce(bytes)) !== canonical({ events: row.events, consumed: row.consumed }))
					throw new Error("announcement " + line);
				streams++;
				continue;
			}
			messages++;
			const [v, k] = selectors;
			const isLite = method === "lite";
			const version = (isLite ? liteVersions : ietfVersions).get(row.version);
			const draft = isLite ? v % 7 + 1 : v === 23 ? 23 : 18 + v % 3 * 2;
			const kind = k % (isLite ? 33 : 27);
			const codec = (isLite ? lite : ietf)[row.message];
			const input = { method, draft, kind, bytes, row, codec, version };
			const ours = wasm(input);
			if (canonical(ours) !== canonical(row.result)) throw new Error("WasmGC " + line + " got " + canonical(ours));
			if (row.comparison === "rust_only") { rustOnly++; continue; }
			if (!codec || !version) throw new Error("missing codec " + line);
			kinds.add(method + "." + row.message);
			const theirs = await js(input);
			if (theirs === "wide") { wide++; continue; }
			if (row.comparison === "routing") routing++;
			else if (row.result === null) refused++;
			else accepted++;
			const want = row.comparison === "routing" ? null :
				ours && row.comparison.decode_only ? { consumed: ours.consumed } :
				ours && row.comparison.projected ? { ...ours, reencoded: row.comparison.projected.hex } : ours;
			if (canonical(theirs) !== canonical(want)) throw new Error("JS " + line + " got " + canonical(theirs));
			if (row.comparison.decode_only) only++;
			if (row.comparison.projected) projected++;
			if (ours?.reencoded != null && row.comparison === "exact") roundTrips[method].push(input);
			checked++;
		}
	} finally {
		installed.close();
	}
	// 33 Lite and 27 IETF selectors, less the five Rust-only messages.
	if (kinds.size !== 55 || !streams) throw new Error("incomplete codec corpus: " + [...kinds]);
	for (const [name, inputs] of Object.entries(roundTrips)) measure(name, inputs, wasm, js);
	return `${messages} codec cases (${checked} compared, ${accepted} accepted, ${refused} refused, ${routing} routing, ${rustOnly} Rust-only, ${only} decode-only, ${projected} projected, ${wide} u53-wide skipped), ${kinds.size} kinds, ${streams} announce streams`;
}
