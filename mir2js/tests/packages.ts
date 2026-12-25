// Uses two packages that `mir2js` wrote beside each other: `js_std`, and `boundary`, whose functions take and give a `Vec` and a
// `String`. Tests put it in the folder with both, check its types, and run one bundle of all in each engine.

import * as boundary from "./boundary/index.ts";
import * as std from "./js_std/index.ts";
import { toTyped, viewTyped } from "./js_std/rs.ts";

const fail = (what: string): never => {
	throw new Error(what);
};

const shown = (it: unknown): string => JSON.stringify(it, (_, it) => (typeof it === "bigint" ? `${it}n` : it));

function same(got: unknown, want: unknown): void {
	if (!Object.is(got, want) && shown(got) !== shown(want)) fail(`${shown(got)} for ${shown(want)}`);
}

function throws(run: () => unknown, what: string): void {
	try {
		run();
	} catch (error) {
		if (error instanceof Error && error.message.includes(what)) return;
		throw error;
	}
	fail(`nothing threw, for ${what}`);
}

const bytes = (...items: number[]): std.Vec<"u8"> => std.Vec_u8_from_js(Uint8Array.from(items));
const list = (it: std.VecRef<"u8">): number[] => Array.from(std.Vec_u8_to_js(it));

/** What to do with a kind of typed array, whose `Vec` has these functions. */
function numbers<A extends Uint8Array | Uint16Array | Uint32Array | Int8Array | Int16Array | Int32Array | Float32Array | Float64Array, V>(
	array: A,
	of: {
		from_js(array: A): V;
		from_js_owned(array: A): V;
		to_js(vec: V): A;
		view_js(vec: V): A;
		push(vec: V, item: number): void;
		get(vec: V, index: number): [number, number];
	},
): void {
	const items = Array.from(array);
	const copied = of.from_js(array);
	const own = of.from_js_owned(array);
	array[0] = 5;
	same(Array.from(of.view_js(copied)), items);
	same(Array.from(of.view_js(own)), [5, ...items.slice(1)]);
	same(of.view_js(own).buffer === array.buffer, true);
	const [copy, view] = [of.to_js(copied), of.view_js(copied)];
	same(copy.constructor, array.constructor);
	view[0] = 6;
	same(of.get(copied, 0), [1, 6]);
	same(copy[0], items[0]);
	// Enough that it needs a larger block.
	for (let i = 0; i < 40; i++) of.push(copied, items[i % items.length] ?? 0);
	same(Array.from(of.to_js(copied)), [6, ...items.slice(1), ...Array.from({ length: 40 }, (_, i) => items[i % items.length])]);
	const more = Array.from(of.to_js(copied));
	same(Object.is(more[1], items[1]), true);
	same(Array.from(of.to_js(of.from_js(array.subarray(1) as A))), items.slice(1));
	same(Array.from(of.view_js(of.from_js_owned(array.subarray(1) as A))), items.slice(1));
	same(of.view_js(of.from_js(array.subarray(0, 0) as A)).length, 0);
}

const CHECKS: Record<string, () => void> = {
	"a Vec goes from one package into the other"() {
		const all = bytes(1, 2);
		std.Vec_u8_push(all, 3);
		const more = boundary.extended(all, ...std.Vec_u8_as_slice(bytes(4, 5)));
		same(list(more), [1, 2, 3, 4, 5]);
		std.Vec_u8_push(more, 6);
		const [isCut, rest] = boundary.cut(more, 2);
		same(isCut, 1);
		same(list(more), [1, 2]);
		std.Vec_u8_append(more, rest ?? fail("nothing was cut"));
		same(list(more), [1, 2, 3, 4, 5, 6]);
		same(boundary.cut(more, 7), [0, undefined]);
	},

	"a String goes from one package into the other"() {
		const text = std.RattleString_from_js('a "é"\n');
		boundary.repeat(text);
		same(std.RattleString_to_js(text), 'a "é"\na "é"\n');
		const words = boundary.words(...std.RattleString_as_str(text));
		same(std.Vec_RattleString_len(words), 3);
		const [, last] = std.Vec_RattleString_pop(words);
		std.RattleString_push_str(last ?? fail("there is no word"), ...std.RattleString_as_str(std.RattleString_from_js("🎈")));
		std.Vec_RattleString_push(words, last ?? fail("there is no word"));
		std.Vec_RattleString_push(words, std.RattleString_from_js("b"));
		const [, second] = std.Vec_RattleString_at(words, 1);
		same(std.RattleString_to_js(second ?? fail("there is no second word")), '"é"\na');
		same(std.Vec_RattleString_at(words, 4), [0, undefined]);
		same(std.RattleString_to_js(boundary.sentence(words)), 'a."é"\na."é"\n🎈.b.');
	},

	"a Vec of a package's own type"() {
		const shelves = boundary.shelves(...std.Vec_u8_as_slice(bytes(3, 9)));
		same(boundary.Vec_Shelf_len(shelves), 2);
		const [isThere, ...last] = boundary.Vec_Shelf_pop(shelves);
		same(isThere, 1);
		const [isFirst, block, index] = boundary.Vec_Shelf_at(shelves, 0);
		same([isFirst, block.length > index, boundary.Vec_Shelf_at(shelves, 1)[0]], [1, true, 0]);
		const others = boundary.Vec_Shelf_new();
		for (let i = 0; i < 5; i++) boundary.Vec_Shelf_push(others, ...last);
		boundary.Vec_Shelf_append(shelves, others);
		same(boundary.Vec_Shelf_len(shelves), 6);
		same(boundary.last_shelf(shelves).at(-1), last.at(-1));
	},

	"a Vec of a struct that is Copy"() {
		const all = boundary.Vec_Sample_new();
		boundary.Vec_Sample_push(all, true, 5, -1);
		const more = boundary.Vec_Sample_new();
		boundary.Vec_Sample_push(more, true, 5, -1);
		throws(() => boundary.Vec_Sample_extend(all, ...boundary.Vec_Sample_as_slice(all)), "also has as a &mut");
		same(boundary.Vec_Sample_len(all), 1);
		boundary.Vec_Sample_extend(all, ...boundary.Vec_Sample_as_slice(more));
		same(boundary.Vec_Sample_set(all, 0, false, std.u64_from_js(2n ** 63n), 7), true);
		const [isThere, isLast, at, level] = boundary.Vec_Sample_get(all, 0);
		same([isThere, isLast, std.u64_to_js(at), level], [1, false, 2n ** 63n, 7]);
		same(boundary.Vec_Sample_get(all, 1), [1, true, 5, -1]);
		boundary.Vec_Sample_truncate(all, 1);
		same(boundary.Vec_Sample_get(all, 1)[0], 0);
	},

	"a slice of what a call changes"() {
		const all = bytes(1, 2, 3);
		throws(() => std.Vec_u8_extend(all, ...std.Vec_u8_as_slice(all)), "also has as a &mut");
		throws(() => std.Vec_u8_extend(all, std.Vec_u8_view_js(all), 0, 1), "also has as a &mut");
		same(list(all), [1, 2, 3]);
		std.Vec_u8_extend(all, ...std.Vec_u8_as_slice(bytes(4)));
		same(list(all), [1, 2, 3, 4]);
		const text = std.RattleString_from_js("né");
		throws(() => std.RattleString_push_str(text, ...std.RattleString_as_str(text)), "also has as a &mut");
		same(std.RattleString_to_js(text), "né");
	},

	"a value that a function took"() {
		const [all, others] = [bytes(1), std.Vec_RattleString_new()];
		std.Vec_u8_append(all, bytes(2));
		throws(() => std.Vec_u8_append(all, all), "already took");
		throws(() => std.Vec_u8_len(all), "already took");
		throws(() => std.Vec_u8_to_js(all), "already took");
		const text = std.RattleString_from_js("text");
		std.Vec_RattleString_push(others, text);
		throws(() => std.Vec_RattleString_push(others, text), "already took");
		throws(() => std.RattleString_to_js(text), "already took");
		same(std.Vec_RattleString_len(others), 1);
	},

	"arrays"() {
		numbers(Uint8Array.of(0, 255, 7), { from_js: std.Vec_u8_from_js, from_js_owned: std.Vec_u8_from_js_owned, to_js: std.Vec_u8_to_js, view_js: std.Vec_u8_view_js, push: std.Vec_u8_push, get: std.Vec_u8_get });
		numbers(Uint16Array.of(1, 65535, 7), { from_js: std.Vec_u16_from_js, from_js_owned: std.Vec_u16_from_js_owned, to_js: std.Vec_u16_to_js, view_js: std.Vec_u16_view_js, push: std.Vec_u16_push, get: std.Vec_u16_get });
		numbers(Uint32Array.of(2, 4294967295, 7), { from_js: std.Vec_u32_from_js, from_js_owned: std.Vec_u32_from_js_owned, to_js: std.Vec_u32_to_js, view_js: std.Vec_u32_view_js, push: std.Vec_u32_push, get: std.Vec_u32_get });
		numbers(Int8Array.of(-128, -1, 127), { from_js: std.Vec_i8_from_js, from_js_owned: std.Vec_i8_from_js_owned, to_js: std.Vec_i8_to_js, view_js: std.Vec_i8_view_js, push: std.Vec_i8_push, get: std.Vec_i8_get });
		numbers(Int16Array.of(-32768, -1, 32767), { from_js: std.Vec_i16_from_js, from_js_owned: std.Vec_i16_from_js_owned, to_js: std.Vec_i16_to_js, view_js: std.Vec_i16_view_js, push: std.Vec_i16_push, get: std.Vec_i16_get });
		numbers(Int32Array.of(-2147483648, -1, 2147483647), { from_js: std.Vec_i32_from_js, from_js_owned: std.Vec_i32_from_js_owned, to_js: std.Vec_i32_to_js, view_js: std.Vec_i32_view_js, push: std.Vec_i32_push, get: std.Vec_i32_get });
		numbers(Float32Array.of(0.5, -0, Number.POSITIVE_INFINITY), { from_js: std.Vec_f32_from_js, from_js_owned: std.Vec_f32_from_js_owned, to_js: std.Vec_f32_to_js, view_js: std.Vec_f32_view_js, push: std.Vec_f32_push, get: std.Vec_f32_get });
		numbers(Float64Array.of(0.1, -0, 5e-324), { from_js: std.Vec_f64_from_js, from_js_owned: std.Vec_f64_from_js_owned, to_js: std.Vec_f64_to_js, view_js: std.Vec_f64_view_js, push: std.Vec_f64_push, get: std.Vec_f64_get });
	},

	"no float is a NaN"() {
		const [single, double] = [Float32Array.of(1, Number.NaN), Float64Array.of(Number.NaN)];
		for (const run of [std.Vec_f32_from_js, std.Vec_f32_from_js_owned]) throws(() => run(single), "NaN");
		for (const run of [std.Vec_f64_from_js, std.Vec_f64_from_js_owned]) throws(() => run(double), "NaN");
	},

	"a Buffer of Node's, whose own slice copies nothing"() {
		const { Buffer } = globalThis as { Buffer?: { from(items: number[]): Uint8Array } };
		if (Buffer === undefined) return;
		const all = std.Vec_u8_from_js_owned(Buffer.from([1, 2, 3]));
		const copy = std.Vec_u8_to_js(all);
		std.Vec_u8_set(all, 0, 9);
		same(Array.from(copy), [1, 2, 3]);
		same(list(all), [9, 2, 3]);
	},

	"text"() {
		for (const it of ["", "a", "é", "漢字🎈", "\u{feff}a byte order mark", "\0"]) same(std.RattleString_to_js(std.RattleString_from_js(it)), it);
		for (const it of ["\ud83c", "a\udf88", "\udf88\ud83c"]) throws(() => std.RattleString_from_js(it), "surrogate");
		same(std.RattleString_len(std.RattleString_from_js("🎈é")), 6);
	},

	"no view of a String"() {
		const text = std.RattleString_from_js("né");
		const words = std.Vec_RattleString_new();
		std.Vec_RattleString_push(words, std.RattleString_from_js("né"));
		const part = std.Vec_RattleString_at(words, 0)[1] ?? fail("there is no word");
		for (const it of [text, part]) {
			throws(() => viewTyped(Uint8Array, it as never), "a view of a String");
			const copy = toTyped(Uint8Array, it);
			same(Array.from(copy), [110, 195, 169]);
			copy[0] = 255;
			same(std.RattleString_to_js(it), "né");
		}
		same(Array.from(viewTyped(Uint8Array, bytes(1, 2))), [1, 2]);
	},

	"wide integers"() {
		const cases: [(value: bigint) => std.Wide, (value: std.Wide) => bigint, bigint, bigint][] = [
			[std.u64_from_js, std.u64_to_js, 0n, 2n ** 64n - 1n],
			[std.usize_from_js, std.usize_to_js, 0n, 2n ** 64n - 1n],
			[std.i64_from_js, std.i64_to_js, -(2n ** 63n), 2n ** 63n - 1n],
			[std.isize_from_js, std.isize_to_js, -(2n ** 63n), 2n ** 63n - 1n],
			[std.u128_from_js, std.u128_to_js, 0n, 2n ** 128n - 1n],
			[std.i128_from_js, std.i128_to_js, -(2n ** 127n), 2n ** 127n - 1n],
		];
		for (const [from, to, least, most] of cases) {
			for (const it of [least, 0n, 7n, 2n ** 53n - 1n, 2n ** 53n, 2n ** 60n + 1n, most]) same(to(from(it)), it);
			same(from(2n ** 53n - 1n), 9007199254740991);
			for (const it of [least - 1n, most + 1n]) throws(() => from(it), "isn't an integer of");
		}
		same(std.i64_to_js(std.i64_from_js(-(2n ** 53n) - 1n)), -(2n ** 53n) - 1n);
		const all = std.Vec_u64_new();
		for (const it of [std.u64_from_js(2n ** 63n), 5]) std.Vec_u64_push(all, it);
		same(std.u64_to_js(std.Vec_u64_get(all, 0)[1]), 2n ** 63n);
		same(std.Vec_u64_get(all, 1), [1, 5]);
		same(std.Vec_u64_get(all, std.u64_from_js(2n ** 63n)), [0, 0]);
	},

	"a Vec of tuples"() {
		const ports = boundary.Vec_Tuple2_u16_bool_new();
		for (let i = 0; i < 20; i++) boundary.Vec_Tuple2_u16_bool_push(ports, i, i % 2 === 0);
		same(boundary.Vec_Tuple2_u16_bool_get(ports, 2), [1, 2, true]);
		same(boundary.Vec_Tuple2_u16_bool_get(ports, 20)[0], 0);
		boundary.Vec_Tuple2_u16_bool_set(ports, 19, 65535, true);
		same(boundary.Vec_Tuple2_u16_bool_pop(ports), [1, 65535, true]);
		const log = boundary.Journal_new();
		same(boundary.logged(log, 0, Uint8Array.of(1, 2), 0, 2, ports), 19);
		throws(() => boundary.Vec_Tuple2_u16_bool_len(ports), "already took");
	},
};

/** The checks that failed, and how many there are. */
export function run(): { count: number; failed: string[] } {
	const failed: string[] = [];
	for (const [name, check] of Object.entries(CHECKS)) {
		try {
			check();
		} catch (error) {
			failed.push(`${name}: ${error instanceof Error ? error.stack : error}`);
		}
	}
	return { count: Object.keys(CHECKS).length, failed };
}

/** Nothing calls this. Each line has to be a mistake that TypeScript sees. */
export function mistakes(all: std.Vec<"u8">, one: std.VecRef<"u8">, mut: std.VecRefMut<"u8">, text: std.RattleString, part: std.RattleStringRef): void {
	std.Vec_u8_push(mut, std.Vec_u8_len(one) + std.RattleString_len(part));
	// @ts-expect-error an element of another type
	std.Vec_u16_len(all);
	// @ts-expect-error a reference where the function takes the value
	std.Vec_u8_append(all, mut);
	// @ts-expect-error a change through a shared reference
	std.Vec_u8_push(one, 1);
	// @ts-expect-error a change of what a shared reference gave
	std.RattleString_clear(std.Vec_RattleString_at(std.Vec_RattleString_new(), 0)[1] ?? text);
	// @ts-expect-error a change of a String through a shared reference
	std.RattleString_clear(part);
	// @ts-expect-error an array of JavaScript's
	std.Vec_u8_len(Uint8Array.of(1));
	// @ts-expect-error a string of JavaScript's
	std.RattleString_len("text");
	// @ts-expect-error a String for a Vec
	std.Vec_u8_len(text);
	// @ts-expect-error a view of a String
	viewTyped(Uint8Array, text);
	// @ts-expect-error a view of a borrowed String
	viewTyped(Uint8Array, part);
	const [block] = std.RattleString_as_str(text);
	// @ts-expect-error a write to a String's bytes
	block[0] = 255;
	// @ts-expect-error a write to all of them
	block.fill(255);
	// @ts-expect-error a String's bytes for a slice that a function may write to
	boundary.reverse(...std.RattleString_as_str(text));
	// @ts-expect-error a bigint for a number
	std.Vec_u64_push(std.Vec_u64_new(), 5n);
}
