import { Reader } from "../../.tmp/auth/moq/js/net/src/stream.ts";
import { Version } from "../../.tmp/auth/moq/js/net/src/lite/version.ts";
import { Datagram } from "../../.tmp/auth/moq/js/net/src/lite/datagram.ts";
import { Group } from "../../.tmp/auth/moq/js/net/src/lite/group.ts";
import { Probe } from "../../.tmp/auth/moq/js/net/src/lite/probe.ts";
import { AuthError } from "../../.tmp/auth/moq/js/net/src/lite/auth.ts";
import { VarInt } from "../../.tmp/auth/moq/js/qmux/src/varint.ts";
import { bytesOf, hexOf } from "../../mir2wasmgc/tests/replay.mjs";

export const canonical = (it: unknown) => JSON.stringify(it, (_, v) =>
	v && typeof v === "object" && !Array.isArray(v) ? Object.fromEntries(Object.entries(v).sort()) : v);

const optional = (value: unknown) => value === undefined ? null : String(value);
const decoders = { Group, Probe, Datagram, AuthError };
export function checksForWeb(api, web) {
	let reads = 0, accepted = 0, wide = 0;
	return {
		async read({version, kind, bytes, answer}) {
			if (version === "Kixel") return;
			const draft = Version["DRAFT_" + version.slice(-2)];
			if (!draft || !(kind in decoders)) throw new Error(version + " " + kind);
			const result = web.invoke("moq_wire", "read", [version, kind, bytes]);
			const data = bytesOf(bytes);
			let got;
			try {
				got = kind === "Datagram" ? await Datagram.decode(data, draft) :
					await decoders[kind].decode(new Reader(undefined, data, draft), draft);
			} catch (error) {
				if (error instanceof TypeError || error instanceof ReferenceError) throw error;
			}
			const msg = !got ? null : kind === "Group" ? {subscribe: String(got.subscribe), key: String(got.key), frame_start: String(got.frameStart)} :
				kind === "Datagram" ? {subscribe: String(got.subscribe), sequence: optional(got.sequence), timestamp: String(got.timestamp), payload: hexOf(got.payload)} :
				kind === "Probe" ? {bitrate: optional(got.bitrate), rtt: optional(got.rtt)} : {code: String(got.code), reason: got.reason};
			reads++;
			if (result.Ok) accepted++;
			const expected = answer.message && { ...answer.message };
			if (expected) delete expected.kind;
			if (result.Ok?.consumed !== answer.consumed || canonical(result.Ok?.message[kind]) !== canonical(expected))
				throw new Error(JSON.stringify({ version, kind, bytes, result, answer }).slice(0, 500));
			if (result.Ok && !got && Object.entries(result.Ok.message[kind]).some(([k,v]) =>
				k === "code" ? Number(v) > 0xffffffff : ["bitrate","rtt","frame_start"].includes(k) && Number(v) > Number.MAX_SAFE_INTEGER)) { wide++; return; }
			if (canonical(result.Ok?.message[kind] ?? null) !== canonical(msg))
				throw new Error(JSON.stringify({version,kind,bytes,result,msg,answer}).slice(0,500));
		},
		async finish(folder, host) {
			if (!reads || !accepted) throw new Error("missing wire corpus");
			return "wire " + reads + " accepted " + accepted + " wide " + wide + ", " + await qmux(api, folder, host) + ", " + await traces(api, folder, host);
		},
	};
}

// Each trace holds the replies and state written by the script as it runs.
// Comparing every byte checks intermediate states even when the end agrees.
async function traces(api, folder, host) {
	const lines = (await host.text(folder + "/traces.txt")).trimEnd().split("\n");
	const seen = new Set();
	let total = 0;
	for (const line of lines) {
		const [core, name, hex, expected] = line.split(" ");
		const input = api.copy(bytesOf(hex));
		const route = api.moq_route;
		const trace = core === "moq_route" ? route[name](input) : api.moq_track[name + "_trace"](input);
		const bytes = api.copyOut(core === "moq_route" ? route.Trace.bytes(trace) : trace);
		api.end();
		const want = bytesOf(expected);
		const at = bytes.findIndex((v, i) => v !== want[i]);
		if (at !== -1 || bytes.length !== want.length)
			throw new Error(name + " " + hex + " differs at trace byte " + (at === -1 ? bytes.length : at));
		seen.add(name);
		total += bytes.length;
		host.goes();
	}
	if (seen.size !== 13 || !total) throw new Error("missing trace families");
	return lines.length + " scripts, " + total + " trace bytes";
}

async function qmux(api, folder, host) {
	const { VarInt: own } = api.qmux;
	const values = [];
	for (const line of (await host.text(folder + "/qmux.txt")).trimEnd().split("\n")) {
		const {call, args} = JSON.parse(line);
		if (call === "VarInt::new" || call === "VarInt::from_u32") values.push(BigInt(args[0]));
	}
	if (!values.length) throw new Error("no recorded QMux integers");
	let state = 1n;
	for (let i = 0; i < 256; i++) {
		state = BigInt.asUintN(64, state * 6364136223846793005n + 1442695040888963407n);
		values.push(state, state >> 2n);
	}
	for (const value of values) {
		const got = api.split(own.new(value));
		let want;
		try { want = VarInt.from(value).value; }
		catch (error) { if (value <= VarInt.MAX) throw error; }
		if ((got.tag === "Some" ? own.get(got.fields[0]) : undefined) !== want) throw new Error("QMux " + value);
	}
	return values.length + " QMux integers";
}
