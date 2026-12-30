// measure.mjs count NODE COUNTER | cross WEB | time NODE WEB
//
// Each operation starts with JavaScript values. NODE has the native packages, and WEB is the combined package of `snek js ffi`. `count`
// says how often native code copies a payload, by measure.c with ffi/copies.c preloaded. That can't see a copy which WebAssembly's own
// code makes, so `cross` counts what JavaScript moves into and out of the module's memory instead.
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";

const [way, ...paths] = process.argv.slice(2);
const SIZE = 1200;
const payload = new Uint8Array(SIZE).fill(7);

function ok(held, what) {
	if (!held) throw new Error(what);
}
const from = (path) => import(pathToFileURL(path));

/** Pushes a frame, 50 to a group. */
function pusher(begin, push) {
	const state = { newest: begin(), pushed: 0 };
	return [state, () => {
		if (++state.pushed % 50 === 0) state.newest = begin(state.newest);
		ok(push(state.newest), "the cache is full");
	}];
}

const loaded = async (folder) => (await from(`${folder}/index.mjs`)).load();
async function native(folder) {
	const [wire, slab] = await Promise.all(["moq_wire", "slab"].map((it) => loaded(`${folder}/node_modules/${it}`)));
	return shared(wire, slab);
}
async function web(folder) {
	const api = await loaded(folder);
	return { ...shared(api, api), ...combined(api) };
}

function shared(wire, slab) {
	// Only native code reads JavaScript's bytes where they are. A module of WebAssembly has to have a copy.
	const region = (api, bytes) => api.arena ? api.copy(bytes) : api.borrowBytes(bytes);
	const { types, moq_coding: { Version }, moq_lite: { Group }, moq_wire: { Datagram, Kind, Message, Read } } = wire;
	const result = types.Result_Vec_u8_moq_coding_coding_error_EncodeError;
	const reads = types.Result_moq_wire_messages_Read_moq_wire_messages_ReadError;
	const lite = Version.make("Lite07", {});
	const group = () => Message.make("Group", { _0: Group.make({ subscribe: 3n, key: 70_000n, frame_start: 0n }) });
	const datagram = () => Message.make("Datagram", { _0: Datagram.make({ subscribe: 3n, sequence: types.Option_u64.make("None", {}), timestamp: 90_000n, payload: types.Vec_u8.make(payload) }) });
	function write(message) {
		const { tag, fields } = result.split(wire.moq_wire.write(wire.duplicate(lite), message));
		ok(tag === "Ok", "written");
		return types.Vec_u8.bytes(fields._0);
	}
	function read(kind, bytes) {
		const { tag, fields } = reads.split(wire.moq_wire.read(wire.duplicate(lite), Kind.make(kind, {}), region(wire, bytes)));
		wire.end();
		ok(tag === "Ok", "read");
		return Read.split(fields._0).fields.message;
	}
	const [groupBytes, datagramBytes] = [write(group()), write(datagram())];
	const { Cache } = slab.slab;
	const cache = Cache.new(65536, 64, 1n << 20n);
	const some = (type, it) => {
		const { tag, fields } = slab.types[type].split(it);
		ok(tag === "Some", type);
		return fields._0;
	};
	const track = some("Option_slab_cache_TrackId", Cache.open(cache));
	const begin = () => some("Option_slab_arena_GroupId", Cache.begin(cache, slab.duplicate(track)));
	const [state, push] = pusher(begin, (id) => {
		const it = Cache.push(cache, slab.duplicate(id), region(slab, payload));
		slab.end();
		return it;
	});
	push();
	return {
		"Call a method that gives a number": () => ok(Cache.used(cache) > 0n, "used"),
		"Read a `GROUP`": () => { const { subscribe, key, frame_start } = Group.split(Message.split(read("Group", groupBytes)).fields._0).fields; ok(subscribe === 3n && key === 70_000n && frame_start === 0n, "its fields"); },
		"Write one": () => ok(write(group()).length === groupBytes.length, "its length"),
		"Read one, and write it": () => ok(write(read("Group", groupBytes)).length === groupBytes.length, "its length"),
		"Read a datagram": () => { const { subscribe, timestamp, payload } = Datagram.split(Message.split(read("Datagram", datagramBytes)).fields._0).fields; ok(subscribe === 3n && timestamp === 90_000n && types.Vec_u8.bytes(payload).length === SIZE, "its fields"); },
		"Write a datagram": () => ok(write(datagram()).length === datagramBytes.length, "its length"),
		"Read one, and write it again": () => ok(write(read("Datagram", datagramBytes)).length === datagramBytes.length, "its length"),
		"Put a frame in the cache": push,
		"Get one, copied": () => {
			const newest = slab.duplicate(state.newest);
			return ok(slab.types.Slice_u8.bytes(some("Option_Slice_u8", Cache.chunk(cache, newest, 0))).length === SIZE, "a frame");
		},
		"Make a cache, and drop it": () => Cache.new(64, 4, 1000n)[Symbol.dispose](),
	};
}

/** What only the combined package has here: the calls of `moq_mux_core` and `moq_auth`. */
function combined(api) {
	const { types, moq_auth: { Claims, Permissions }, moq_mux_core: { Defaults, Frame, Range, Timescale, Timestamp, Track, Units, annexb_units, fragment_frames } } = api;
	const taken = (type, tag, it) => {
		const found = types[type].split(it);
		ok(found.tag === tag, `${type} is ${found.tag}`);
		return found.fields._0;
	};
	const u32 = (it) => [it >>> 24, (it >>> 16) & 255, (it >>> 8) & 255, it & 255];
	const box = (kind, ...body) => [...u32(8 + body.length), ...Buffer.from(kind), ...body];
	const moof = (offset) => {
		const run = [0x701, 1, offset, 3000, SIZE, 0x0200_0000].flatMap(u32);
		const track = box("traf", ...box("tfhd", ...u32(0x02_0000), ...u32(1)), ...box("tfdt", ...u32(0), ...u32(90_000)), ...box("trun", ...run));
		return box("moof", ...box("mfhd", ...u32(0), ...u32(1)), ...track);
	};
	const fragment = Uint8Array.from([...moof(moof(0).length + 8), ...box("mdat", ...payload)]);
	const unit = Uint8Array.from([0, 0, 0, 1, 0x65, ...payload.subarray(5)]);
	const root = new TextEncoder().encode("customer/room");
	const scale = () => taken("Option_moq_mux_core_time_Timescale", "Some", Timescale.new(90_000n));
	const names = (...all) => types.Vec_String.make(all.map((it) => types.String.make(it)));
	// The arena ends all that a call leaves, as JavaScript doesn't.
	const operations = {
		"Find the sample of a fragment": () => {
			const video = Track.new(scale(), true, Defaults.new(0, 0, 0));
			const none = types.Option_moq_mux_core_time_Timestamp.make("None", {});
			const frames = types.Vec_moq_mux_core_whole_Frame.split(taken("Result_Vec_moq_mux_core_whole_Frame_moq_mux_core_fmp4_FragmentError", "Ok", fragment_frames(api.copy(fragment), none, video)));
			const { payload, at, is_keyframe } = Frame.split(frames[0]).fields;
			const { start, end } = Range.split(payload).fields;
			ok(frames.length === 1 && end - start === BigInt(SIZE) && at === 90_000n && is_keyframe, "its sample");
		},
		"Find an Annex B unit": () => {
			const all = types.Vec_moq_mux_core_whole_Range.split(Units.split(annexb_units(api.copy(unit), true)).fields.all);
			const { start, end } = Range.split(all[0]).fields;
			ok(all.length === 1 && start === 4n && end === BigInt(unit.length), "its unit");
		},
		"Rescale a timestamp": () => {
			const it = taken("Option_moq_mux_core_time_Timestamp", "Some", Timestamp.new(90_000n, scale()));
			ok(taken("Option_u64", "Some", Timestamp.ticks(it, scale())) === 90_000n, "the same time");
		},
		"Authorize a path": () => {
			const claims = Claims.make({ root: types.String.make("customer/room"), publish: names("camera"), subscribe: names("") });
			const granted = taken("Result_moq_auth_decide_Permissions_moq_auth_decide_Refused", "Ok", Claims.authorize(claims, api.copy(root)));
			const { publish, subscribe } = Permissions.split(granted).fields;
			const [first, second] = [publish, subscribe].map((it) => types.String.split(types.Vec_String.split(it)[0]));
			ok(first === "camera" && second === "", "what it may do");
		},
	};
	return Object.fromEntries(Object.entries(operations).map(([name, run]) => [name, () => api.arena(run)]));
}

/** Counts the calls of each module made from now on, and the bytes that JavaScript writes to and reads from its memory. */
function crossings() {
	const seen = { calls: 0, into: 0, out: 0 };
	let memory;
	const is = (it) => memory !== undefined && it.buffer === memory.buffer;
	const { set, slice } = Uint8Array.prototype;
	Uint8Array.prototype.set = function (from, at) {
		if (is(this)) seen.into += from.length;
		return set.call(this, from, at);
	};
	Uint8Array.prototype.slice = function (from, to) {
		const copy = slice.call(this, from, to);
		if (is(this)) seen.out += copy.length;
		return copy;
	};
	for (const name of Object.getOwnPropertyNames(DataView.prototype)) {
		const [, way, bits] = /^([gs])et\D+(\d+)$/.exec(name) ?? [];
		if (!way) continue;
		const real = DataView.prototype[name];
		DataView.prototype[name] = function (...args) {
			if (is(this)) seen[way === "s" ? "into" : "out"] += bits / 8;
			return real.apply(this, args);
		};
	}
	const { instantiate } = WebAssembly;
	WebAssembly.instantiate = async (...args) => {
		const { exports } = await instantiate(...args);
		memory = exports.memory;
		const counted = (it) => (...args) => (seen.calls++, it(...args));
		return { exports: Object.fromEntries(Object.entries(exports).map(([name, it]) => [name, typeof it === "function" ? counted(it) : it])) };
	};
	return seen;
}

function table(first, names) {
	console.log(`| ${first} | ${names.join(" | ")} |`);
	console.log(`|---|${"---:|".repeat(names.length)}`);
}
const row = (name, cells) => console.log(`| ${name} | ${cells.join(" | ")} |`);
const title = `With a payload of ${SIZE} bytes`;

if (way === "count") {
	const [node, counter] = paths;
	const { reset, count } = createRequire(import.meta.url)(counter);
	const copies = (run) => Math.min(...Array.from({ length: 30 }, () => { reset(SIZE); run(); return count(); }));
	ok(copies(() => payload.slice()) === 1 && copies(() => {}) === 0, "ffi/copies.c doesn't see the engine's copies");
	table(`${title}, copies of it`, ["`snek ffi`"]);
	for (const [name, run] of Object.entries(await native(node))) row(name, [copies(run)]);
} else if (way === "cross") {
	const seen = crossings();
	const operations = await web(paths[0]);
	ok(seen.calls > 0 && seen.into > 0, "nothing counts the module's calls");
	table(`${title}, WebAssembly by \`snek js\``, ["Calls of the module", "Bytes in", "Bytes out"]);
	for (const [name, run] of Object.entries(operations)) {
		run();
		Object.assign(seen, { calls: 0, into: 0, out: 0 });
		run();
		row(name, [seen.calls, seen.into, seen.out]);
	}
} else if (way === "time") {
	const spent = (run, times) => {
		const start = process.threadCpuUsage();
		for (let i = 0; i < times; i++) run();
		const { user, system } = process.threadCpuUsage(start);
		return (user + system) * 1000;
	};
	const all = [await native(paths[0]), await web(paths[1])];
	table(`${title}, nanoseconds`, ["`snek ffi`", "WebAssembly by `snek js`"]);
	for (const name of Object.keys(all[1])) {
		const runs = all.map((it) => it[name] && { run: it[name], times: 1000, rounds: [] });
		const those = runs.filter(Boolean);
		for (const it of those) while (spent(it.run, it.times) < 4e7) it.times *= 2;
		for (let round = 0; round < 9; round++) for (const it of those) it.rounds.push(spent(it.run, it.times) / it.times);
		row(name, runs.map((it) => (it ? Math.round(it.rounds.sort((a, b) => a - b)[4]) : "")));
	}
} else throw new Error("usage: measure.mjs count NODE COUNTER | cross WEB | time NODE WEB");
