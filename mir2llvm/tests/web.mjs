// Replays Rattle's recordings through a web package of `mir2llvm`, and looks for what its binding leaves behind.
//
//     mir2llvm/tests/run/run.mjs mir2llvm/tests/web.mjs JSON
//
// The harness is the web backend's, as both bindings have the same calls. JSON says which part to `run`, and what that needs.
import { Values, replay } from "./replay.mjs";
import { Web, describe, main as checks, withIndex } from "./shared.mjs";
import { arrays } from "./web/arrays.mjs";
import { binding, borrows, exhausted, kept, lends, reprValid, rounds, started, trapped, views, words } from "./web/binding.mjs";
import { lists } from "./web/lists.mjs";
import { operators } from "./web/operators.mjs";
import { runtime } from "./web/runtime.mjs";

const isFloat = (t) => /(single|double)$/.test(t);

/** The harness for a description whose variants have no constructors in the module, which keeps each handle to dispose of it. */
export class Linear extends Web {
	constructor(api, description) {
		let next = 0;
		for (const t of description.types) for (const it of t.enum ?? (t.struct ? [t.struct] : [])) it.make = next++;
		const handles = [];
		const kept = (it) => {
			if (typeof it?.[Symbol.dispose] === "function") handles.push(it);
			return it;
		};
		// The typed methods in the tree call the same functions, so their results are kept by `call` below.
		super(
			{
				...api,
				make: (...args) => kept(api.make(...args)),
				duplicate: (it) => kept(api.duplicate(it)),
				copyIn: (...args) => kept(api.copyIn(...args)),
				split(token) {
					const it = api.split(token);
					it.fields.forEach(kept);
					return it;
				},
				copyOut(token) {
					const it = api.copyOut(token);
					if (Array.isArray(it)) it.forEach(kept);
					return it;
				},
			},
			description,
		);
		this.kept = kept;
		this.handles = handles;
		this.hasArena = description.arena;
	}

	call(path, ...args) {
		return super.call(path, ...args).map(this.kept);
	}

	// A kind without parts is a string here, and so has a `slice` that is no list.
	take(of, json) {
		return isFloat(this.types[of]) ? Values.prototype.take.call(this, of, json) : super.take(of, json);
	}

	show(of, values, wanted) {
		return isFloat(this.types[of]) ? Values.prototype.show.call(this, of, values, wanted) : super.show(of, values, wanted);
	}

	// A line has the bits of a float.
	argument(parameter, json) {
		const { of, lent } = parameter;
		const element = lent === null ? undefined : this.types[this.memories[lent].of];
		if (!isFloat(element)) return super.argument(parameter, json);
		const Bits = element.endsWith("single") ? Uint32Array : BigUint64Array;
		const from = Bits.from(json, Bits === Uint32Array ? Number : BigInt);
		this.next = Math.ceil(this.next / 8) * 8;
		const region = this.own.region(this.next, from.byteLength);
		this.next += from.byteLength;
		region.write(new Uint8Array(from.buffer));
		const after = () => Array.from(new Bits(region.readBytes().buffer), (it) => (typeof it === "bigint" ? String(it) : it));
		return { given: [region], after };
	}

	// One case is a request that keeps nothing.
	script(fn, bytes) {
		return this.hasArena ? this.own.arena(() => super.script(fn, bytes)) : super.script(fn, bytes);
	}

	/** Disposes of all that is left, what borrows before what it borrows from. */
	dispose() {
		for (const it of this.handles.reverse()) it[Symbol.dispose]();
		this.own.end();
	}
}

async function replays({ folder, crate, cases, hasCalls, makesWeights }, host) {
	let wasm = await host.bytes(folder + "/index.wasm");
	if (makesWeights) {
		// This is a recording fixture only, whose module says more than `mir2llvm` lets it.
		const fixture = await describe(wasm);
		// It has a `Weights`, which only its crate makes, so nothing says that it is a slice like the one of samples.
		const taken = (call) => fixture.functions.find((it) => it.call === call).parameters[0].of;
		const weights = fixture.types[taken("fir")].enum[1].members[0].of;
		if (fixture.types[weights] !== "hidden") throw new Error("a description of private fields");
		fixture.types[weights] = { struct: { name: "", members: [{ name: "all", of: taken("filter_into"), at: 0 }] } };
		fixture.opaque = [];
		wasm = withIndex(wasm, JSON.stringify(fixture));
	}
	const { api, live, description } = await started(folder, host, undefined, wasm);
	// The window of `region` stays.
	api.region(0, 0);
	const before = live();
	const values = new Linear(api, description);
	const read = async (file) => (file !== "calls.txt" || hasCalls ? host.text(crate + "/mir/" + file) : undefined);
	const seen = await replay(values, description.functions, read, cases);
	values.dispose();
	return { ...seen, uncalled: seen.uncalled.length, left: live() - before };
}

/** The recorded calls of these exports alone, whose values have fixed-size arrays. */
async function recorded({ folder, crate }, host) {
	const { api, live, description } = await started(folder, host);
	// The window of `region` stays.
	api.region(0, 0);
	const before = live();
	const values = new Linear(api, description);
	const calls = new Set(description.functions.map((it) => it.call));
	const lines = (await host.text(crate + "/mir/calls.txt")).split("\n").filter((it) => it && calls.has(JSON.parse(it).call));
	const read = async (file) => (file === "calls.txt" ? lines.join("\n") + "\n" : undefined);
	const seen = await replay(values, description.functions, read, []);
	values.dispose();
	return { ...seen, left: live() - before };
}

async function optional({ folder }, host) {
	const { api, description } = await started(folder, host);
	const joined = description.functions.find((it) => it.export === "boundary::owned::joined");
	const option = joined.parameters[0].of;
	const journal = api.call("boundary::owned::impl-Journal::new");
	api.call("boundary::owned::impl-Journal::push", journal, 65);
	const some = api.make(option, "Some", journal);
	const result = api.call(joined.export, some, null);
	if (!result || typeof result !== "object") throw new Error("nullable handle result");
	result[Symbol.dispose]();
	const none = api.make(option, "None");
	none[Symbol.dispose]();
	const another = api.make(option, "Some", api.call("boundary::owned::impl-Journal::new"));
	try {
		api.call(joined.export, another, undefined);
		throw new Error("accepted undefined optional handle");
	} catch (error) {
		if (!(error instanceof TypeError) || !error.message.includes("nullable handle")) throw error;
	}
	try {
		api.call(joined.export, another, 3);
		throw new Error("accepted wrong optional handle");
	} catch (error) {
		if (!(error instanceof TypeError)) throw error;
	}
	another[Symbol.dispose]();
	return true;
}

async function optional_mut({ folder }, host) {
	const { api, description } = await started(folder, host);
	const fn = description.functions[0];
	const memory = description.memories[description.types[fn.parameters[0].of].reference];
	const own = api.make(memory.of, "", 7);
	api.call(fn.export, null);
	api.call(fn.export, own);
	try {
		api.call(fn.export, undefined);
		throw new Error("accepted undefined optional mutable handle");
	} catch (error) {
		if (!(error instanceof TypeError) || !error.message.includes("nullable handle")) throw error;
	}
	own[Symbol.dispose]();
	return true;
}

/** The checks of the web backend's own harness, for which each variant needs the number that its own description has. */
function shared(given, host) {
	return checks([JSON.stringify(given)], host);
}

/** Whether Bun reads the same program from the two files of each pair, whose comments and spaces it drops. */
async function stripped({ files }, host) {
	const transpiler = new Bun.Transpiler({ loader: "js", minifyWhitespace: true });
	const read = async (path) => transpiler.transformSync(await host.text(path));
	for (const [source, shipped] of files) {
		const wanted = await read(source);
		if (wanted.length < 1000 || await read(shipped) !== wanted) throw new Error(`${shipped} isn't ${source}`);
		// It sees a change of one name.
		const changed = (await host.text(shipped)).replace("RangeError", "TypeError");
		if (transpiler.transformSync(changed) === wanted) throw new Error("a changed program is the same");
	}
	return true;
}

/** Verifies `load()` picks `fetch` for non-Node `file:` realms and `readFile` (without fallback) in Node. */
async function loadNode({ folder, missing }, host) {
	const { registerHooks } = await import("node:module");
	const wasm = await host.bytes(folder + "/index.wasm");
	const bytes = wasm.buffer.slice(wasm.byteOffset, wasm.byteOffset + wasm.byteLength);
	const { load: loadMissing } = await host.load(missing + "/index.mjs");
	const { load: loadPresent } = await host.load(folder + "/index.mjs");
	const realProcess = globalThis.process;
	const realFetch = globalThis.fetch;

	// Non-Node `file:` realms (no process, browser shim, Electron renderer) must use `fetch` without touching `node:fs`.
	const hook = registerHooks({
		resolve(specifier, context, next) {
			if (specifier.startsWith("node:fs")) throw new Error(`unexpected ${specifier} import`);
			return next(specifier, context);
		},
	});
	try {
		const nonNode = [
			["no process", undefined],
			["browser process shim", { versions: { node: "24.0.0" }, browser: true }],
			["electron renderer", { versions: { node: "24.0.0" }, type: "renderer" }],
		];
		for (const [label, fakeProcess] of nonNode) {
			const seen = [];
			globalThis.process = fakeProcess;
			globalThis.fetch = async (url) => {
				seen.push(url);
				return { ok: true, arrayBuffer: async () => bytes.slice(0) };
			};
			const api = await loadMissing();
			if (seen.length !== 1 || !(seen[0] instanceof URL) || seen[0].protocol !== "file:" || !seen[0].pathname.endsWith("/index.wasm")) {
				throw new Error(`${label}: expected file: fetch, got ${seen}`);
			}
			if (typeof api.varint?.value !== "function") throw new Error(`${label}: missing varint export`);
		}
		// Non-OK fetch response fails loudly with status.
		globalThis.process = undefined;
		globalThis.fetch = async () => ({ ok: false, status: 404 });
		let failedStatus = null;
		try {
			await loadMissing();
		} catch (error) {
			failedStatus = error;
		}
		if (!failedStatus?.message?.includes("index.wasm: 404")) {
			throw new Error(`expected 404 error, got ${failedStatus}`);
		}
	} finally {
		globalThis.process = realProcess;
		globalThis.fetch = realFetch;
		hook.deregister();
	}

	// Negative control: missing `index.wasm` in Node fails via `readFile` without falling back to `fetch`.
	let fetchCalls = 0;
	globalThis.fetch = async () => {
		fetchCalls++;
		throw new Error("fetch must not be called in Node");
	};
	try {
		let failedNode = null;
		try {
			await loadMissing();
		} catch (error) {
			failedNode = error;
		}
		if (failedNode?.code !== "ENOENT" || fetchCalls !== 0) {
			throw new Error(`expected ENOENT without fetch fallback, got ${failedNode} (fetchCalls=${fetchCalls})`);
		}
		// Positive control: present `index.wasm` in Node loads via `readFile` without calling `fetch`.
		const api = await loadPresent();
		if (fetchCalls !== 0 || typeof api.varint?.value !== "function") {
			throw new Error(`expected Node readFile load without fetch (fetchCalls=${fetchCalls})`);
		}
	} finally {
		globalThis.fetch = realFetch;
	}
	return true;
}

/** Verifies browser bundling emits no static `node:fs` import or `require`. */
async function bundle({ folder }) {
	const result = await Bun.build({ entrypoints: [folder + "/index.mjs"], target: "browser" });
	if (!result.success || result.outputs.length !== 1) {
		throw new Error(`Bun.build failed: ${JSON.stringify(result.logs)}`);
	}
	const text = await result.outputs[0].text();
	if (!text.includes("index.wasm")) throw new Error("bundled output missing loader");
	if (/\b(import|export)\b[^;]*["']node:fs/.test(text) || /\b(require|import)\s*\(\s*["']node:fs/.test(text)) {
		throw new Error("static node:fs import leaked into browser bundle");
	}
	return true;
}

async function snekZstd({ folder }, host) {
	const { api, live } = await started(folder, host);
	api.region(0, 0);
	const before = live();
	const { decode, decoder_scratch_size, encode, encode_bound, encode_scratch_size, Error: ZstdError } = api.snek_zstd;
	const { Result_usize_snek_zstd_error_Error: Res } = api.types;

	const unwrapOk = (res, label) => {
		const parts = Res.split(res);
		if (parts.tag !== "Ok") {
			const errTag = ZstdError.split(parts.fields._0).tag;
			throw new Error(`${label}: expected Ok, got Err(${errTag})`);
		}
		return parts.fields._0;
	};
	const expectErr = (res, expectedTag, label) => {
		const parts = Res.split(res);
		if (parts.tag !== "Err") {
			throw new Error(`${label}: expected Err(${expectedTag}), got Ok(${parts.fields._0})`);
		}
		const errTag = ZstdError.split(parts.fields._0).tag;
		if (errTag !== expectedTag) {
			throw new Error(`${label}: expected Err(${expectedTag}), got Err(${errTag})`);
		}
	};

	if (unwrapOk(decoder_scratch_size(32768n), "scratch 32K") !== 65567n) {
		throw new Error("decoder_scratch_size(32768) mismatch");
	}
	if (unwrapOk(decoder_scratch_size(1048576n), "scratch 1M") !== 1179679n) {
		throw new Error("decoder_scratch_size(1048576) mismatch");
	}
	expectErr(decoder_scratch_size(0xffffffffn), "Limit", "decoder_scratch_size overflow");

	const skewed = new Uint8Array(16384);
	const alpha = new TextEncoder().encode("etaoin shrdlu\n");
	for (let i = 0; i < skewed.length; i++) {
		skewed[i] = i % 19 === 0 ? i & 255 : alpha[i % alpha.length];
	}
	const samples = [
		new Uint8Array(0),
		new TextEncoder().encode("hello world zstd"),
		new TextEncoder().encode("alpha beta gamma delta\n".repeat(180)),
		skewed,
	];

	let lastGoodFrame = null;
	let lastGoodPlain = null;
	for (const plain of samples) {
		for (const level of [1, 2, 3]) {
			const bound = Number(unwrapOk(encode_bound(BigInt(plain.length)), "encode_bound"));
			const scratchLen = Number(unwrapOk(encode_scratch_size(BigInt(plain.length), level), "encode_scratch_size"));
			const src = api.reserve(plain.length);
			src.write(plain);
			const dst = api.reserve(bound);
			const scratch = api.reserve(scratchLen);
			const written = Number(unwrapOk(encode(src, dst, scratch, level), `encode len=${plain.length} lvl=${level}`));
			const frame = dst.readBytes().slice(0, written);
			if (plain.length >= 4000 && written >= plain.length) {
				throw new Error(`expected compression for len=${plain.length} lvl=${level}, got ${written}`);
			}
			const fReg = api.reserve(frame.length);
			fReg.write(frame);
			const out = api.reserve(plain.length + 1);
			out.write(new Uint8Array(plain.length + 1).fill(0xaa));
			const decLen = Number(unwrapOk(decode(fReg, out, BigInt(plain.length)), `decode len=${plain.length} lvl=${level}`));
			const decBytes = out.readBytes();
			if (decLen !== plain.length || decBytes[plain.length] !== 0xaa) {
				throw new Error(`decoded length/sentinel mismatch for len=${plain.length}`);
			}
			for (let i = 0; i < plain.length; i++) {
				if (decBytes[i] !== plain[i]) throw new Error(`byte mismatch at ${i}`);
			}
			if (plain.length === 16 && level === 3) {
				lastGoodFrame = frame;
				lastGoodPlain = plain;
			}
			api.release(out);
			api.release(fReg);
			api.release(scratch);
			api.release(dst);
			api.release(src);
		}
	}

	const checkDecodeErr = (bytes, maxOut, expectedTag, label) => {
		const fReg = api.reserve(bytes.length);
		fReg.write(bytes);
		const out = api.reserve(64);
		out.write(new Uint8Array(64).fill(0x55));
		expectErr(decode(fReg, out, BigInt(maxOut)), expectedTag, label);
		api.release(out);
		api.release(fReg);
	};

	// Nonzero dictionary IDs (1-, 2-, 4-byte):
	checkDecodeErr(Uint8Array.of(40, 181, 47, 253, 33, 1, 0, 1, 0, 0), 64, "Dictionary", "dict1");
	checkDecodeErr(Uint8Array.of(40, 181, 47, 253, 34, 1, 0, 0, 1, 0, 0), 64, "Dictionary", "dict2");
	checkDecodeErr(Uint8Array.of(40, 181, 47, 253, 35, 1, 0, 0, 0, 0, 1, 0, 0), 64, "Dictionary", "dict4");
	// Zip-bomb RLE exceeding max_output_bytes:
	checkDecodeErr(Uint8Array.of(40, 181, 47, 253, 0, 56, 3, 0, 16, 42), 32, "Limit", "zip-bomb");
	// Oversized window descriptors (> 128 MiB):
	checkDecodeErr(Uint8Array.of(40, 181, 47, 253, 0, 137, 1, 0, 0), 64, "Limit", "window-144m");
	checkDecodeErr(Uint8Array.of(40, 181, 47, 253, 0, 255, 1, 0, 0), 64, "Limit", "window-max");
	// Output over declared limit:
	checkDecodeErr(lastGoodFrame, lastGoodPlain.length - 1, "Limit", "over-limit");
	// Truncated frame:
	checkDecodeErr(lastGoodFrame.slice(0, lastGoodFrame.length - 1), 64, "Truncated", "truncated");
	// Corrupt checksum:
	const badCheck = lastGoodFrame.slice();
	badCheck[badCheck.length - 1] ^= 1;
	checkDecodeErr(badCheck, 64, "Checksum", "bad-checksum");

	// Invalid encoder levels and undersized scratch:
	expectErr(encode_scratch_size(16n, 0), "Invalid", "level-0");
	expectErr(encode_scratch_size(16n, 4), "Invalid", "level-4");
	const sReg = api.reserve(3);
	sReg.write(Uint8Array.of(97, 98, 99));
	const dReg = api.reserve(64);
	const tinyScratch = api.reserve(10);
	expectErr(encode(sReg, dReg, tinyScratch, 1), "Limit", "undersized-scratch");
	api.release(tinyScratch);
	api.release(dReg);
	api.release(sReg);

	api.end();
	if (live() !== before) throw new Error(`wasm leak: live=${live()} before=${before}`);
	return true;
}

export function main([input], host) {
	const { run, ...given } = JSON.parse(input);
	return { replay: replays, recorded, optional, optional_mut, arrays, lists, operators, runtime, binding, borrows, lends, exhausted, kept, reprValid, trapped, rounds, views, words, shared, stripped, loadNode, bundle, snekZstd }[run](given, host);
}
