import { Reader, Writer } from "../../.tmp/auth/moq/js/net/src/stream.ts";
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
function fields(kind, it) {
	switch (kind) {
		case "Group": return { subscribe: String(it.subscribe), key: String(it.key), frame_start: String(it.frameStart) };
		case "Datagram": return {
			subscribe: String(it.subscribe), sequence: optional(it.sequence), timestamp: String(it.timestamp), payload: hexOf(it.payload),
		};
		case "Probe": return { bitrate: optional(it.bitrate), rtt: optional(it.rtt) };
		case "AuthError": return { code: String(it.code), reason: it.reason };
		default: throw new Error(kind);
	}
}

// moq/js uses a u32 for the error code and JS numbers for some varints.
function wide(it) {
	return Number(it.code) > 0xffffffff ||
		[it.bitrate, it.rtt, it.frame_start].some((v) => Number(v) > Number.MAX_SAFE_INTEGER);
}

async function encode(draft, kind, it) {
	const number = (v) => v === null ? undefined : Number(v);
	if (kind === "Datagram") {
		const sequence = it.sequence === null ? undefined : BigInt(it.sequence);
		return new Datagram(BigInt(it.subscribe), sequence, BigInt(it.timestamp), bytesOf(it.payload)).encode(draft);
	}
	const msg = kind === "Group" ? new Group({ subscribe: BigInt(it.subscribe), key: BigInt(it.key), frameStart: Number(it.frame_start) }) :
		kind === "Probe" ? new Probe({ bitrate: number(it.bitrate), rtt: number(it.rtt) }) : new AuthError(Number(it.code), it.reason);
	const bytes = await Writer.collect(draft, (writer) => msg.encode(writer, draft));
	// js/net includes the reply type. moq_wire gets the kind out of band.
	if (kind !== "AuthError") return bytes;
	if (bytes[0] !== AuthError.id) throw new TypeError("wrong AUTH_ERROR tag");
	return bytes.subarray(1);
}

export function checksForWeb(api, web, measure) {
	const datagrams = [];
	const wasm = ({ subscribe, timestamp, payload }) => {
		const version = api.moq_coding.Version.make("Lite07", {});
		const value = api.moq_wire.Datagram.make({
			subscribe, timestamp, sequence: api.types.Option_u64.make("None", {}), payload: api.types.Vec_u8.make(payload),
		});
		const result = api.split(api.moq_wire.write(version, api.moq_wire.Message.make("Datagram", { _0: value })));
		if (result.tag !== "Ok") throw new Error("datagram encoding failed");
		return api.copyOut(result.fields[0]);
	};
	const js = ({ subscribe, timestamp, payload, draft }) => new Datagram(subscribe, undefined, timestamp, payload).encode(draft);
	let reads = 0, accepted = 0, writes = 0, wider = 0, skipped = 0;
	return {
		async write({ version, message, answer }) {
			const { kind, ...body } = message;
			const result = web.invoke("moq_wire", "write", [version, { [kind]: body }]);
			const ours = "Ok" in result ? { bytes: result.Ok } : { error: [result.Err] };
			if (canonical(ours) !== canonical(answer)) throw new Error(JSON.stringify({ version, kind, result, answer }).slice(0, 500));
			if (version === "Kixel") return;
			const draft = Version["DRAFT_" + version.slice(-2)];
			if (!draft || !(kind in decoders)) throw new Error(version + " " + kind);
			if (wide(body)) { skipped++; return; }
			let theirs;
			try {
				theirs = hexOf(await encode(draft, kind, body));
			} catch (error) {
				if (error instanceof TypeError || error instanceof ReferenceError) throw error;
			}
			writes++;
			if (kind === "Datagram" && version === "Lite07" && answer.bytes) {
				const item = { subscribe: BigInt(body.subscribe), timestamp: BigInt(body.timestamp), payload: bytesOf(body.payload), draft };
				if (hexOf(wasm(item)) !== answer.bytes || hexOf(js(item)) !== answer.bytes) throw new Error("datagram timing input");
				datagrams.push(item);
			}
			if (theirs !== answer.bytes) throw new Error(JSON.stringify({ version, kind, answer, theirs, body }).slice(0, 350));
		},
		async read({ version, kind, bytes, answer }) {
			const result = web.invoke("moq_wire", "read", [version, kind, bytes]);
			if (answer) {
				const expected = answer.error ?
					{ Err: answer.error.length === 2 ? { TooLarge: { max: answer.error[1] } } : answer.error[0] } :
					{ Ok: { consumed: answer.consumed, message: { [kind]: withoutKind(answer.message, kind) } } };
				if (canonical(result) !== canonical(expected)) throw new Error(JSON.stringify({ version, kind, bytes, result, answer }).slice(0, 500));
			}
			if (version === "Kixel") return;
			const draft = Version["DRAFT_" + version.slice(-2)];
			if (!draft || !(kind in decoders)) throw new Error(version + " " + kind);
			const data = bytesOf(bytes);
			let got;
			try {
				got = kind === "Datagram" ? await Datagram.decode(data, draft) :
					await decoders[kind].decode(new Reader(undefined, data, draft), draft);
			} catch (error) {
				if (error instanceof TypeError || error instanceof ReferenceError) throw error;
			}
			reads++;
			if (result.Ok) accepted++;
			const ours = result.Ok?.message[kind];
			if (ours && !got && wide(ours)) { wider++; return; }
			if (canonical(ours) !== canonical(got && fields(kind, got)))
				throw new Error(JSON.stringify({ version, kind, bytes, result, got: got && fields(kind, got) }).slice(0, 500));
		},
		async finish(folder, host) {
			if (!reads || !accepted || !writes) throw new Error("missing wire corpus");
			measure("datagram", datagrams, wasm, js);
			let state = 1;
			const next = () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24;
			for (const version of ["Lite03", "Lite05", "Lite07"]) {
				for (const kind of Object.keys(decoders)) {
					for (let n = 0; n < 64; n++) {
						const bytes = hexOf(Uint8Array.from({ length: 1 + next() % 48 }, next));
						await this.read({ version, kind, bytes, answer: undefined });
					}
				}
			}
			return `wire ${reads} reads (${accepted} accepted, ${wider} wide), ${writes} writes (${skipped} wide excluded), ` +
				await qmux(api, folder, host, measure) + ", " + await traces(api, folder, host);
		},
	};
}

function withoutKind({ kind, ...body }, expected) {
	if (kind !== expected) throw new Error(kind + " instead of " + expected);
	return body;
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

async function qmux(api, folder, host, measure) {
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
	measure("varint", values.filter((v) => v <= VarInt.MAX),
		(v) => own.get(api.split(own.new(v)).fields[0]), (v) => VarInt.from(v).value);
	return values.length + " QMux integers";
}
