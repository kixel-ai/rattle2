// The types of lists of numbers. `web.rs` compiles it beside a package of them.
import type { Api, Field, I128, I64, NumericArray, U128, U64 } from "./index.mjs";

function typed(api: Api) {
	const { types } = api;
	const all: NumericArray[] = [
		types.Vec_i8.split(types.Vec_i8.make([1])) satisfies Int8Array,
		types.Vec_u8.split(types.Vec_u8.make(new Uint8Array(1))) satisfies Uint8Array,
		types.Vec_i16.split(types.Vec_i16.make(new Int16Array(1))) satisfies Int16Array,
		types.Vec_u16.split(types.Vec_u16.make(new Uint16Array(1))) satisfies Uint16Array,
		types.Vec_i32.split(types.Vec_i32.make(new Int32Array(1))) satisfies Int32Array,
		types.Vec_u32.split(types.Vec_u32.make(new Uint32Array(1))) satisfies Uint32Array,
		types.Vec_i64.split(types.Vec_i64.make([1n])) satisfies BigInt64Array,
		types.Vec_u64.split(types.Vec_u64.make(new BigUint64Array(1))) satisfies BigUint64Array,
		types.Vec_f32.split(types.Vec_f32.make(new Float32Array(1))) satisfies Float32Array,
		types.Vec_f64.split(types.Vec_f64.make([1.5])) satisfies Float64Array,
		types.Vec_MaybeNan_f32.split(types.Vec_MaybeNan_f32.make([NaN])) satisfies Float32Array,
		types.Vec_MaybeNan_f64.split(types.Vec_MaybeNan_f64.make(new Float64Array(1))) satisfies Float64Array,
	];
	const words: U64[] = types.Vec_usize.split(types.Vec_usize.make([1n]));
	const signed: I64[] = types.Vec_isize.split(types.Vec_isize.make([1n]));
	const wide: U128[] = types.Vec_u128.split(types.Vec_u128.make([1n]));
	const both: I128[] = types.Vec_i128.split(types.Vec_i128.make([1n]));
	const flags: boolean[] = types.Vec_bool.split(types.Vec_bool.make([true]));
	const any: Field[] | NumericArray = api.copyOut(types.Vec_u64.make([1n]));
	// @ts-expect-error a list of numbers of 64 bits is no array
	const old: U64[] = types.Vec_u64.split(types.Vec_u64.make([1n]));
	// @ts-expect-error numbers of another type
	types.Vec_u64.make(new Uint32Array(1));
	return [all, words, signed, wide, both, flags, any, old];
}
