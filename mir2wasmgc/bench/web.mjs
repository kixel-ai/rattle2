// run.mjs web.mjs JSON
//
// Times MoQ's receive and publish loops through real streams and, in Chromium, real WebCodecs objects. JSON is `{ glue, mode, wire,
// mux, read }`: where the glue is, what to do, and the files of frames.mir, of `next_unit` and of `messages::read`, each by `js`
// for mir2js and `gc` for mir2wasmgc.
//
// `mode` is `time`, or `heap` for the same work between two full collections, whose `--trace-gc` lines run.py reads. Each workload
// first has every variant give the bytes that it should, or this throws. The variants of a workload take turns.
//
// - `none` has no codec: it knows each header already.
// - `js` is mir2js, on the bytes as they are.
// - `whole` lends mir2wasmgc all bytes, `header` only those of a header, and `linear` has each payload in the module's memory.
// - `+ transfer` gives an `EncodedVideoChunk` each buffer that the loop has made, and `+ byob` reads into one buffer again and again.
// - `+ reuse` copies each chunk of a stream to one buffer of JavaScript's, in the very loop that `linear` has for the module's memory.

const hasCodecs = typeof EncodedVideoChunk !== "undefined";
/** Two varints of 9 bytes. */
const HEAD = 18;
/** A datagram's type, subscription and timestamp. */
const DATAGRAM_HEAD = 27;
const EMPTY = new Uint8Array(0);
const VIDEO = { P8k: 8_192, P64k: 65_536, K256k: 262_144 };
const AUDIO = 200;
const DATAGRAM = 1_200;
/** What a stream's chunks have, in turn. They end anywhere in a header or a payload. */
const CHUNKS = [1_200, 16_384, 65_536, 37, 8_192, 4_096, 32_768];
/** What a reader of such a stream has room for. */
const ROOM = 65_536;
/** An AUTH_OK and a GOAWAY of moq-lite-07, by the number that `moq_wire::cases::lite` has for each. */
const MESSAGES = {
	16: [26, Uint8Array.from("000e010764656d6f2f6d650100c0ea60".match(/../g), (it) => Number.parseInt(it, 16))],
	64: [14, new TextEncoder().encode(`\x3f\x3e${"https://example.com/".padEnd(62, "relay")}`)],
};

/** How many bytes of `ArrayBuffer`s a loop made. */
let made = 0;
const fresh = (count) => {
	made += count;
	return new Uint8Array(count);
};

/** Bytes that no two frames share, and no start code. */
const content = (count, seed) => Uint8Array.from({ length: count }, (_, it) => ((it * 31 + seed * 17) % 251) + 4);

function varint(value) {
	if (value < 0x80) return [value];
	if (value < 0x4000) return [0x80 | (value >> 8), value & 0xff];
	if (value < 0x20_0000) return [0xc0 | (value >> 16), (value >> 8) & 0xff, value & 0xff];
	throw new Error(`no frame here has ${value}`);
}

const joined = (parts) => {
	const all = new Uint8Array(parts.reduce((sum, it) => sum + it.length, 0));
	parts.reduce((at, it) => (all.set(it, at), at + it.length), 0);
	return all;
};

// ---- What a loop calls. Each puts what it finds in `found`, whose `offset` is 0 if there is none.

const found = { first: 0, second: 0, offset: 0 };
const say = (it) => {
	found.first = Number(it[0]);
	found.second = Number(it[1]);
	found.offset = Number(it[2]);
};

/** `heads` is `[first, second, bytes]` of each header, in order. */
function none(heads) {
	let next = 0;
	const read = (bytes, at, end) => {
		const [first, second, own] = heads[next];
		found.offset = own.length <= end - at ? own.length : 0;
		if (found.offset === 0) return;
		found.first = first;
		found.second = second;
		next = (next + 1) % heads.length;
	};
	const write = (out) => {
		const own = heads[next][2];
		out.set(own);
		next = (next + 1) % heads.length;
		return own.length;
	};
	return { enter() {}, leave() {}, frame: read, datagram: read, putFrame: write, putDatagram: write };
}

function js(own) {
	return {
		enter() {},
		leave() {},
		frame: (bytes, at, end) => say(own.bench_frame(bytes, at, Math.min(HEAD, end - at))),
		datagram: (bytes, at, end) => say(own.bench_datagram(bytes, at, end - at)),
		putFrame: (out, first, size) => own.bench_put_frame(out, 0, HEAD, first, size, EMPTY, 0, 0),
		putDatagram: (out, first, second) => own.bench_put_datagram(out, 0, DATAGRAM_HEAD, first, second, EMPTY, 0, 0),
	};
}

function header(own, lender) {
	const room = new Uint8Array(DATAGRAM_HEAD);
	const read = (name, most) => (bytes, at, end) => {
		const count = Math.min(most, end - at);
		say(own[name](lender.lend(bytes.subarray(at, at + count)), count));
		lender.end();
	};
	const write = (name) => (out, first, second) => {
		const at = lender.lend(room);
		const count = Number(own[name](at, room.length, BigInt(first), BigInt(second), at, 0));
		out.set(new Uint8Array(own.memory.buffer, at, count));
		lender.end();
		return count;
	};
	return {
		enter() {},
		leave() {},
		frame: read("frame", HEAD),
		datagram: read("datagram", DATAGRAM_HEAD),
		putFrame: write("put_frame"),
		putDatagram: write("put_datagram"),
	};
}

/** Lends each chunk of a stream once, for all headers in it. */
function whole(own, lender) {
	const apart = header(own, lender);
	let [lent, start] = [null, 0];
	const read = (name) => (bytes, at, end) => {
		// The bytes of a header that two chunks have parts of.
		if (bytes !== lent) apart[name](bytes, at, end);
		else say(own[name](start + at, end - at));
	};
	return {
		enter(bytes) {
			start = lender.lend(bytes);
			lent = bytes;
		},
		leave() {
			lender.end();
			lent = null;
		},
		frame: read("frame"),
		datagram: read("datagram"),
	};
}

// ---- The ends

/** What takes a payload: a chunk for a decoder, or a copy where there is no WebCodecs. */
function taker(isAudio, keep) {
	let last;
	const chunk = isAudio ? globalThis.EncodedAudioChunk : globalThis.EncodedVideoChunk;
	return (timestamp, data, isOurs) => {
		if (!hasCodecs) last = { timestamp, bytes: data.slice() };
		else if (isOurs) last = new chunk({ type: "key", timestamp, data, transfer: [data.buffer] });
		else last = new chunk({ type: "key", timestamp, data });
		if (keep === undefined) return;
		const own = new Uint8Array(hasCodecs ? last.byteLength : last.bytes.length);
		copyTo(last, own);
		keep.push([last.timestamp, own]);
	};
}

function encoded(isAudio, timestamp, data) {
	if (!hasCodecs) return { timestamp, bytes: data, byteLength: data.length };
	const chunk = isAudio ? EncodedAudioChunk : EncodedVideoChunk;
	return new chunk({ type: "key", timestamp, data });
}

const copyTo = (chunk, view) => (hasCodecs ? chunk.copyTo(view) : view.set(chunk.bytes));

/** A stream of these bytes, each in a buffer of its own, as what comes from a network is. */
function source(chunks) {
	let next = 0;
	const pull = (it) => {
		if (next === chunks.length) return it.close();
		it.enqueue(chunks[next++].slice());
	};
	return new ReadableStream({ pull }, { highWaterMark: 0 });
}

function byteSource(chunks) {
	let next = 0;
	const pull = (it) => {
		if (next === chunks.length) {
			it.close();
			it.byobRequest?.respond(0);
			return;
		}
		const own = chunks[next++];
		it.byobRequest.view.set(own);
		it.byobRequest.respond(own.length);
	};
	return new ReadableStream({ type: "bytes", pull });
}

/** What copies each chunk to a pipe, as a transport does. */
function drain(keep) {
	const pipe = new Uint8Array(VIDEO.K256k + HEAD);
	const write = (it) => {
		pipe.set(it);
		keep?.push(it.slice());
	};
	return new WritableStream({ write });
}

// ---- The loops

/** Receives frames whose payloads JavaScript has. */
async function receive({ stream, codec, take, isByob, isGiven }) {
	const reader = stream.getReader(isByob ? { mode: "byob" } : undefined);
	let room = isByob ? fresh(ROOM) : null;
	const start = fresh(HEAD);
	let [begun, payload, filled, time] = [0, null, 0, 0];
	for (;;) {
		const { value, done } = await (isByob ? reader.read(room) : reader.read());
		if (done) return;
		let at = 0;
		codec.enter(value);
		while (at < value.length) {
			if (payload !== null) {
				const count = Math.min(payload.length - filled, value.length - at);
				payload.set(value.subarray(at, at + count), filled);
				at += count;
				filled += count;
				if (filled < payload.length) break;
				take(time, payload, isGiven);
				payload = null;
				continue;
			}
			if (begun > 0) {
				const count = Math.min(HEAD - begun, value.length - at);
				start.set(value.subarray(at, at + count), begun);
				codec.frame(start, 0, begun + count);
				if (found.offset === 0) {
					begun += count;
					break;
				}
				at += found.offset - begun;
				begun = 0;
			} else {
				codec.frame(value, at, value.length);
				if (found.offset === 0) {
					start.set(value.subarray(at));
					begun = value.length - at;
					break;
				}
				at += found.offset;
			}
			time += found.first;
			if (value.length - at >= found.second) {
				take(time, value.subarray(at, at + found.second), false);
				at += found.second;
			} else {
				payload = fresh(found.second);
				filled = 0;
			}
		}
		codec.leave();
		if (isByob) room = new Uint8Array(value.buffer, 0, ROOM);
	}
}

/** Receives frames in the bytes that `room` gives, where each payload is in one piece. They are JavaScript's or a module's. */
async function receiveInPlace({ stream, codec, room, take }) {
	const reader = stream.getReader();
	let [start, end, time, size] = [0, 0, 0, -1];
	for (;;) {
		const { value, done } = await reader.read();
		if (done) return;
		const bytes = room();
		if (end + value.length > bytes.length) {
			bytes.copyWithin(0, start, end);
			end -= start;
			start = 0;
		}
		bytes.set(value, end);
		end += value.length;
		for (;;) {
			if (size < 0) {
				codec.frame(bytes, start, end);
				if (found.offset === 0) break;
				start += found.offset;
				time += found.first;
				size = found.second;
			}
			if (end - start < size) break;
			take(time, bytes.subarray(start, start + size), false);
			start += size;
			size = -1;
		}
		if (start === end) start = end = 0;
	}
}

/** Publishes chunks, with the header of each from `put`, in the bytes that `room` gives. */
async function publish({ stream, chunks, put, room, isDatagram }) {
	const writer = stream.getWriter();
	let time = 0;
	for (const it of chunks) {
		const [first, second] = isDatagram ? [3, it.timestamp] : [it.timestamp - time, it.byteLength];
		time = it.timestamp;
		const out = room();
		const count = put(out, first, second);
		copyTo(it, out.subarray(count, count + it.byteLength));
		await writer.write(out.subarray(0, count + it.byteLength));
	}
	await writer.close();
}

/** The same, where a module writes the payload too. */
async function publishWhole({ stream, chunks, own, lender, name }) {
	const writer = stream.getWriter();
	const most = Math.max(...chunks.map((it) => it.byteLength));
	const [payload, room] = [fresh(most), new Uint8Array(most + DATAGRAM_HEAD)];
	let time = 0;
	for (const it of chunks) {
		const size = it.byteLength;
		const [first, second] = name === "put_datagram" ? [3, it.timestamp] : [it.timestamp - time, size];
		time = it.timestamp;
		copyTo(it, payload);
		const from = lender.lend(payload.subarray(0, size));
		const to = lender.lend(room);
		const count = Number(own[name](to, room.length, BigInt(first), BigInt(second), from, size));
		made += count;
		const all = new Uint8Array(own.memory.buffer).slice(to, to + count);
		lender.end();
		await writer.write(all);
	}
	await writer.close();
}

async function datagrams({ stream, codec, take }) {
	const reader = stream.getReader();
	for (;;) {
		const { value, done } = await reader.read();
		if (done) return;
		codec.enter(value);
		codec.datagram(value, 0, value.length);
		if (found.offset === 0) throw new Error("no datagram");
		take(found.second, value.subarray(found.offset), false);
		codec.leave();
	}
}

/** Answers each chunk of messages with the same messages. `turn` reads one, writes it, and gives `[read, written]`. */
async function control({ from, to, enter, turn, count }) {
	const [reader, writer] = [from.getReader(), to.getWriter()];
	for (;;) {
		const { value, done } = await reader.read();
		if (done) break;
		const out = enter(value);
		let [at, written] = [0, 0];
		while (at < value.length) {
			const it = turn(value, at, written);
			if (Number(it[0]) !== count) throw new Error("no message");
			at += Number(it[0]);
			written += Number(it[1]);
		}
		await writer.write(out(written));
	}
	await writer.close();
}

// ---- Workloads. Each gives what its variants do to one batch, how many frames that is, and what they should give.

function framed(size, count) {
	const frames = Array.from({ length: count }, (_, it) => ({ time: (it + 1) * 3000, data: content(size, it) }));
	const heads = frames.map(({ data }) => [3000, size, Uint8Array.from([...varint(3000), ...varint(size)])]);
	const wire = joined(frames.flatMap(({ data }, it) => [heads[it][2], data]));
	const chunks = [];
	for (let [at, it] = [0, 0]; at < wire.length; it++) {
		chunks.push(wire.subarray(at, at + CHUNKS[it % CHUNKS.length]));
		at += chunks.at(-1).length;
	}
	return { frames, heads, wire, chunks };
}

/** The bytes and times that a receiver should have kept. */
const flat = (all) => joined(all.flatMap(([time, data]) => [new TextEncoder().encode(`${time} ${data.length} `), data]));

const byLoop = { receive, receiveInPlace, publish, publishWhole, datagrams, control };

function receiving(size, count, { js: own, gc, lender, region }) {
	const { frames, heads, chunks } = framed(size, count);
	const isAudio = size === AUDIO;
	const again = new Uint8Array(region.length);
	const one = (codec, rest = {}) => (keep) => {
		const stream = rest.isByob ? byteSource(chunks) : source(chunks);
		return byLoop.receive({ stream, codec, take: taker(isAudio, keep), ...rest });
	};
	const inPlace = (codec, room = () => again) => (keep) =>
		byLoop.receiveInPlace({ stream: source(chunks), codec, room, take: taker(isAudio, keep) });
	const all = {
		none: one(none(heads)),
		js: one(js(own)),
		"js + byob": one(js(own), { isByob: true }),
		whole: one(whole(gc, lender)),
		header: one(header(gc, lender)),
		"header + byob": one(header(gc, lender), { isByob: true }),
		"none + reuse": inPlace(none(heads)),
		"js + reuse": inPlace(js(own)),
		"header + reuse": inPlace(header(gc, lender)),
		linear: inPlace({ frame: (_, at, end) => say(gc.frame(region.at + at, Math.min(HEAD, end - at))) }, () => region.bytes),
	};
	if (hasCodecs && size > 1_200) {
		all["js + transfer"] = one(js(own), { isGiven: true });
		all["header + transfer"] = one(header(gc, lender), { isGiven: true });
	}
	return { all, count, size, wanted: flat(frames.map((it) => [it.time, it.data])), kept: flat };
}

function publishing(size, count, { js: own, gc, lender, region }) {
	const { frames, heads, wire } = framed(size, count);
	const chunks = frames.map((it) => encoded(size === AUDIO, it.time, it.data));
	const out = new Uint8Array(HEAD + size);
	const one = (put, room = () => out) => (keep) => publish({ stream: drain(keep), chunks, put, room });
	const all = {
		none: one(none(heads).putFrame),
		js: one(js(own).putFrame),
		whole: (keep) => publishWhole({ stream: drain(keep), chunks, own: gc, lender, name: "put_frame" }),
		header: one(header(gc, lender).putFrame),
		linear: one((_, first, second) => Number(gc.put_frame(region.at, HEAD, BigInt(first), BigInt(second), region.at, 0)), () => region.bytes),
	};
	return { all, count, size, wanted: wire, kept: joined };
}

function datagramsIn(count, { js: own, gc, lender, region }) {
	const frames = Array.from({ length: count }, (_, it) => [(it + 1) * 3000, content(DATAGRAM, it)]);
	const heads = frames.map(([time]) => [3, time, Uint8Array.from([0, 3, ...varint(time)])]);
	const chunks = frames.map(([, data], it) => joined([heads[it][2], data]));
	const one = (codec) => (keep) => datagrams({ stream: source(chunks), codec, take: taker(true, keep) });
	const linear = async (keep) => {
		const [reader, take] = [source(chunks).getReader(), taker(true, keep)];
		for (;;) {
			const { value, done } = await reader.read();
			if (done) return;
			const { bytes } = region;
			bytes.set(value);
			say(gc.datagram(region.at, value.length));
			take(found.second, bytes.subarray(found.offset, value.length), false);
		}
	};
	const all = { none: one(none(heads)), js: one(js(own)), whole: one(whole(gc, lender)), header: one(header(gc, lender)), linear };
	return { all, count, size: DATAGRAM, wanted: flat(frames), kept: flat };
}

function datagramsOut(count, { js: own, gc, lender, region }) {
	const frames = Array.from({ length: count }, (_, it) => [(it + 1) * 3000, content(DATAGRAM, it)]);
	const heads = frames.map(([time]) => [3, time, Uint8Array.from([0, 3, ...varint(time)])]);
	const chunks = frames.map(([time, data]) => encoded(true, time, data));
	const out = new Uint8Array(DATAGRAM_HEAD + DATAGRAM);
	const one = (put, room = () => out) => (keep) => publish({ stream: drain(keep), chunks, put, room, isDatagram: true });
	const put = (_, first, second) => Number(gc.put_datagram(region.at, DATAGRAM_HEAD, BigInt(first), BigInt(second), region.at, 0));
	const all = {
		none: one(none(heads).putDatagram),
		js: one(js(own).putDatagram),
		whole: (keep) => publishWhole({ stream: drain(keep), chunks, own: gc, lender, name: "put_datagram" }),
		header: one(header(gc, lender).putDatagram),
		linear: one(put, () => region.bytes),
	};
	const wanted = joined(frames.flatMap(([, data], it) => [heads[it][2], data]));
	return { all, count, size: DATAGRAM, wanted, kept: joined };
}

function controlling(size, each, count, { js: own, gc, lender, region }) {
	const [kind, message] = MESSAGES[size];
	const chunk = joined(Array(each).fill(message));
	const chunks = Array(count / each).fill(chunk);
	const out = new Uint8Array(chunk.length);
	const one = (enter, turn) => (keep) => control({ from: source(chunks), to: drain(keep), enter, turn, count: size });
	const half = region.length / 2;
	let [from, to] = [0, 0];
	const all = {
		none: one(
			(value) => (out.set(value), (written) => out.subarray(0, written)),
			() => [size, size],
		),
		js: one(
			() => (written) => out.subarray(0, written),
			(value, at, written) => own.bench_turn(out, written, out.length - written, kind, value, at, value.length - at),
		),
		whole: one(
			(value) => {
				from = lender.lend(value);
				to = lender.lend(out);
				return (written) => {
					made += written;
					const it = new Uint8Array(gc.memory.buffer).slice(to, to + written);
					lender.end();
					return it;
				};
			},
			(value, at, written) => gc.turn(to + written, out.length - written, kind, from + at, value.length - at),
		),
		linear: one(
			(value) => (region.bytes.set(value), (written) => region.bytes.subarray(half, half + written)),
			(value, at, written) => gc.turn(region.at + half + written, half - written, kind, region.at + at, value.length - at),
		),
	};
	return { all, count, size, wanted: joined(chunks), kept: joined };
}

/** Looks for the units of a frame, of which it has 4. */
function scanning(size, count, { muxJs, muxGc, muxLender, muxRegion }) {
	const data = content(size, 1);
	for (let it = 0; it < 4; it++) data.set([0, 0, 0, 1], (size / 4) * it);
	const chunk = encoded(false, 0, data);
	const units = [0, 1, 2, 3].flatMap((it) => [(size / 4) * it + 4, (size / 4) * (it + 1)]);
	const buffer = new Uint8Array(size);
	const one = (enter, next, leave = () => {}) => async (keep) => {
		for (let it = 0; it < count; it++) {
			copyTo(chunk, buffer);
			enter();
			const all = [];
			for (let at = 0; ; ) {
				const unit = next(at, size - at);
				if (unit === null) break;
				all.push(at + unit[0], at + unit[1]);
				at += unit[1];
			}
			leave();
			if (it === 0) keep?.push(Uint8Array.from(all.flatMap((it) => [it >> 16, it >> 8, it])));
		}
	};
	// `Result<Option<Span>, NalError>`: the variant of each, and then the span.
	const span = (it) => {
		if (Number(it[0]) !== 0) throw new Error("no unit");
		return Number(it[1]) === 1 ? [Number(it[2]), Number(it[3])] : null;
	};
	let at = 0;
	const js = one(
		() => {},
		(start, rest) => span(muxJs.next_unit(buffer, start, rest, true)),
	);
	const lent = one(
		() => (at = muxLender.lend(buffer)),
		(start, rest) => span(muxGc.next_unit(at + start, rest, 1)),
		() => muxLender.end(),
	);
	const linear = async (keep) => {
		for (let it = 0; it < count; it++) {
			copyTo(chunk, muxRegion.bytes.subarray(0, size));
			const all = [];
			for (let at = 0; ; ) {
				const unit = span(muxGc.next_unit(muxRegion.at + at, size - at, 1));
				if (unit === null) break;
				all.push(at + unit[0], at + unit[1]);
				at += unit[1];
			}
			if (it === 0) keep?.push(Uint8Array.from(all.flatMap((it) => [it >> 16, it >> 8, it])));
		}
	};
	const known = async (keep) => {
		for (let it = 0; it < count; it++) copyTo(chunk, buffer);
		keep?.push(Uint8Array.from(units.flatMap((it) => [it >> 16, it >> 8, it])));
	};
	const wanted = Uint8Array.from(units.flatMap((it) => [it >> 16, it >> 8, it]));
	return { all: { none: known, js, whole: lent, linear }, count, size, wanted, kept: joined };
}

function workloads(own) {
	const found = {};
	for (const [name, size] of Object.entries({ audio: AUDIO, ...VIDEO })) {
		// About as many bytes in each batch, but enough frames that opening a stream doesn't matter.
		const count = Math.max(8, Math.min(256, Math.floor(1_000_000 / size)));
		found[`receive ${name}`] = receiving(size, count, own);
		found[`publish ${name}`] = publishing(size, count, own);
	}
	found["receive datagram"] = datagramsIn(128, own);
	found["publish datagram"] = datagramsOut(128, own);
	for (const size of [16, 64]) for (const each of [1, 8]) found[`control ${size} B x${each}`] = controlling(size, each, 256, own);
	for (const [name, size] of Object.entries(VIDEO)) found[`scan ${name}`] = scanning(size, 2, own);
	return found;
}

/** Each variant gives the same bytes, which are those that the workload was made of. */
async function check(name, { all, wanted, kept }) {
	for (const [variant, run] of Object.entries(all)) {
		for (let round = 0; round < 2; round++) {
			const keep = [];
			await run(keep);
			const own = kept(keep);
			const isSame = own.length === wanted.length && own.every((it, at) => it === wanted[at]);
			if (!isSame) throw new Error(`${name} by ${variant} gives ${own.length} bytes, not the ${wanted.length} that it should`);
		}
	}
}

const WARM_MS = 40;
const ROUNDS = 150;
const at = (sorted, part) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * part))];

/** The same in another order each time, so that none always runs behind one that leaves the caches or the collector much to do. */
function shuffled(all, random) {
	const own = [...all];
	for (let it = own.length - 1; it > 0; it--) {
		const other = random() % (it + 1);
		[own[it], own[other]] = [own[other], own[it]];
	}
	return own;
}

/** The nanoseconds for a frame of each variant's batches, which take turns: the median and the 99th percentile. */
async function timed({ all, count }) {
	const names = Object.keys(all);
	for (const name of names) {
		const end = performance.now() + WARM_MS;
		while (performance.now() < end) await all[name]();
	}
	const times = Object.fromEntries(names.map((it) => [it, []]));
	let state = 1;
	const random = () => (state = (state * 48271) % 0x7fff_ffff);
	for (let round = 0; round < ROUNDS; round++) {
		for (const name of shuffled(names, random)) {
			const start = performance.now();
			await all[name]();
			times[name].push(((performance.now() - start) * 1e6) / count);
		}
	}
	return Object.fromEntries(
		names.map((name) => {
			const own = times[name].sort((a, b) => a - b);
			return [name, { median: at(own, 0.5), p99: at(own, 0.99) }];
		}),
	);
}

/** The nanoseconds of a call of each, which take turns. */
function spun(runs) {
	const counts = {};
	const spin = (call, count) => {
		const start = performance.now();
		for (let it = 0; it < count; it++) call();
		return performance.now() - start;
	};
	for (const [name, call] of Object.entries(runs)) {
		let count = 1;
		while (spin(call, count) < 6) count *= 2;
		counts[name] = Math.max(1, Math.ceil(count / 3));
	}
	const times = Object.fromEntries(Object.keys(runs).map((it) => [it, []]));
	for (let round = 0; round < 15; round++) {
		for (const [name, call] of Object.entries(runs)) times[name].push((spin(call, counts[name]) / counts[name]) * 1e6);
	}
	return Object.fromEntries(Object.entries(times).map(([name, own]) => [name, at(own.sort((a, b) => a - b), 0.5)]));
}

/** The copies alone, of which some are the browser's. */
function copies({ region }) {
	const all = {};
	for (const size of [16, 64, AUDIO, DATAGRAM, ...Object.values(VIDEO)]) {
		const data = content(size, 1);
		const linear = region.bytes.subarray(0, size);
		const out = new Uint8Array(size);
		const runs = { "set into linear": () => linear.set(data), "slice in JavaScript": () => data.slice() };
		if (hasCodecs) {
			const chunk = new EncodedVideoChunk({ type: "key", timestamp: 0, data });
			const make = (data) => new EncodedVideoChunk({ type: "key", timestamp: 0, data });
			runs["a chunk of JavaScript's"] = () => make(data);
			runs["a chunk of linear's"] = () => make(linear);
			runs["a chunk of a slice, transferred"] = () => {
				const own = data.slice();
				return new EncodedVideoChunk({ type: "key", timestamp: 0, data: own, transfer: [own.buffer] });
			};
			runs["copyTo JavaScript"] = () => chunk.copyTo(out);
			runs["copyTo linear"] = () => chunk.copyTo(linear);
		}
		all[size] = spun(runs);
	}
	return all;
}

/** `messages::read` of a GROUP, which gives the fields of every message there is, beside a call that gives three numbers. */
function results({ readJs, readGc, readLender, js: own, gc, lender }) {
	const bytes = Uint8Array.from([4, 7, 0x83, 0x84, 3]);
	// The seventh version is moq-lite-07, and the first kind a GROUP.
	const runs = {
		"js, all messages": () => readJs.read(6, 0, bytes, 0, bytes.length),
		"gc, all messages": () => {
			const it = readGc.read(6, 0, readLender.lend(bytes), bytes.length);
			readLender.end();
			return it;
		},
		"js, three numbers": () => own.bench_frame(bytes, 0, bytes.length),
		"gc, three numbers": () => {
			const it = gc.frame(lender.lend(bytes), bytes.length);
			lender.end();
			return it;
		},
	};
	const counts = Object.fromEntries(Object.entries(runs).map(([name, run]) => [name, run().length]));
	// Both have the variants of the result and of the message first, and then a GROUP's fields.
	for (const name of ["js, all messages", "gc, all messages"]) {
		const it = runs[name]().slice(0, 5).map(Number);
		if (it.join() !== "0,0,7,900,3") throw new Error(`${name} gives ${it}`);
	}
	return { counts, times: spun(runs) };
}

async function opened(file, host) {
	return (await WebAssembly.instantiate(await host.bytes(file))).instance.exports;
}

export async function main([json], host) {
	const { glue, mode, wire, mux, read } = JSON.parse(json);
	const { Lender } = await host.load(glue);
	const [gc, muxGc, readGc] = [await opened(wire.gc, host), await opened(mux.gc, host), await opened(read.gc, host)];
	const own = { js: await host.load(wire.js), muxJs: await host.load(mux.js), readJs: await host.load(read.js), gc, muxGc, readGc };
	const most = VIDEO.K256k;
	const [lender, muxLender, readLender] = [gc, muxGc, readGc].map((it) => new Lender(it));
	// A receiver has room for what is left of a frame and for the next chunk.
	const [region, muxRegion] = [lender.reserve(2 * most + 65536), muxLender.reserve(most)];
	Object.assign(own, { lender, muxLender, readLender, region, muxRegion });
	const isolated = globalThis.crossOriginIsolated ?? null;
	const all = workloads(own);
	for (const [name, it] of Object.entries(all)) await check(name, it);
	if (mode === "check") return { isolated, checked: Object.keys(all).length };
	const found = {};
	if (mode === "heap") {
		const steps = [];
		// run.py finds from this one what V8 counts its milliseconds from.
		globalThis.gc();
		const first = performance.now();
		for (const [name, { all: variants, count }] of Object.entries(all)) {
			for (const [variant, run] of Object.entries(variants)) {
				await run();
				const rounds = 60;
				globalThis.gc();
				made = 0;
				const start = performance.now();
				for (let it = 0; it < rounds; it++) await run();
				const end = performance.now();
				globalThis.gc();
				steps.push({ name, variant, frames: rounds * count, buffers: made / (rounds * count), start, end });
			}
		}
		// Chromium only writes the lines of these once it has 4 KiB of them.
		for (let it = 0; it < 64; it++) globalThis.gc();
		return { first, steps };
	}
	for (const [name, it] of Object.entries(all)) found[name] = { size: it.size, times: await timed(it) };
	return { isolated, loops: found, copies: copies(own), results: results(own) };
}
