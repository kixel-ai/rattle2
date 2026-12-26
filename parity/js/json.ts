import { Encoder, Decoder } from "../../.tmp/json/moq/js/json/src/snapshot/index.ts";
import * as Window from "../../.tmp/json/moq/js/json/src/window/index.ts";
import * as Stream from "../../.tmp/json/moq/js/json/src/stream/index.ts";
import { canonical } from "./cores.ts";

const utf8 = new TextEncoder();
const text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const encode = (value) => utf8.encode(JSON.stringify(value));
const limit = 0xffffffffn;

// The public Wasm API takes the same document blocks as json/src/block.rs.
// Sort by UTF-8 bytes, including for numeric-looking keys and non-BMP text.
function block(value, key = "") {
	let tag, data = new Uint8Array();
	if (value === null) tag = 0;
	else if (typeof value === "boolean") tag = value ? 2 : 1;
	else if (typeof value === "number") {
		const number = new DataView(new ArrayBuffer(8));
		if (Number.isSafeInteger(value)) {
			tag = value < 0 ? 4 : 3;
			number.setBigInt64(0, BigInt(value), true);
		} else {
			tag = 5;
			number.setFloat64(0, value, true);
		}
		data = new Uint8Array(number.buffer);
	} else if (typeof value === "string") {
		tag = 6;
		data = utf8.encode(value);
	} else {
		tag = Array.isArray(value) ? 7 : 8;
		const parts = tag === 7 ? value.map((it) => block(it)) :
			Object.keys(value).sort((a, b) => {
				const x = utf8.encode(a), y = utf8.encode(b);
				for (let i = 0; i < Math.min(x.length, y.length); i++) if (x[i] !== y[i]) return x[i] - y[i];
				return x.length - y.length;
			}).map((name) => block(value[name], name));
		data = new Uint8Array(parts.reduce((n, part) => n + part.length, 0));
		let at = 0;
		for (const part of parts) { data.set(part, at); at += part.length; }
	}
	const name = utf8.encode(key);
	const out = new Uint8Array(8 + name.length + data.length);
	const header = new DataView(out.buffer);
	header.setUint32(0, name.length | tag << 28, true);
	header.setUint32(4, data.length, true);
	out.set(name, 8);
	out.set(data, 8 + name.length);
	return out;
}

export function jsonCases(api, lines, measure) {
	const { Encoder: writer, Decoder: reader } = api.moq_json;
	const { WindowWriter: window, WindowReader: follow, StreamReader: stream } = api.moq_json_window;
	const { split } = api;
	function ok(result) {
		const { tag, fields } = split(result);
		if (tag !== "Ok")
			throw new Error("JSON " + split(fields[0]).tag);
		return fields[0];
	}
	function some(option) {
		return split(option).fields[0];
	}
	// Read the exposed rest slice as document members. Returning a GC-backed
	// iterator to next_member/next_element currently fails at the Wasm boundary.
	function list(rest, object = false) {
		const bytes = Uint8Array.from(api.copyOut(split(rest).fields[0]));
		const view = new DataView(bytes.buffer);
		const items = [];
		for (let at = 0; at < bytes.length;) {
			const length = view.getUint32(at, true) & 0xfffffff;
			const start = at + 8 + length;
			const end = start + view.getUint32(at + 4, true);
			if (end > bytes.length || (!object && length)) throw new Error("invalid document member");
			const key = text.decode(bytes.subarray(at + 8, start));
			const child = new Uint8Array(8 + end - start);
			child.set(bytes.subarray(at, at + 8));
			child.fill(0, 0, 3);
			child[3] &= 0xf0;
			child.set(bytes.subarray(start, end), 8);
			const item = value(ok(api.moq_json.read(api.copy(child))));
			items.push(object ? [key, item] : item);
			at = end;
		}
		return object ? Object.fromEntries(items) : items;
	}
	function value(handle) {
		const { tag, fields: [it] } = split(handle);
		switch (tag) {
			case "Null":
				return null;
			case "Boolean":
				return it;
			case "Unsigned":
				return Number(it);
			case "Negative":
				return Number(BigInt.asIntN(64, it));
			case "Float": {
				const bits = new DataView(new ArrayBuffer(8));
				bits.setBigUint64(0, it);
				return bits.getFloat64(0);
			}
			case "String":
				return text.decode(Uint8Array.from(api.copyOut(it)));
			case "Array":
				return list(it);
			case "Object":
				return list(it, true);
			default:
				throw new Error(tag);
		}
	}
	function frame(handle, isWindow) {
		if (!isWindow)
			return value(handle);
		const { tag, fields: [a, b, rest, last] } = split(handle);
		if (tag === "Push")
			return { push: value(a) };
		if (tag === "Pop")
			return { pop: Number(a) };
		if (tag !== "Group")
			throw new Error(tag);
		const records = list(rest), entry = some(last);
		if (entry)
			records.push(value(entry));
		return { offset: Number(a), ...a === b ? {} : { start: Number(b) }, records };
	}
	function wasm([first, flag, third, fourth]) {
		const isWindow = first === "window";
		const codec = isWindow ? window : writer;
		const state = isWindow ? window.new(limit, flag, third === null ? api.types.Option_u64.make("None", {}) : api.types.Option_u64.make("Some", { _0: BigInt(third) })) : writer.new(BigInt(first), flag);
		const dest = isWindow ? follow.new(limit, limit) : reader.new(limit);
		return (isWindow ? fourth : third).map(([op, it]) => {
			if (op === "reset") {
				codec.reset(state);
				return "reset";
			}
			let key;
			if (op === "restate") {
				if (!codec.restate(state) && !isWindow)
					return "nothing";
				key = true;
			} else {
				const staged = isWindow ? op.endsWith("pop") ? some(window.pop(state, BigInt(it))) : ok(window.push(state, api.copy(block(it)))) : some(ok(writer.update(state, api.copy(block(it)))));
				api.end();
				if (!staged)
					return "nothing";
				key = split(staged).tag === (isWindow ? "Restate" : "Snapshot");
			}
			for (;; ) {
				const payload = frame(some(codec.frame(state)), isWindow);
				api.end();
				const offer = split(codec.offer(state, BigInt(encode(payload).length))).tag;
				if (offer === "Instead") {
					key = true;
					continue;
				}
				if (offer === "TooLarge")
					return "large";
				if (offer !== "Send")
					throw new Error(offer);
				if (op.startsWith("lose"))
					return [key, payload];
				if (!codec.commit(state))
					throw new Error("JSON commit");
				const input = api.copy(block(payload));
				let decoded;
				if (isWindow) {
					const change = split(ok((key ? follow.header : follow.op)(dest, input))).fields;
					const fresh = split(change[5]);
					const records = fresh.tag === "Many" ? list(fresh.fields[0]) : [value(fresh.fields[0])];
					decoded = [Number(follow.front(dest)), Number(follow.end(dest)), records];
				} else {
					ok((key ? reader.snapshot : reader.delta)(dest, input));
					decoded = value(some(reader.value(dest)));
				}
				api.end();
				return [key, payload, decoded];
			}
		});
	}
	function js([first, flag, third, fourth]) {
		const isWindow = first === "window";
		const encoder = isWindow ? new Window.Encoder({ ops: flag, checkpointRecords: third ?? undefined }) :
			new Encoder({ maxGroupBytes: first, deltas: flag });
		const decoder = isWindow ? new Window.Decoder() : new Decoder();
		let group;
		return (isWindow ? fourth : third).map(([op, it]) => {
			if (op === "reset") { encoder.reset(); return "reset"; }
			let sent;
			try {
				sent = op === "restate" ? encoder.snapshot() : isWindow ? encoder[op.replace("lose ", "")](it) : encoder.update(it);
			} catch (error) {
				if (error.name === "FrameTooLarge") return "large";
				throw error;
			}
			if (!sent) return "nothing";
			const { keyframe, payload } = sent;
			const result = [keyframe, JSON.parse(text.decode(payload))];
			if (op.startsWith("lose")) return result;
			sent.commit();
			if (isWindow) {
				if (keyframe) group = decoder.group();
				group.decode(payload);
				const records = [];
				for (let event = decoder.next(); event; event = decoder.next()) if (event.push) records.push(event.push.value);
				result.push([decoder.range.start, decoder.range.end, records]);
			} else {
				decoder[keyframe ? "snapshot" : "delta"](payload);
				result.push(decoder.value);
			}
			return result;
		});
	}
	const read = (entries) => {
		const state = stream.new(limit);
		return entries.map((it) => {
			const [index, entry] = split(ok(stream.read(state, api.copy(block(it))))).fields;
			const result = [Number(index), value(entry)];
			api.end();
			return result;
		});
	};
	const decode = (entries) => {
		const decoder = new Stream.Decoder();
		return entries.map((it, i) => [i, decoder.decode(encode(it))]);
	};
	const scripts = { snapshot: [], window: [], stream: [] };
	let oversized = 0;
	for (const [i, line] of lines.trimEnd().split("\n").entries()) {
		// The fixture producer alternates pairs with JS numbers and pairs with Rust-only numbers.
		if (i % 4 >= 2) continue;
		const [script, answers] = JSON.parse(line);
		const kind = typeof script[0] === "number" ? "snapshot" : script[0];
		if (kind === "stream") {
			const entries = script[1];
			if (canonical(read(entries)) !== canonical(decode(entries))) throw new Error("stream " + line);
			scripts.stream.push(entries);
			continue;
		}
		// Separate raw JSON parse probes target the text layer above the binary block API.
		// After a refused oversized snapshot the JS encoder forces a new group.
		if (kind === "snapshot") {
			const end = answers.findIndex(([sent]) => sent === "large");
			if (end >= 0) oversized++;
			script[2] = script[2].slice(0, end < 0 ? undefined : end + 1).filter(([op]) => op !== "snapshot" && op !== "delta");
		}
		const ours = wasm(script), theirs = js(script);
		if (canonical(ours) !== canonical(theirs)) throw new Error(canonical({ script, ours, theirs }).slice(0, 2500));
		scripts[kind].push(script);
	}
	for (const [kind, inputs] of Object.entries(scripts)) {
		if (kind === "stream") measure(kind, inputs, read, decode);
		else measure(kind, inputs, wasm, js);
	}
	return "JSON " + Object.entries(scripts).map(([kind, inputs]) => inputs.length + " " + kind).join(", ") +
		" scripts (" + oversized + " stop at oversized snapshot)";
}
