// Fixed-size arrays, which JavaScript has as typed arrays of its own.
import { assert, refuses, started } from "./binding.mjs";

const top = 2n ** 63n;
export const KINDS = {
	i8: Int8Array.of(-128, -1, 127),
	u8: Uint8Array.of(0, 7, 255),
	i16: Int16Array.of(-32768, -1, 32767),
	u16: Uint16Array.of(1, 256, 65535),
	i32: Int32Array.of(-(2 ** 31), -1, 2 ** 31 - 1),
	u32: Uint32Array.of(1, 65536, 2 ** 32 - 1),
	i64: BigInt64Array.of(-top, -1n, top - 1n),
	u64: BigUint64Array.of(1n, 2n ** 53n + 1n, 2n * top - 1n),
	f32: Float32Array.of(-0, 1.5, Infinity),
	f64: Float64Array.of(-0, 0.1, 5e-324),
	nan_f32: Float32Array.of(NaN, -0, 1.5),
	nan_f64: Float64Array.of(NaN, -0, 0.1),
};

export function same(seen, wanted, what) {
	const isSame = seen.constructor === wanted.constructor && seen.length === wanted.length && wanted.every((it, i) => Object.is(it, seen[i]));
	assert(isSame, `${what}: ${seen?.constructor?.name} ${seen}`);
}

export async function arrays({ folder }, host) {
	const json = await host.text(folder + "/index.json");
	const { api, live, memory } = await started(folder, json, host);
	const { t, types } = api;
	const hash = Uint8Array.from({ length: 32 }, (_, i) => i * 7);

	for (const [name, all] of Object.entries(KINDS)) {
		const call = t[`same_${name}`];
		const seen = call(all);
		same(seen, all, name);
		assert(seen.buffer !== all.buffer && seen.buffer !== memory() && seen.buffer.byteLength === all.byteLength, `${name} is a copy`);
		const Kind = all.constructor;
		for (const length of [0, 2, 4]) refuses(RangeError, () => call(new Kind(length)), `expected 3 elements, not ${length}`);
		// One of the same width too, and whatever only looks like one.
		for (const [other, wrong] of Object.entries(KINDS)) {
			if (wrong.constructor !== Kind) refuses(TypeError, () => call(wrong), `expected ${Kind.name}`);
			else same(call(other.startsWith("nan") ? all : wrong), other.startsWith("nan") ? all : wrong, other);
		}
		for (const wrong of [Array.from(all), Object.create(Kind.prototype), all.buffer, null, undefined, "abc", 3])
			refuses(TypeError, () => call(wrong), `expected ${Kind.name}`);
	}
	refuses(TypeError, () => t.same_f32(KINDS.nan_f32), "invalid scalar");
	refuses(TypeError, () => t.same_f64(KINDS.nan_f64), "invalid scalar");
	same(t.none(new Uint8Array(0)), new Uint8Array(0), "no elements");
	refuses(RangeError, () => t.none(new Uint8Array(1)), "expected 0 elements");
	assert(live() === 0, "no array leaves a block");

	// What a caller can still change, or what goes with the memory.
	const lies = new (class extends Uint8Array { get length() { return 3; } })(4);
	refuses(RangeError, () => t.same_u8(lies), "expected 3 elements, not 4");
	const part = new Uint8Array(Uint8Array.of(9, 1, 2, 3, 9).buffer, 1, 3);
	same(t.same_u8(part), Uint8Array.of(1, 2, 3), "a part of a buffer");
	if (typeof SharedArrayBuffer === "function") {
		const shared = new Uint8Array(new SharedArrayBuffer(3));
		shared.set([1, 2, 3]);
		same(t.same_u8(shared), Uint8Array.of(1, 2, 3), "shared memory");
	}
	const region = api.reserve(3);
	const gone = region.fill((bytes) => {
		refuses(TypeError, () => t.same_u8(bytes), "re-entrant Wasm call");
		return bytes;
	});
	api.release(region);
	try {
		t.same_u8(gone);
		assert(false, "took a detached array");
	} catch (error) {
		assert(error instanceof TypeError || error instanceof RangeError, String(error));
	}

	// In what others hold, and in a list.
	const parts = BigUint64Array.of(3n, 2n ** 64n - 1n);
	const { fields } = t.Block.split(t.block(t.Block.make({ small: 9, parts, hash })));
	assert(fields.small === 9, "a field beside an array");
	same(fields.parts, parts, "a field of wide numbers");
	same(fields.hash, hash, "a field of bytes");
	refuses(RangeError, () => t.Block.make({ small: 9, parts, hash: hash.slice(1) }), "expected 32 elements, not 31");
	const { Option_Array_u8_4: Option, Vec_Array_u16_2: Pairs, Vec_u8: Bytes } = types;
	const some = Option.split(t.maybe(Option.make("Some", { _0: hash.slice(0, 4) })));
	assert(some.tag === "Some", "an array in an option");
	same(some.fields._0, hash.slice(0, 4), "the array in an option");
	assert(Option.split(t.maybe(Option.make("None", {}))).tag === "None", "no array in an option");
	const pairs = [Uint16Array.of(1, 65535), Uint16Array.of(2, 3)];
	Pairs.split(t.all(Pairs.make(pairs))).forEach((it, i) => same(it, pairs[i], "an array in a list"));
	refuses(RangeError, () => Pairs.make([pairs[0], new Uint16Array(3)]), "expected 2 elements, not 3");
	assert(live() === 0, "nothing of an array is left");

	// A refused call takes no handle, and a handle hides the arrays of its private fields.
	const body = Bytes.make([1, 2, 3]);
	refuses(RangeError, () => t.open(hash.slice(1), body), "expected 32 elements, not 31");
	const footer = t.open(hash, body);
	same(t.hash(footer), hash, "what an opaque value tells of itself");
	const description = JSON.parse(json);
	const of = description.functions.find((it) => it.call === "open").result;
	assert(description.types[of] === "hidden" && t.Footer === undefined, "private fields are nobody's");
	refuses(TypeError, () => api.split(footer), "only its crate");
	refuses(TypeError, () => api.make(of, "", footer), "opaque type");
	// It moves by value, alone or into another value, so that nobody frees it twice.
	const passed = t.passed(footer);
	for (const use of [t.hash, t.passed]) refuses(TypeError, () => use(footer), "moved handle");
	const Kept = types.Option_t_Footer;
	const held = Kept.make("Some", { _0: passed });
	refuses(TypeError, () => t.hash(passed), "moved handle");
	const last = Kept.split(t.kept(held)).fields._0;
	refuses(TypeError, () => t.kept(held), "moved handle");
	same(t.hash(last), hash, "what it tells after it moved");
	last[Symbol.dispose]();
	assert(live() === 0, "nothing of an opaque value is left");
	return true;
}
