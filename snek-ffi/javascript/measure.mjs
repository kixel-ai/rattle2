// measure.mjs count | time NODE WEB RUST2 [COUNTER]
//
// What calls from JavaScript cost in Node: through the addons of `snek ffi` in the folder NODE, through the WebAssembly of `snek js` in WEB,
// and through rust2's addon, whose package is RUST2. Each line starts from JavaScript's own values and looks at what it gets, so that all do
// the same: rust2 converts in the call, and here each conversion is one. COUNTER is measure.c, with ffi/copies.c preloaded.
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";

const [way, ...folders] = process.argv.slice(2);
const [node, web, rust2, counter] = folders;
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

async function snek(folder) {
	const [wire, slab] = await Promise.all(["moq_wire", "slab"].map(async (it) => (await from(`${folder}/node_modules/${it}/index.mjs`)).load()));
	// Only native code reads JavaScript's bytes where they are. A module of WebAssembly has to have a copy.
	const region = (api, bytes) => api.arena ? api.copy(bytes) : api.borrowBytes(bytes);
	const { types, moq_coding: { Version }, moq_lite: { Group }, moq_wire: { Datagram, Kind, Message, Read } } = wire;
	const result = types.Result_Vec_u8_moq_coding_coding_error_EncodeError;
	const reads = types.Result_moq_wire_messages_Read_moq_wire_messages_ReadError;
	const lite = Version.make("Lite07", {});

	const group = () => Message.make("Group", { _0: Group.make({ subscribe: 3n, key: 70_000n, frame_start: 0n }) });
	const datagram = () => Message.make("Datagram", {
		_0: Datagram.make({ subscribe: 3n, sequence: types.Option_u64.make("None", {}), timestamp: 90_000n, payload: types.Vec_u8.make(payload) }),
	});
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
		"Read a `GROUP`": () => {
			const { subscribe, key, frame_start } = Group.split(Message.split(read("Group", groupBytes)).fields._0).fields;
			ok(subscribe === 3n && key === 70_000n && frame_start === 0n, "its fields");
		},
		"Write one": () => ok(write(group()).length === groupBytes.length, "its length"),
		"Read one, and write it": () => ok(write(read("Group", groupBytes)).length === groupBytes.length, "its length"),
		"Read a datagram": () => {
			const { subscribe, timestamp, payload } = Datagram.split(Message.split(read("Datagram", datagramBytes)).fields._0).fields;
			ok(subscribe === 3n && timestamp === 90_000n && types.Vec_u8.bytes(payload).length === SIZE, "its fields");
		},
		"Write a datagram": () => ok(write(datagram()).length === datagramBytes.length, "its length"),
		"Read one, and write it again": () => ok(write(read("Datagram", datagramBytes)).length === datagramBytes.length, "its length"),
		"Put a frame in the cache": push,
		"Get one, copied": () => ok(slab.types.Slice_u8.bytes(some("Option_Slice_u8", Cache.chunk(cache, slab.duplicate(state.newest), 0))).length === SIZE, "a frame"),
		"Make a cache, and drop it": () => Cache.new(64, 4, 1000n)[Symbol.dispose](),
	};
}

async function theirs(folder) {
	const [{ load, read, write }, Cache] = await Promise.all([from(`${folder}/index.js`), from(`${folder}/Cache.js`)]);
	await load();
	const group = () => ({ tag: "Group", _0: { subscribe: 3, key: 70_000, frameStart: 0 } });
	const datagram = () => ({ tag: "Datagram", _0: { subscribe: 3, sequence: undefined, timestamp: 90_000, payload } });
	function written(message) {
		const answer = write("Lite07", message);
		ok(answer.ok, "written");
		using bytes = answer.value;
		return bytes.slice();
	}
	function got(kind, bytes) {
		const answer = read("Lite07", kind, bytes);
		ok(answer.ok, "read");
		return answer.value.message;
	}
	const [groupBytes, datagramBytes] = [written(group()), written(datagram())];
	const cache = Cache.new(65536, 64, 1 << 20);
	const track = Cache.open(cache);
	const begin = (last) => {
		last?.[Symbol.dispose]?.();
		return Cache.begin(cache, track);
	};
	const [state, push] = pusher(begin, (id) => Cache.push(cache, id, payload));
	push();
	return {
		"Call a method that gives a number": () => ok(Cache.used(cache) > 0, "used"),
		"Read a `GROUP`": () => {
			const { subscribe, key, frameStart } = got("Group", groupBytes)._0;
			ok(subscribe === 3 && key === 70_000 && frameStart === 0, "its fields");
		},
		"Write one": () => ok(written(group()).length === groupBytes.length, "its length"),
		"Read one, and write it": () => ok(written(got("Group", groupBytes)).length === groupBytes.length, "its length"),
		"Read a datagram": () => {
			const { subscribe, timestamp, payload } = got("Datagram", datagramBytes)._0;
			ok(subscribe === 3 && timestamp === 90_000 && payload.length === SIZE, "its fields");
		},
		"Write a datagram": () => ok(written(datagram()).length === datagramBytes.length, "its length"),
		"Read one, and write it again": () => ok(written(got("Datagram", datagramBytes)).length === datagramBytes.length, "its length"),
		"Put a frame in the cache": push,
		"Get one, copied": () => {
			using chunk = Cache.chunk(cache, state.newest, 0);
			ok(chunk.slice().length === SIZE, "a frame");
		},
		"Make a cache, and drop it": () => Cache.new(64, 4, 1000)[Symbol.dispose](),
	};
}

const all = [await theirs(rust2), await snek(node), await snek(web)];
// The counter sees host memcpy and memmove calls, but not the Wasm loop that
// transfers bytes between the GC heap and linear memory.
if (way === "count") all.pop();
const names = ["rust2", "`snek ffi`", "WebAssembly by `snek js`"].slice(0, all.length);
console.log(`| With a payload of ${SIZE} bytes, ${way === "count" ? "copies of it" : "nanoseconds"} | ${names.join(" | ")} |`);
console.log(`|---|${"---:|".repeat(all.length)}`);

if (way === "count") {
	const { reset, count } = createRequire(import.meta.url)(counter);
	const copies = (run) => {
		// The engine copies some of its own now and then, as when it collects garbage, so the fewest are the call's.
		return Math.min(...Array.from({ length: 30 }, () => {
			reset(SIZE);
			run();
			return count();
		}));
	};
	// The engine's own copies count too.
	ok(copies(() => payload.slice()) === 1 && copies(() => {}) === 0, "ffi/copies.c doesn't see the engine's copies");
	for (const name of Object.keys(all[0])) console.log(`| ${name} | ${all.map((it) => copies(it[name])).join(" | ")} |`);
} else {
	const spent = (run, times) => {
		const start = process.threadCpuUsage();
		for (let i = 0; i < times; i++) run();
		const { user, system } = process.threadCpuUsage(start);
		return (user + system) * 1000;
	};
	for (const name of Object.keys(all[0])) {
		const runs = all.map((it) => ({ run: it[name], times: 1000, rounds: [] }));
		// As many as take some 40 ms, long after the engine compiled it. The clock may only tick every few, so fewer can seem to take none.
		for (const it of runs) while (spent(it.run, it.times) < 4e7) it.times *= 2;
		// In turn, so that the host's load is on all.
		for (let round = 0; round < 9; round++) for (const it of runs) it.rounds.push(spent(it.run, it.times) / it.times);
		console.log(`| ${name} | ${runs.map((it) => Math.round(it.rounds.sort((a, b) => a - b)[4])).join(" | ")} |`);
	}
}
